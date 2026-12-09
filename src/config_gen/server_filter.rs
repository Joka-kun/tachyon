//! Source-name telemetry normalization and subscription/server filtering.
//!
//! Keep the public matching helpers stable; this module is a behavior-preserving
//! boundary extracted from the Core configuration compiler.

use super::*;

use crate::simple_regex::{CompiledRegex, ReusableRegex};

fn normalize_telemetry_text(value: &str) -> std::borrow::Cow<'_, str> {
    if value.is_ascii() {
        let bytes = value.as_bytes();
        let needs_normalization = bytes.iter().enumerate().any(|(idx, byte)| {
            byte.is_ascii_uppercase()
                || !matches!(*byte, b' '..=b'~')
                || (*byte == b','
                    && idx > 0
                    && idx + 1 < bytes.len()
                    && bytes[idx - 1].is_ascii_digit()
                    && bytes[idx + 1].is_ascii_digit())
        });
        if !needs_normalization {
            return std::borrow::Cow::Borrowed(value);
        }
    }

    let bytes = value.as_bytes();
    let len = bytes.len();
    let mut out = String::with_capacity(len);
    for (idx, ch) in value.char_indices() {
        if ch.is_ascii_uppercase() {
            out.push(ch.to_ascii_lowercase());
        } else if ch == ',' {
            let prev_digit = idx > 0 && bytes[idx - 1].is_ascii_digit();
            let next_digit = idx + 1 < len && bytes[idx + 1].is_ascii_digit();
            out.push(if prev_digit && next_digit { '.' } else { ',' });
        } else if ('\x20'..='\x7e').contains(&ch) {
            out.push(ch);
        } else if ('\u{0410}'..='\u{042f}').contains(&ch)
            || ('\u{0430}'..='\u{044f}').contains(&ch)
            || ch == '\u{0401}'
            || ch == '\u{0451}'
        {
            for lc in ch.to_lowercase() {
                out.push(lc);
            }
        } else {
            out.push(' ');
        }
    }
    std::borrow::Cow::Owned(out)
}

fn split_leading_telemetry_number(tok: &str) -> Option<(&str, &str)> {
    let bytes = tok.as_bytes();
    if bytes.is_empty() || !bytes[0].is_ascii_digit() {
        return None;
    }
    let mut idx = 0usize;
    let mut seen_dot = false;
    while idx < bytes.len() {
        let b = bytes[idx];
        if b.is_ascii_digit() {
            idx += 1;
        } else if b == b'.' && !seen_dot && idx + 1 < bytes.len() && bytes[idx + 1].is_ascii_digit()
        {
            seen_dot = true;
            idx += 1;
        } else {
            break;
        }
    }
    if idx == 0 || idx >= bytes.len() {
        None
    } else {
        Some((&tok[..idx], &tok[idx..]))
    }
}

fn is_telemetry_number_or_pct_token(tok: &str) -> Option<bool> {
    let (num_part, has_pct) = if let Some(stripped) = tok.strip_suffix('%') {
        (stripped, true)
    } else {
        (tok, false)
    };
    if num_part.is_empty() {
        return None;
    }
    if let Some((left, right)) = num_part.split_once('.') {
        if left.is_empty()
            || right.is_empty()
            || !left.bytes().all(|b| b.is_ascii_digit())
            || !right.bytes().all(|b| b.is_ascii_digit())
        {
            return None;
        }
    } else if !num_part.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    Some(has_pct)
}

fn is_ascii_digits(s: &str, len: usize) -> bool {
    s.len() == len && s.bytes().all(|b| b.is_ascii_digit())
}

pub(super) fn matches_iso_or_eu_telemetry_date(s: &str, had_date_prefix: bool) -> bool {
    let (date_part, time_part) = match s.find(' ') {
        Some(pos) => {
            let t = s[pos + 1..].trim_start();
            if t.is_empty() {
                (s[..pos].trim_end(), None)
            } else {
                (&s[..pos], Some(t))
            }
        }
        None => (s, None),
    };
    if let Some(t) = time_part {
        let tb = t.as_bytes();
        if tb.len() != 5
            || tb[2] != b':'
            || !tb[0].is_ascii_digit()
            || !tb[1].is_ascii_digit()
            || !tb[3].is_ascii_digit()
            || !tb[4].is_ascii_digit()
            || tb[0] > b'2'
            || tb[3] > b'5'
        {
            return false;
        }
    }
    let db = date_part.as_bytes();
    if !date_part.is_ascii() {
        return false;
    }
    if db.len() == 10 && db[4] == b'-' && db[7] == b'-' {
        return &date_part[0..2] == "20"
            && is_ascii_digits(&date_part[2..4], 2)
            && is_ascii_digits(&date_part[5..7], 2)
            && (b'0'..=b'1').contains(&db[5])
            && is_ascii_digits(&date_part[8..10], 2)
            && (b'0'..=b'3').contains(&db[8]);
    }
    if db.len() == 10 && db[2] == b'.' && db[5] == b'.' && &date_part[6..8] == "20" {
        return is_ascii_digits(&date_part[0..2], 2)
            && (b'0'..=b'3').contains(&db[0])
            && is_ascii_digits(&date_part[3..5], 2)
            && (b'0'..=b'1').contains(&db[3])
            && is_ascii_digits(&date_part[8..10], 2);
    }
    if had_date_prefix && db.len() == 5 && matches!(db[2], b'.' | b'/' | b'-') {
        let p1 = &date_part[0..2];
        let p2 = &date_part[3..5];
        if is_ascii_digits(p1, 2) && is_ascii_digits(p2, 2) {
            let dd_mm = (b'0'..=b'3').contains(&db[0]) && (b'0'..=b'1').contains(&db[3]);
            let mm_dd = (b'0'..=b'1').contains(&db[0]) && (b'0'..=b'3').contains(&db[3]);
            return dd_mm || mm_dd;
        }
    }
    false
}

/// Return true if a bracketed or delimiter-separated server tag segment represents
/// dynamic account/traffic/expiry telemetry rather than static server identity.
pub fn is_dynamic_telemetry_segment(seg: &str) -> bool {
    const BYTE_UNITS: &[&str] = &[
        "b",
        "kb",
        "kib",
        "mb",
        "mib",
        "gb",
        "gib",
        "tb",
        "tib",
        "pb",
        "pib",
        "byte",
        "bytes",
        "б",
        "кб",
        "киб",
        "мб",
        "миб",
        "гб",
        "гиб",
        "тб",
        "тиб",
        "байт",
        "кбайт",
        "мбайт",
        "гбайт",
        "тбайт",
    ];
    const DURATION_UNITS: &[&str] = &[
        "d",
        "day",
        "days",
        "h",
        "hr",
        "hrs",
        "hour",
        "hours",
        "m",
        "min",
        "mins",
        "д",
        "дн",
        "дн.",
        "день",
        "дня",
        "дней",
        "ч",
        "час",
        "часа",
        "часов",
        "мин",
    ];
    const TELEMETRY_WORDS: &[&str] = &[
        "left",
        "rem",
        "remain",
        "remaining",
        "used",
        "free",
        "total",
        "limit",
        "quota",
        "traffic",
        "data",
        "usage",
        "balance",
        "bw",
        "of",
        "unlim",
        "unlimited",
        "inf",
        "exp",
        "expire",
        "expires",
        "until",
        "valid",
        "reset",
        "renew",
        "due",
        "days",
        "осталось",
        "остаток",
        "трафик",
        "из",
        "срок",
        "лимит",
        "доступно",
        "исп",
        "использовано",
        "безлимит",
        "до",
        "истекает",
        "сброс",
        "годен",
    ];
    const PROTECTED_TOKENS: &[&str] = &[
        "ipv4",
        "ipv6",
        "http",
        "https",
        "vless",
        "vmess",
        "trojan",
        "hysteria",
        "hysteria2",
        "tuic",
        "wireguard",
        "amnezia",
        "amneziawg",
        "awg",
        "shadowsocks",
        "shadowtls",
        "reality",
        "xhttp",
        "grpc",
        "ws",
        "tcp",
        "udp",
        "quic",
        "tls",
        "lte",
    ];
    const PROTECTED_SUBSTRINGS: &[&str] = &[
        "ipv4",
        "ipv6",
        "http",
        "vless",
        "vmess",
        "trojan",
        "hysteria",
        "tuic",
        "wireguard",
        "amnezia",
        "shadowsocks",
        "reality",
        "xhttp",
        "grpc",
        "quic",
    ];
    const DATE_PREFIXES: &[&str] = &[
        "valid until",
        "expires",
        "expire",
        "exp",
        "until",
        "valid",
        "истекает",
        "годен до",
        "до",
    ];

    let norm_owned = normalize_telemetry_text(seg);
    let mut norm = norm_owned.trim();
    while let Some(inner) = norm
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .or_else(|| norm.strip_prefix('(').and_then(|s| s.strip_suffix(')')))
    {
        norm = inner.trim();
    }
    if norm.is_empty() || norm.contains('#') {
        return false;
    }
    if ["bps", "bit", "бит", "/s", "/c", "/с", "/сек", "/sec"]
        .iter()
        .any(|s| norm.contains(s))
    {
        return false;
    }
    if PROTECTED_SUBSTRINGS.iter().any(|kw| norm.contains(kw)) {
        return false;
    }

    let mut date_candidate = norm;
    let mut had_date_prefix = false;
    for &pfx in DATE_PREFIXES {
        if let Some(after) = date_candidate.strip_prefix(pfx)
            && let Some(first) = after.chars().next()
            && matches!(first, ':' | ' ' | '\t')
        {
            date_candidate = after.trim_start_matches([':', ' ', '\t']).trim();
            had_date_prefix = true;
            break;
        }
    }
    if matches_iso_or_eu_telemetry_date(date_candidate, had_date_prefix) {
        return true;
    }

    let mut tokens = norm
        .split(|c: char| {
            c.is_whitespace()
                || matches!(
                    c,
                    '/' | '|' | ':' | ';' | '+' | '(' | ')' | '[' | ']' | ',' | '-'
                )
        })
        .filter(|token| !token.is_empty())
        .peekable();
    let Some(first) = tokens.next() else {
        return false;
    };
    let single_token = tokens.peek().is_none();

    let mut has_value_unit = false;
    let mut has_telemetry_word = false;
    let mut has_percent = false;
    let mut prev_was_number = false;
    for tok in std::iter::once(first).chain(tokens) {
        if PROTECTED_TOKENS.contains(&tok) {
            return false;
        }
        if let Some(has_pct) = is_telemetry_number_or_pct_token(tok) {
            if has_pct {
                has_percent = true;
                prev_was_number = false;
            } else {
                prev_was_number = true;
            }
            continue;
        }
        if tok == "%" && prev_was_number {
            has_percent = true;
            prev_was_number = false;
            continue;
        }
        if let Some((_, unit)) = split_leading_telemetry_number(tok) {
            if !BYTE_UNITS.contains(&unit) && !DURATION_UNITS.contains(&unit) {
                return false;
            }
            if single_token && (tok == "2d" || tok == "3d") {
                return false;
            }
            has_value_unit = true;
            prev_was_number = false;
            continue;
        }
        if BYTE_UNITS.contains(&tok) || DURATION_UNITS.contains(&tok) {
            if prev_was_number {
                has_value_unit = true;
            }
            prev_was_number = false;
            continue;
        }
        if TELEMETRY_WORDS.contains(&tok) {
            has_telemetry_word = true;
            prev_was_number = false;
            continue;
        }
        return false;
    }

    has_value_unit || (has_telemetry_word && has_percent)
}

fn collapse_ascii_spaces_trim(s: String) -> String {
    let trimmed = s.trim();
    if trimmed.len() == s.len() && !s.contains('\t') && !s.contains("  ") {
        return s;
    }
    let mut out = String::with_capacity(trimmed.len());
    for part in trimmed.split([' ', '\t']).filter(|part| !part.is_empty()) {
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(part);
    }
    out
}

/// Strip dynamic telemetry segments (quota, expiry, remaining days) from a node tag while
/// preserving static identifiers like `(#N)`, `(1)`, `[2D]`, `[10 Gbps]`, `vless`, and `Europe 1.1`.
pub fn strip_dynamic_server_telemetry(name: &str) -> String {
    let orig = name.trim();
    if orig.is_empty() {
        return String::new();
    }
    let bytes = orig.as_bytes();
    let len = bytes.len();
    let mut out = String::with_capacity(len);
    let mut i = 0usize;
    let mut removed_bracket = false;

    while i < len {
        let b = bytes[i];
        if b == b'[' || b == b'(' {
            let close_b = if b == b'[' { b']' } else { b')' };
            let mut depth = 0usize;
            let mut close_idx: Option<usize> = None;
            let mut j = i;
            while j < len {
                if bytes[j] == b {
                    depth += 1;
                } else if bytes[j] == close_b {
                    depth -= 1;
                    if depth == 0 {
                        close_idx = Some(j);
                        break;
                    }
                }
                j += 1;
            }
            if let Some(cidx) = close_idx {
                let inner = &orig[i + 1..cidx];
                if is_dynamic_telemetry_segment(inner) {
                    removed_bracket = true;
                    i = cidx + 1;
                    continue;
                }
                out.push_str(&orig[i..=cidx]);
                i = cidx + 1;
                continue;
            }
        }
        if let Some(ch) = orig[i..].chars().next() {
            out.push(ch);
            i += ch.len_utf8();
        } else {
            break;
        }
    }

    out = collapse_ascii_spaces_trim(out);
    if removed_bracket {
        for d_tail in [" |", " \u{2022}", " \u{2014}", " \u{2013}", " -"] {
            if out.len() > d_tail.len()
                && let Some(stripped) = out.strip_suffix(d_tail)
            {
                let end = stripped.trim_end().len();
                out.truncate(end);
                break;
            }
        }
    }

    const DELIMITERS: &[&str] = &[" | ", " \u{2022} ", " \u{2014} ", " \u{2013} ", " - "];
    loop {
        let mut best: Option<(usize, &str)> = None;
        for &sep in DELIMITERS {
            if let Some(idx) = out.rfind(sep)
                && idx > 0
                && best.is_none_or(|(prev_idx, _)| idx > prev_idx)
            {
                best = Some((idx, sep));
            }
        }
        let Some((best_idx, best_sep)) = best else {
            break;
        };
        let tail = &out[best_idx + best_sep.len()..];
        if !is_dynamic_telemetry_segment(tail) {
            break;
        }
        let end = out[..best_idx].trim_end().len();
        out.truncate(end);
    }

    if out.is_empty() {
        orig.to_string()
    } else {
        out
    }
}

const SERVER_FILTER_PROTOCOL_SUFFIXES: &[&str] = &[
    "vless",
    "vmess",
    "trojan",
    "ss",
    "shadowsocks",
    "hy2",
    "hysteria2",
    "hysteria",
    "tuic",
    "wg",
    "wireguard",
    "awg",
    "warp",
    "anytls",
    "naive",
    "mieru",
    "snell",
    "sudoku",
    "masque",
    "trusttunnel",
    "tewfai",
    "shadowtls",
    "openconnect",
    "openvpn",
    "fptn",
    "tor",
    "tailscale",
    "socks",
    "http",
    "ssh",
];

fn strip_server_filter_type_suffix(raw: &str) -> &str {
    let trimmed = raw.trim();
    for (open, close) in [('(', ')'), ('[', ']')] {
        if let Some(after) = trimmed.strip_suffix(close)
            && let Some(idx) = after.rfind(open)
        {
            let suffix = after[idx + 1..].trim();
            let looks_like_proto = SERVER_FILTER_PROTOCOL_SUFFIXES
                .iter()
                .any(|known| suffix.eq_ignore_ascii_case(known));
            if looks_like_proto {
                return after[..idx].trim();
            }
        }
    }
    trimmed
}

/// Compare a live server `tag` against a saved `filter` string, tolerating source prefix
/// variations and dynamic telemetry segments without collapsing numbered or protocol labels.
pub fn server_filter_name_matches(tag: &str, filter: &str, known_prefixes: &[String]) -> bool {
    let tag_trim = tag.trim();
    let flt_trim = filter.trim();
    if flt_trim.is_empty() || tag_trim.is_empty() {
        return false;
    }
    if tag_trim == flt_trim {
        return true;
    }
    let tag_unp = strip_node_tag_prefix(tag_trim, known_prefixes).trim();
    let flt_unp = strip_node_tag_prefix(flt_trim, known_prefixes).trim();
    if !tag_unp.is_empty() && tag_unp == flt_unp {
        return true;
    }

    let tag_canon = strip_dynamic_server_telemetry(tag_trim);
    let flt_canon = strip_dynamic_server_telemetry(flt_trim);
    if !tag_canon.is_empty() && (tag_canon == flt_trim || tag_canon == flt_canon) {
        return true;
    }
    let tag_unp_canon = strip_dynamic_server_telemetry(tag_unp);
    let flt_unp_canon = strip_dynamic_server_telemetry(flt_unp);
    if !tag_unp_canon.is_empty() && (tag_unp_canon == flt_unp || tag_unp_canon == flt_unp_canon) {
        return true;
    }

    let tag_notype = strip_server_filter_type_suffix(tag_unp);
    let flt_notype = strip_server_filter_type_suffix(flt_unp);
    !tag_notype.is_empty() && !flt_notype.is_empty() && tag_notype == flt_notype
}

struct CompiledTagFilter<'a> {
    pattern: &'a str,
    pattern_lower: String,
    regex: Option<ReusableRegex>,
    needs_telemetry_match: bool,
}

impl<'a> CompiledTagFilter<'a> {
    fn new(raw_pattern: &'a str) -> Option<Self> {
        if raw_pattern.is_empty() {
            return None;
        }
        let pattern = raw_pattern.trim();
        let canonical = strip_dynamic_server_telemetry(pattern);
        let regex = CompiledRegex::new(pattern).map(ReusableRegex::new);
        Some(Self {
            pattern,
            pattern_lower: pattern.to_lowercase(),
            regex,
            needs_telemetry_match: !pattern.is_empty()
                && !canonical.is_empty()
                && canonical != pattern,
        })
    }

    fn matches(
        &mut self,
        tag: &str,
        known_prefixes: &[String],
        tag_lower: &mut Option<String>,
    ) -> bool {
        if self.pattern.is_empty() {
            return false;
        }
        if self.regex.as_mut().is_some_and(|regex| regex.is_match(tag)) {
            return true;
        }
        let tag_lower = tag_lower.get_or_insert_with(|| tag.to_lowercase());
        if tag_lower.contains(&self.pattern_lower) {
            return true;
        }
        self.needs_telemetry_match && server_filter_name_matches(tag, self.pattern, known_prefixes)
    }

    fn matches_with_prefix(
        &mut self,
        tag: &str,
        prefix: Option<&String>,
        tag_lower: &mut Option<String>,
    ) -> bool {
        let prefixes: &[String] = match prefix {
            Some(prefix) => std::slice::from_ref(prefix),
            None => &[],
        };
        self.matches(tag, prefixes, tag_lower)
    }
}

fn lowercase_keywords(keywords: &[String]) -> Vec<String> {
    keywords
        .iter()
        .map(|keyword| keyword.trim())
        .filter(|keyword| !keyword.is_empty())
        .map(str::to_lowercase)
        .collect()
}

fn lowercase_subscription_name(name: &str) -> String {
    // Share-link fragments keep node names percent-encoded until the link is decoded.
    if name.contains('%') {
        url_decode_percent(name).to_lowercase()
    } else {
        name.to_lowercase()
    }
}

fn subscription_keyword_passes_normalized(
    name_lower: &str,
    include: &[String],
    exclude: &[String],
) -> bool {
    if exclude.iter().any(|keyword| name_lower.contains(keyword)) {
        return false;
    }
    include.is_empty() || include.iter().any(|keyword| name_lower.contains(keyword))
}

fn subscription_keyword_passes_lowercase(
    name: &str,
    include: &[String],
    exclude: &[String],
) -> bool {
    let name_lower = lowercase_subscription_name(name);
    subscription_keyword_passes_normalized(&name_lower, include, exclude)
}

/// Case-insensitive Unicode substring check matching `subscription_keyword_name_passes` from 1.8.x:
/// `exclude` rules always reject first; when `include` has non-empty entries, at least one must match.
pub(crate) fn subscription_keyword_passes(
    name: &str,
    include: &[String],
    exclude: &[String],
) -> bool {
    let include_lower = lowercase_keywords(include);
    let exclude_lower = lowercase_keywords(exclude);
    subscription_keyword_passes_lowercase(name, &include_lower, &exclude_lower)
}

/// A per-source filter plan. Regex NFAs and static keyword normalization are built once,
/// then reused for every parsed node from the same subscription.
pub(super) struct CompiledSourceFilter<'a> {
    source: &'a OutboundSource,
    prefix: Option<&'a String>,
    include_keywords_lower: Vec<String>,
    exclude_keywords_lower: Vec<String>,
    allow_filter: Option<CompiledTagFilter<'a>>,
    deny_filter: Option<CompiledTagFilter<'a>>,
}

impl<'a> CompiledSourceFilter<'a> {
    pub(super) fn new(source: &'a OutboundSource) -> Self {
        let prefix = (source.prefix_nodes && !source.node_prefix.trim().is_empty())
            .then_some(&source.node_prefix);
        Self {
            source,
            prefix,
            include_keywords_lower: lowercase_keywords(
                &source.subscription_filter_include_keywords,
            ),
            exclude_keywords_lower: lowercase_keywords(
                &source.subscription_filter_exclude_keywords,
            ),
            allow_filter: CompiledTagFilter::new(&source.filter_allow_regex),
            deny_filter: CompiledTagFilter::new(&source.filter_deny_regex),
        }
    }

    pub(super) fn passes(&mut self, tag: &str, country: &str) -> bool {
        let source = self.source;
        if !source.include_countries.is_empty()
            && !country.is_empty()
            && !source
                .include_countries
                .iter()
                .any(|candidate| candidate.eq_ignore_ascii_case(country))
        {
            return false;
        }
        if !source.exclude_countries.is_empty()
            && !country.is_empty()
            && source
                .exclude_countries
                .iter()
                .any(|candidate| candidate.eq_ignore_ascii_case(country))
        {
            return false;
        }
        let mut tag_lower = None;
        if !self.include_keywords_lower.is_empty() || !self.exclude_keywords_lower.is_empty() {
            if tag.contains('%') {
                let name_lower = lowercase_subscription_name(tag);
                if !subscription_keyword_passes_normalized(
                    &name_lower,
                    &self.include_keywords_lower,
                    &self.exclude_keywords_lower,
                ) {
                    return false;
                }
            } else {
                let tag_lower = tag_lower.get_or_insert_with(|| tag.to_lowercase());
                if !subscription_keyword_passes_normalized(
                    tag_lower,
                    &self.include_keywords_lower,
                    &self.exclude_keywords_lower,
                ) {
                    return false;
                }
            }
        }
        if let Some(filter) = self.allow_filter.as_mut()
            && !filter.matches_with_prefix(tag, self.prefix, &mut tag_lower)
        {
            return false;
        }
        if let Some(filter) = self.deny_filter.as_mut()
            && filter.matches_with_prefix(tag, self.prefix, &mut tag_lower)
        {
            return false;
        }
        true
    }

    pub(super) fn deny_matches_without_prefix(&mut self, tag: &str) -> bool {
        let mut tag_lower = None;
        self.deny_filter
            .as_mut()
            .is_some_and(|filter| filter.matches_with_prefix(tag, None, &mut tag_lower))
    }

    pub(super) fn subscription_excludes_pass(&self, name: &str) -> bool {
        subscription_keyword_passes_lowercase(name, &[], &self.exclude_keywords_lower)
    }
}

#[cfg(test)]
pub(super) fn passes_source_filters(src: &OutboundSource, tag: &str, country: &str) -> bool {
    let mut filter = CompiledSourceFilter::new(src);
    filter.passes(tag, country)
}

pub(super) fn strip_node_tag_prefix<'a>(tag: &'a str, known_prefixes: &[String]) -> &'a str {
    let mut t = tag.trim();
    if let Some(rest) = t.strip_prefix('[')
        && let Some((_, tail)) = rest.split_once(']')
    {
        t = tail.trim();
    }
    for prefix in known_prefixes {
        let p = prefix.trim();
        if !p.is_empty()
            && let Some(after) = t.strip_prefix(p)
            && after.starts_with(char::is_whitespace)
        {
            t = after.trim();
            break;
        }
    }
    t
}

#[cfg(test)]
mod tests {
    use super::{is_dynamic_telemetry_segment, normalize_telemetry_text};

    #[test]
    fn telemetry_tokenization_preserves_delimiters_and_single_token_labels() {
        for value in ["2D", "3d", " - 2d | ", " | : ; "] {
            assert!(!is_dynamic_telemetry_segment(value), "{value:?}");
        }
        for value in ["2d / left", "12,5 GB | remaining", "5гб", "2d + 3h"] {
            assert!(is_dynamic_telemetry_segment(value), "{value:?}");
        }
        assert!(!is_dynamic_telemetry_segment("12 GB | vless"));
    }
    #[test]
    fn telemetry_normalization_borrows_unchanged_ascii() {
        let value = "12.5 gb remaining | server-01";
        assert!(matches!(
            normalize_telemetry_text(value),
            std::borrow::Cow::Borrowed(normalized) if normalized == value
        ));
    }

    #[test]
    fn telemetry_normalization_preserves_required_ascii_and_russian_rules() {
        assert_eq!(
            normalize_telemetry_text("12,5 GB ОСТАЛОСЬ"),
            "12.5 gb осталось"
        );
        assert_eq!(normalize_telemetry_text("12, 5 GB"), "12, 5 gb");
        assert_eq!(normalize_telemetry_text("a\tb"), "a b");
    }
}

// Server-filter specification evaluation is kept together here so the config compiler
// only resolves section/balancer inputs and consumes the resulting filter plan.

#[derive(Debug, Clone, Copy, Default)]
struct OutboundFilterMeta<'a> {
    protocol: &'a str,
    transport: &'a str,
    security: &'a str,
    port: u16,
}

struct FilterCriteria<'a> {
    prefixes: &'a [String],
    outbounds_filter: &'a [CompiledServerNameFilter<'a>],
    regexes: &'a mut [crate::simple_regex::ReusableRegex],
    regex_configured: bool,
    countries: &'a [String],
    countries_configured: bool,
    proxy_params_enabled: bool,
    proxy_operator_or: bool,
    protocols: &'a [String],
    transports: &'a [String],
    securities: &'a [String],
    ports: &'a [PortFilter],
    ports_configured: bool,
}

pub(super) fn push_unique_trimmed(target: &mut Vec<String>, items: &[String]) {
    for raw in items {
        let s = raw.trim();
        if !s.is_empty() && !target.iter().any(|existing| existing == s) {
            target.push(s.to_string());
        }
    }
}

fn json_string_list(obj: &Map<String, Value>, key: &str) -> Vec<String> {
    match obj.get(key) {
        Some(Value::Array(arr)) => arr
            .iter()
            .filter_map(|v| match v {
                Value::String(s) => {
                    let t = s.trim();
                    (!t.is_empty()).then(|| t.to_string())
                }
                Value::Number(n) => Some(n.to_string()),
                _ => None,
            })
            .collect(),
        Some(Value::String(s)) => {
            let t = s.trim();
            if t.is_empty() {
                Vec::new()
            } else {
                vec![t.to_string()]
            }
        }
        _ => Vec::new(),
    }
}

fn json_flag_enabled(obj: &Map<String, Value>, key: &str) -> bool {
    match obj.get(key) {
        Some(Value::Bool(b)) => *b,
        Some(Value::String(s)) => {
            let value = s.trim();
            value == "1"
                || value.eq_ignore_ascii_case("true")
                || value.eq_ignore_ascii_case("yes")
                || value.eq_ignore_ascii_case("on")
        }
        Some(Value::Number(n)) => n.as_i64() == Some(1),
        _ => false,
    }
}

#[cfg(test)]
mod json_flag_tests {
    use super::*;

    #[test]
    fn parses_boolean_strings_without_temporary_casefold_strings() {
        let values = serde_json::json!({
            "one": "1",
            "true": "TrUe",
            "yes": "YES",
            "on": "On",
            "false": "OfF",
            "empty": "  ",
            "numeric_one": 1,
            "numeric_two": 2,
            "boolean": true
        });
        let values = values.as_object().expect("JSON object");

        for key in ["one", "true", "yes", "on", "numeric_one", "boolean"] {
            assert!(json_flag_enabled(values, key), "{key} should be enabled");
        }
        for key in ["false", "empty", "numeric_two", "missing"] {
            assert!(!json_flag_enabled(values, key), "{key} should be disabled");
        }
    }
}

impl ServerFilterSpec {
    pub(super) fn from_json_map(obj: &Map<String, Value>) -> Self {
        let filter_mode = obj
            .get("filter_mode")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_ascii_lowercase();
        let detect_server_country = obj
            .get("detect_server_country")
            .and_then(Value::as_str)
            .unwrap_or("flag_emoji")
            .trim()
            .to_ascii_lowercase();
        let mut include_countries = json_string_list(obj, "include_countries");
        push_unique_trimmed(
            &mut include_countries,
            &json_string_list(obj, "include_country_flags"),
        );
        let mut include_outbounds = json_string_list(obj, "include_outbounds");
        push_unique_trimmed(
            &mut include_outbounds,
            &json_string_list(obj, "include_servers"),
        );
        let mut include_securities = json_string_list(obj, "include_securities");
        push_unique_trimmed(
            &mut include_securities,
            &json_string_list(obj, "include_security_types"),
        );
        let mut exclude_countries = json_string_list(obj, "exclude_countries");
        push_unique_trimmed(
            &mut exclude_countries,
            &json_string_list(obj, "exclude_country_flags"),
        );
        let mut exclude_outbounds = json_string_list(obj, "exclude_outbounds");
        push_unique_trimmed(
            &mut exclude_outbounds,
            &json_string_list(obj, "exclude_servers"),
        );
        let mut exclude_securities = json_string_list(obj, "exclude_securities");
        push_unique_trimmed(
            &mut exclude_securities,
            &json_string_list(obj, "exclude_security_types"),
        );
        Self {
            filter_mode,
            detect_server_country,
            include_prefixes: json_string_list(obj, "include_prefixes"),
            include_countries,
            include_outbounds,
            include_regex: json_string_list(obj, "include_regex"),
            include_proxy_parameters: json_flag_enabled(obj, "include_proxy_parameters"),
            include_protocols: json_string_list(obj, "include_protocols"),
            include_transports: json_string_list(obj, "include_transports"),
            include_securities,
            include_ports: json_string_list(obj, "include_ports"),
            exclude_prefixes: json_string_list(obj, "exclude_prefixes"),
            exclude_countries,
            exclude_outbounds,
            exclude_regex: json_string_list(obj, "exclude_regex"),
            exclude_proxy_parameters: json_flag_enabled(obj, "exclude_proxy_parameters"),
            exclude_protocols: json_string_list(obj, "exclude_protocols"),
            exclude_transports: json_string_list(obj, "exclude_transports"),
            exclude_securities,
            exclude_ports: json_string_list(obj, "exclude_ports"),
        }
    }

    fn has_include_rules(&self) -> bool {
        !self.include_prefixes.is_empty()
            || !self.include_countries.is_empty()
            || !self.include_outbounds.is_empty()
            || self.include_regex.iter().any(|r| !r.trim().is_empty())
            || (self.include_proxy_parameters
                && (!self.include_protocols.is_empty()
                    || !self.include_transports.is_empty()
                    || !self.include_securities.is_empty()
                    || !self.include_ports.is_empty()))
    }

    fn has_exclude_rules(&self) -> bool {
        !self.exclude_prefixes.is_empty()
            || !self.exclude_countries.is_empty()
            || !self.exclude_outbounds.is_empty()
            || self.exclude_regex.iter().any(|r| !r.trim().is_empty())
            || (self.exclude_proxy_parameters
                && (!self.exclude_protocols.is_empty()
                    || !self.exclude_transports.is_empty()
                    || !self.exclude_securities.is_empty()
                    || !self.exclude_ports.is_empty()))
    }

    pub(super) fn has_any_rule(&self) -> bool {
        self.has_include_rules() || self.has_exclude_rules()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct PortFilter {
    start: u16,
    end: u16,
}

impl PortFilter {
    fn matches(self, port: u16) -> bool {
        port > 0 && (self.start..=self.end).contains(&port)
    }
}

fn parse_port_filter_condition(cond: &str) -> Option<PortFilter> {
    let clean = cond.trim();
    if clean.is_empty() {
        return None;
    }
    if let Some((lo_s, hi_s)) = clean.split_once(['-', ':']) {
        let (Ok(start), Ok(end)) = (lo_s.trim().parse::<u16>(), hi_s.trim().parse::<u16>())
        else {
            return None;
        };
        return Some(PortFilter { start, end });
    }
    let port = clean.parse::<u16>().ok()?;
    Some(PortFilter {
        start: port,
        end: port,
    })
}

fn compile_port_filters(filters: &[String]) -> Vec<PortFilter> {
    filters
        .iter()
        .filter_map(|filter| parse_port_filter_condition(filter))
        .collect()
}

fn build_outbound_filter_meta_map<'a, O: std::borrow::Borrow<Value>>(
    outbounds: &'a [O],
) -> HashMap<&'a str, OutboundFilterMeta<'a>> {
    let mut map = HashMap::with_capacity(outbounds.len());
    for ob_ref in outbounds {
        let ob = ob_ref.borrow();
        let Some(tag) = ob.get("tag").and_then(Value::as_str) else {
            continue;
        };
        let protocol = ob
            .get("type")
            .and_then(Value::as_str)
            .map(str::trim)
            .unwrap_or("");
        let transport = ob
            .pointer("/transport/type")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| {
                if protocol.eq_ignore_ascii_case("hysteria2")
                    || protocol.eq_ignore_ascii_case("tuic")
                {
                    "quic"
                } else if !protocol.is_empty()
                    && !protocol.eq_ignore_ascii_case("urltest")
                    && !protocol.eq_ignore_ascii_case("selector")
                    && !protocol.eq_ignore_ascii_case("direct")
                    && !protocol.eq_ignore_ascii_case("block")
                {
                    "tcp"
                } else {
                    ""
                }
            });
        let security = if ob.pointer("/tls/reality/enabled").and_then(Value::as_bool) == Some(true)
        {
            "reality"
        } else if ob.pointer("/tls/enabled").and_then(Value::as_bool) == Some(true)
            || ob
                .get("tls")
                .and_then(Value::as_object)
                .is_some_and(|t| t.get("enabled").and_then(Value::as_bool) != Some(false))
        {
            "tls"
        } else if !protocol.is_empty() {
            "none"
        } else {
            ""
        };
        let port = ob
            .get("server_port")
            .and_then(Value::as_u64)
            .and_then(|p| u16::try_from(p).ok())
            .unwrap_or(0);
        map.insert(
            tag,
            OutboundFilterMeta {
                protocol,
                transport,
                security,
                port,
            },
        );
    }
    map
}

pub(super) fn prefix_matches_tag(
    tag: &str,
    tag_srcs: &[&OutboundSource],
    raw_prefix: &str,
) -> bool {
    let prefix = raw_prefix
        .trim()
        .trim_start_matches('[')
        .trim_end_matches(']')
        .trim();
    if prefix.is_empty() {
        return false;
    }
    if tag_srcs.iter().any(|source| {
        source.id.eq_ignore_ascii_case(prefix)
            || source.name.trim().eq_ignore_ascii_case(prefix)
            || source
                .node_prefix
                .trim()
                .trim_start_matches('[')
                .trim_end_matches(']')
                .trim()
                .eq_ignore_ascii_case(prefix)
    }) {
        return true;
    }

    if let Some(after_open) = tag.strip_prefix('[') {
        after_open
            .get(..prefix.len())
            .is_some_and(|candidate| candidate.eq_ignore_ascii_case(prefix))
            && after_open.as_bytes().get(prefix.len()) == Some(&b']')
    } else {
        tag.get(..prefix.len())
            .is_some_and(|candidate| candidate.eq_ignore_ascii_case(prefix))
            && matches!(tag.as_bytes().get(prefix.len()), Some(b' ') | Some(b'_'))
    }
}

fn display_name_for_filter<'a>(
    tag: &'a str,
    tag_srcs: &[&OutboundSource],
    known_prefixes: &[String],
) -> &'a str {
    let mut name = strip_node_tag_prefix(tag, known_prefixes);
    for src in tag_srcs {
        if let Some(after) = name
            .strip_prefix(&src.id)
            .and_then(|rest| rest.strip_prefix('_'))
        {
            let trimmed = after.trim();
            if !trimmed.is_empty() {
                name = trimmed;
                break;
            }
        }
    }
    name
}

struct CompiledServerNameFilter<'a> {
    trimmed: &'a str,
    unprefixed: &'a str,
    canonical: String,
    unprefixed_canonical: String,
    without_type: &'a str,
}

impl<'a> CompiledServerNameFilter<'a> {
    fn new(raw: &'a str, known_prefixes: &[String]) -> Self {
        let trimmed = raw.trim();
        let unprefixed = strip_node_tag_prefix(trimmed, known_prefixes).trim();
        Self {
            trimmed,
            unprefixed,
            canonical: strip_dynamic_server_telemetry(trimmed),
            unprefixed_canonical: strip_dynamic_server_telemetry(unprefixed),
            without_type: strip_server_filter_type_suffix(unprefixed),
        }
    }
}

struct ServerNameCandidate<'a> {
    trimmed: &'a str,
    unprefixed: &'a str,
    canonical: Option<String>,
    unprefixed_canonical: Option<String>,
}

impl<'a> ServerNameCandidate<'a> {
    fn new(raw: &'a str, known_prefixes: &[String]) -> Self {
        let trimmed = raw.trim();
        Self {
            trimmed,
            unprefixed: strip_node_tag_prefix(trimmed, known_prefixes).trim(),
            canonical: None,
            unprefixed_canonical: None,
        }
    }

    fn matches_filter(&mut self, filter: &CompiledServerNameFilter<'_>) -> bool {
        if self.trimmed.is_empty() || filter.trimmed.is_empty() {
            return false;
        }
        if self.trimmed == filter.trimmed {
            return true;
        }
        if !self.unprefixed.is_empty() && self.unprefixed == filter.unprefixed {
            return true;
        }

        let canonical = self
            .canonical
            .get_or_insert_with(|| strip_dynamic_server_telemetry(self.trimmed));
        if !canonical.is_empty()
            && (canonical.as_str() == filter.trimmed
                || canonical.as_str() == filter.canonical.as_str())
        {
            return true;
        }

        let unprefixed_canonical = self
            .unprefixed_canonical
            .get_or_insert_with(|| strip_dynamic_server_telemetry(self.unprefixed));
        if !unprefixed_canonical.is_empty()
            && (unprefixed_canonical.as_str() == filter.unprefixed
                || unprefixed_canonical.as_str() == filter.unprefixed_canonical.as_str())
        {
            return true;
        }

        let without_type = strip_server_filter_type_suffix(self.unprefixed);
        !without_type.is_empty()
            && !filter.without_type.is_empty()
            && without_type == filter.without_type
    }
}

struct LazyCountryCode<'a> {
    tag: &'a str,
    display_name: &'a str,
    use_flag_only: bool,
    detection_enabled: bool,
    value: Option<String>,
}

impl<'a> LazyCountryCode<'a> {
    fn new(
        tag: &'a str,
        display_name: &'a str,
        use_flag_only: bool,
        detection_enabled: bool,
    ) -> Self {
        Self {
            tag,
            display_name,
            use_flag_only,
            detection_enabled,
            value: None,
        }
    }

    fn get(&mut self) -> &str {
        if self.value.is_none() {
            let value = if !self.detection_enabled {
                String::new()
            } else if self.use_flag_only {
                let mut country = extract_flag_emoji_country_code(self.display_name);
                if country.is_empty() {
                    country = extract_flag_emoji_country_code(self.tag);
                }
                country
            } else {
                detect_country_code(self.tag)
            };
            self.value = Some(value);
        }
        self.value.as_deref().unwrap_or("")
    }
}

fn candidate_matches_criteria(
    tag: &str,
    display_name: &str,
    country_code: &mut LazyCountryCode<'_>,
    tag_srcs: &[&OutboundSource],
    name_match: &mut Option<ServerNameCandidate<'_>>,
    ob_meta: Option<&OutboundFilterMeta>,
    criteria: &mut FilterCriteria<'_>,
) -> bool {
    let prefix_matched = !criteria.prefixes.is_empty()
        && criteria
            .prefixes
            .iter()
            .any(|p| prefix_matches_tag(tag, tag_srcs, p));
    let name_matched = !prefix_matched
        && ((!criteria.outbounds_filter.is_empty()
            && name_match.as_mut().is_some_and(|candidate| {
                criteria
                    .outbounds_filter
                    .iter()
                    .any(|filter| candidate.matches_filter(filter))
            }))
            || criteria
                .regexes
                .iter_mut()
                .any(|regex| regex.is_match(tag) || regex.is_match(display_name)));
    let country_matched = !prefix_matched && !name_matched && criteria.countries_configured && {
        let country_code = country_code.get();
        !country_code.is_empty()
            && criteria
                .countries
                .iter()
                .any(|country| country.trim().eq_ignore_ascii_case(country_code))
    };
    let base_configured = !criteria.prefixes.is_empty()
        || !criteria.outbounds_filter.is_empty()
        || criteria.regex_configured
        || criteria.countries_configured;
    let base_matches = prefix_matched || name_matched || country_matched;

    if !criteria.proxy_params_enabled {
        return base_matches;
    }
    if criteria.proxy_operator_or {
        if base_matches {
            return true;
        }
    } else if base_configured && !base_matches {
        return false;
    }

    let proto = ob_meta.map(|m| m.protocol).unwrap_or("");
    let trans = ob_meta.map(|m| m.transport).unwrap_or("");
    let sec = ob_meta.map(|m| m.security).unwrap_or("");
    let port = ob_meta.map(|m| m.port).unwrap_or(0);

    let attr_matches = |val: &str, selected: &[String]| -> bool {
        if selected.is_empty() {
            true
        } else {
            !val.is_empty() && selected.iter().any(|s| s.eq_ignore_ascii_case(val))
        }
    };
    let port_matches = |p: u16| -> bool {
        if !criteria.ports_configured {
            true
        } else {
            p > 0 && criteria.ports.iter().any(|filter| filter.matches(p))
        }
    };

    if criteria.proxy_operator_or {
        let any_param = (!criteria.protocols.is_empty() && attr_matches(proto, criteria.protocols))
            || (!criteria.transports.is_empty() && attr_matches(trans, criteria.transports))
            || (!criteria.securities.is_empty() && attr_matches(sec, criteria.securities))
            || (criteria.ports_configured && port_matches(port));
        return base_matches || any_param;
    }

    let eff_base = if !base_configured { true } else { base_matches };
    let all_params = attr_matches(proto, criteria.protocols)
        && attr_matches(trans, criteria.transports)
        && attr_matches(sec, criteria.securities)
        && port_matches(port);
    eff_base && all_params
}

pub(super) fn apply_server_filter_spec<O: std::borrow::Borrow<Value>>(
    tags: &[String],
    spec: &ServerFilterSpec,
    sources: &[OutboundSource],
    source_tag_map: &HashMap<String, Vec<String>>,
    outbounds: &[O],
) -> Vec<String> {
    let mode = spec.filter_mode.trim();
    if mode.eq_ignore_ascii_case("disabled")
        || mode.eq_ignore_ascii_case("all")
        || !spec.has_any_rule()
    {
        return tags.to_vec();
    }
    if tags.is_empty() {
        return Vec::new();
    }

    let include_mode = mode.eq_ignore_ascii_case("include");
    let exclude_mode = mode.eq_ignore_ascii_case("exclude");
    let has_include_rules = spec.has_include_rules();
    let evaluate_include = include_mode || (!exclude_mode && has_include_rules);
    let evaluate_exclude = !include_mode;

    let include_regex_configured = evaluate_include
        && spec
            .include_regex
            .iter()
            .any(|pattern| !pattern.trim().is_empty());
    let exclude_regex_configured = evaluate_exclude
        && spec
            .exclude_regex
            .iter()
            .any(|pattern| !pattern.trim().is_empty());
    let include_countries_configured = evaluate_include
        && spec
            .include_countries
            .iter()
            .any(|country| !country.trim().is_empty());
    let exclude_countries_configured = evaluate_exclude
        && spec
            .exclude_countries
            .iter()
            .any(|country| !country.trim().is_empty());
    let has_country_filter = include_countries_configured || exclude_countries_configured;

    let detect_mode = spec.detect_server_country.trim();
    let disable_country_detect = detect_mode.eq_ignore_ascii_case("none")
        || detect_mode == "0"
        || detect_mode.eq_ignore_ascii_case("false")
        || detect_mode.eq_ignore_ascii_case("off")
        || detect_mode.eq_ignore_ascii_case("disabled");
    let use_flag_only = detect_mode.eq_ignore_ascii_case("flag_emoji");
    let needs_country = has_country_filter && !disable_country_detect;

    let needs_display_name =
        include_regex_configured || exclude_regex_configured || (needs_country && use_flag_only);
    let needs_prefix_match = (evaluate_include && !spec.include_prefixes.is_empty())
        || (evaluate_exclude && !spec.exclude_prefixes.is_empty());
    let needs_outbound_name_match = (evaluate_include && !spec.include_outbounds.is_empty())
        || (evaluate_exclude && !spec.exclude_outbounds.is_empty());
    let needs_source_map = needs_prefix_match || needs_display_name;
    let needs_known_prefixes = needs_display_name || needs_outbound_name_match;

    let known_prefixes: Vec<String> = if needs_known_prefixes {
        sources
            .iter()
            .filter(|s| s.prefix_nodes && !s.node_prefix.trim().is_empty())
            .map(|s| s.node_prefix.trim().to_string())
            .collect()
    } else {
        Vec::new()
    };

    let include_outbounds_filter = if evaluate_include {
        spec.include_outbounds
            .iter()
            .map(|filter| CompiledServerNameFilter::new(filter, &known_prefixes))
            .collect::<Vec<_>>()
    } else {
        Vec::new()
    };
    let exclude_outbounds_filter = if evaluate_exclude {
        spec.exclude_outbounds
            .iter()
            .map(|filter| CompiledServerNameFilter::new(filter, &known_prefixes))
            .collect::<Vec<_>>()
    } else {
        Vec::new()
    };

    let mut tag_sources: HashMap<&str, Vec<&OutboundSource>> = HashMap::new();
    if needs_source_map {
        let src_by_id: HashMap<&str, &OutboundSource> =
            sources.iter().map(|s| (s.id.as_str(), s)).collect();
        for (src_id, src_tags) in source_tag_map {
            if let Some(&src) = src_by_id.get(src_id.as_str()) {
                for tag in src_tags {
                    let list = tag_sources.entry(tag.as_str()).or_default();
                    if !list.iter().any(|existing| existing.id == src.id) {
                        list.push(src);
                    }
                }
            }
        }
    }

    let compile_regexes = |patterns: &[String]| {
        patterns
            .iter()
            .filter_map(|pattern| {
                crate::simple_regex::CompiledRegex::new(pattern.trim())
                    .map(crate::simple_regex::ReusableRegex::new)
            })
            .collect::<Vec<_>>()
    };
    let mut inc_regexes = if evaluate_include {
        compile_regexes(&spec.include_regex)
    } else {
        Vec::new()
    };
    let mut exc_regexes = if evaluate_exclude {
        compile_regexes(&spec.exclude_regex)
    } else {
        Vec::new()
    };
    let include_port_filters = if evaluate_include
        && spec.include_proxy_parameters
        && !spec.include_ports.is_empty()
    {
        compile_port_filters(&spec.include_ports)
    } else {
        Vec::new()
    };
    let exclude_port_filters = if evaluate_exclude
        && spec.exclude_proxy_parameters
        && !spec.exclude_ports.is_empty()
    {
        compile_port_filters(&spec.exclude_ports)
    } else {
        Vec::new()
    };

    let mut inc_criteria = FilterCriteria {
        prefixes: &spec.include_prefixes,
        outbounds_filter: &include_outbounds_filter,
        regexes: &mut inc_regexes,
        regex_configured: include_regex_configured,
        countries: &spec.include_countries,
        countries_configured: include_countries_configured,
        proxy_params_enabled: evaluate_include && spec.include_proxy_parameters,
        proxy_operator_or: false,
        protocols: &spec.include_protocols,
        transports: &spec.include_transports,
        securities: &spec.include_securities,
        ports: &include_port_filters,
        ports_configured: evaluate_include
            && spec.include_proxy_parameters
            && !spec.include_ports.is_empty(),
    };
    let mut exc_criteria = FilterCriteria {
        prefixes: &spec.exclude_prefixes,
        outbounds_filter: &exclude_outbounds_filter,
        regexes: &mut exc_regexes,
        regex_configured: exclude_regex_configured,
        countries: &spec.exclude_countries,
        countries_configured: exclude_countries_configured,
        proxy_params_enabled: evaluate_exclude && spec.exclude_proxy_parameters,
        proxy_operator_or: true,
        protocols: &spec.exclude_protocols,
        transports: &spec.exclude_transports,
        securities: &spec.exclude_securities,
        ports: &exclude_port_filters,
        ports_configured: evaluate_exclude
            && spec.exclude_proxy_parameters
            && !spec.exclude_ports.is_empty(),
    };

    let has_proxy_parameters =
        |protocols: &[String], transports: &[String], securities: &[String], ports: &[String]| {
            !(protocols.is_empty()
                && transports.is_empty()
                && securities.is_empty()
                && ports.is_empty())
        };
    let needs_outbound_meta = (evaluate_include
        && spec.include_proxy_parameters
        && has_proxy_parameters(
            &spec.include_protocols,
            &spec.include_transports,
            &spec.include_securities,
            &spec.include_ports,
        ))
        || (evaluate_exclude
            && spec.exclude_proxy_parameters
            && has_proxy_parameters(
                &spec.exclude_protocols,
                &spec.exclude_transports,
                &spec.exclude_securities,
                &spec.exclude_ports,
            ));
    let outbound_meta = needs_outbound_meta.then(|| build_outbound_filter_meta_map(outbounds));

    tags.iter()
        .filter(|tag| {
            let tag_srcs: &[&OutboundSource] = if needs_source_map {
                tag_sources
                    .get(tag.as_str())
                    .map(Vec::as_slice)
                    .unwrap_or(&[])
            } else {
                &[]
            };
            let display_name = if needs_display_name {
                display_name_for_filter(tag, tag_srcs, &known_prefixes)
            } else {
                tag.as_str()
            };
            let mut name_match =
                needs_outbound_name_match.then(|| ServerNameCandidate::new(tag, &known_prefixes));
            let mut country_code =
                LazyCountryCode::new(tag, display_name, use_flag_only, needs_country);
            let ob_meta = outbound_meta
                .as_ref()
                .and_then(|meta| meta.get(tag.as_str()));

            let is_included = !evaluate_include
                || candidate_matches_criteria(
                    tag,
                    display_name,
                    &mut country_code,
                    tag_srcs,
                    &mut name_match,
                    ob_meta,
                    &mut inc_criteria,
                );
            // Rejected candidates cannot be restored by exclusion rules.
            is_included
                && (!evaluate_exclude
                    || !candidate_matches_criteria(
                        tag,
                        display_name,
                        &mut country_code,
                        tag_srcs,
                        &mut name_match,
                        ob_meta,
                        &mut exc_criteria,
                    ))
        })
        .cloned()
        .collect()
}
#[cfg(test)]
mod outbound_filter_meta_tests {
    use super::*;

    #[test]
    fn outbound_filter_metadata_borrows_values_and_preserves_default_transport_rules() {
        let outbounds = vec![
            serde_json::json!({"tag": "hy2", "type": "Hysteria2", "server_port": 443}),
            serde_json::json!({
                "tag": "ws",
                "type": "VLESS",
                "transport": {"type": "WebSocket"},
                "tls": {"enabled": true},
                "server_port": 8443
            }),
            serde_json::json!({"tag": "direct", "type": "direct"}),
        ];

        let metadata = build_outbound_filter_meta_map(&outbounds);

        let hy2 = metadata.get("hy2").expect("Hysteria2 metadata");
        assert_eq!(hy2.protocol, "Hysteria2");
        assert_eq!(hy2.transport, "quic");
        assert_eq!(hy2.security, "none");
        assert_eq!(hy2.port, 443);

        let ws = metadata.get("ws").expect("WebSocket metadata");
        assert_eq!(ws.protocol, "VLESS");
        assert_eq!(ws.transport, "WebSocket");
        assert_eq!(ws.security, "tls");
        assert_eq!(ws.port, 8443);

        let direct = metadata.get("direct").expect("direct metadata");
        assert_eq!(direct.transport, "");
        assert_eq!(direct.security, "none");
    }
}

#[cfg(test)]
mod filter_country_criteria_tests {
    use super::*;

    fn cached_country_code(value: &str) -> LazyCountryCode<'static> {
        let mut country_code = LazyCountryCode::new("", "", false, true);
        country_code.value = Some(value.to_string());
        country_code
    }

    #[test]
    fn empty_country_entries_do_not_enable_proxy_parameter_base_filter() {
        let countries = vec!["  ".to_string()];
        let mut regexes = Vec::new();
        let mut criteria = FilterCriteria {
            prefixes: &[],
            outbounds_filter: &[],
            regexes: &mut regexes,
            regex_configured: false,
            countries: &countries,
            countries_configured: false,
            proxy_params_enabled: true,
            proxy_operator_or: false,
            protocols: &[],
            transports: &[],
            securities: &[],
            ports: &[],
            ports_configured: false,
        };

        let mut country_code = cached_country_code("");
        assert!(candidate_matches_criteria(
            "node",
            "node",
            &mut country_code,
            &[],
            &mut None,
            None,
            &mut criteria
        ));
    }

    #[test]
    fn configured_country_filter_requires_a_country_match() {
        let countries = vec!["NL".to_string()];
        let mut regexes = Vec::new();
        let mut criteria = FilterCriteria {
            prefixes: &[],
            outbounds_filter: &[],
            regexes: &mut regexes,
            regex_configured: false,
            countries: &countries,
            countries_configured: true,
            proxy_params_enabled: true,
            proxy_operator_or: false,
            protocols: &[],
            transports: &[],
            securities: &[],
            ports: &[],

            ports_configured: false,
        };

        let mut de = cached_country_code("DE");
        let mut nl = cached_country_code("NL");
        let mut nl_lower = cached_country_code("nl");
        assert!(!candidate_matches_criteria(
            "node",
            "node",
            &mut de,
            &[],
            &mut None,
            None,
            &mut criteria
        ));
        assert!(candidate_matches_criteria(
            "node",
            "node",
            &mut nl,
            &[],
            &mut None,
            None,
            &mut criteria
        ));
        assert!(candidate_matches_criteria(
            "node",
            "node",
            &mut nl_lower,
            &[],
            &mut None,
            None,
            &mut criteria
        ));
    }
}

#[cfg(test)]
mod server_filter_evaluation_tests {
    use super::*;

    #[test]
    fn telemetry_normalization_reuses_clean_string() {
        let original = String::from("Berlin (#1)");
        let original_ptr = original.as_ptr();
        let normalized = collapse_ascii_spaces_trim(original);
        assert_eq!(normalized, "Berlin (#1)");
        assert_eq!(normalized.as_ptr(), original_ptr);
    }

    #[test]
    fn telemetry_normalization_preserves_whitespace_and_suffix_semantics() {
        for (input, expected) in [
            ("  Berlin\t  (#1)  ", "Berlin (#1)"),
            ("Berlin [12 GiB] | 3 days", "Berlin"),
            ("Berlin | 12 GiB | 3 days", "Berlin"),
            ("Berlin\u{2003} | 12 GiB", "Berlin"),
            ("Berlin | [12 GiB]", "Berlin"),
            ("[12 GiB]", "[12 GiB]"),
            ("Berlin [10 Gbps]", "Berlin [10 Gbps]"),
        ] {
            assert_eq!(strip_dynamic_server_telemetry(input), expected, "{input}");
        }
    }

    fn run_prefix_filter(
        mode: &str,
        include_prefixes: &[&str],
        exclude_prefixes: &[&str],
        tags: &[&str],
    ) -> Vec<String> {
        let spec = ServerFilterSpec {
            filter_mode: mode.to_string(),
            include_prefixes: include_prefixes
                .iter()
                .map(|value| value.to_string())
                .collect(),
            exclude_prefixes: exclude_prefixes
                .iter()
                .map(|value| value.to_string())
                .collect(),
            ..ServerFilterSpec::default()
        };
        let owned_tags = tags.iter().map(|tag| tag.to_string()).collect::<Vec<_>>();
        let sources: Vec<OutboundSource> = Vec::new();
        let source_tag_map: HashMap<String, Vec<String>> = HashMap::new();
        let outbounds: Vec<Value> = Vec::new();

        apply_server_filter_spec(&owned_tags, &spec, &sources, &source_tag_map, &outbounds)
    }

    #[test]
    fn include_mode_ignores_exclude_criteria() {
        assert_eq!(
            run_prefix_filter("include", &["EU"], &["EU"], &["EU node", "US node"]),
            vec!["EU node".to_string()]
        );
    }

    #[test]
    fn exclude_mode_ignores_include_criteria() {
        assert_eq!(
            run_prefix_filter(
                "exclude",
                &["US"],
                &["US"],
                &["EU node", "US node", "Other"]
            ),
            vec!["EU node".to_string(), "Other".to_string()]
        );
    }

    #[test]
    fn mixed_mode_without_include_rules_applies_only_exclusions() {
        assert_eq!(
            run_prefix_filter("mixed", &[], &["US"], &["EU node", "US node", "Other"]),
            vec!["EU node".to_string(), "Other".to_string()]
        );
    }

    #[test]
    fn mixed_mode_combines_include_and_exclude_in_original_order() {
        assert_eq!(
            run_prefix_filter(
                "mixed",
                &["EU"],
                &["EU bad"],
                &["EU good", "US node", "EU bad node"]
            ),
            vec!["EU good".to_string()]
        );
    }

    #[test]
    fn mixed_mode_applies_exclusion_regex_after_include_filter() {
        let spec = ServerFilterSpec {
            filter_mode: "mixed".to_string(),
            include_prefixes: vec!["EU".to_string()],
            exclude_regex: vec!["blocked".to_string()],
            ..ServerFilterSpec::default()
        };
        let tags = vec![
            "US blocked".to_string(),
            "EU good".to_string(),
            "EU blocked".to_string(),
            "US good".to_string(),
            "EU backup".to_string(),
        ];
        let sources: Vec<OutboundSource> = Vec::new();
        let source_tag_map: HashMap<String, Vec<String>> = HashMap::new();
        let outbounds: Vec<Value> = Vec::new();

        assert_eq!(
            apply_server_filter_spec(&tags, &spec, &sources, &source_tag_map, &outbounds),
            vec!["EU good".to_string(), "EU backup".to_string()]
        );
    }

    #[test]
    fn prefix_match_skips_country_detection() {
        let prefixes = vec!["EU".to_string()];
        let countries = vec!["DE".to_string()];
        let mut regexes = Vec::new();
        let mut criteria = FilterCriteria {
            prefixes: &prefixes,
            outbounds_filter: &[],
            regexes: &mut regexes,
            regex_configured: false,
            countries: &countries,
            countries_configured: true,
            proxy_params_enabled: false,
            proxy_operator_or: false,
            protocols: &[],
            transports: &[],
            securities: &[],
            ports: &[],

            ports_configured: false,
        };
        let mut country_code = LazyCountryCode::new("EU Berlin", "EU Berlin", false, true);
        let mut name_match = None;

        assert!(candidate_matches_criteria(
            "EU Berlin",
            "EU Berlin",
            &mut country_code,
            &[],
            &mut name_match,
            None,
            &mut criteria,
        ));
        assert!(country_code.value.is_none());
    }

    #[test]
    fn disabled_country_detection_keeps_country_filter_unmatched() {
        let countries = vec!["DE".to_string()];
        let mut regexes = Vec::new();
        let mut criteria = FilterCriteria {
            prefixes: &[],
            outbounds_filter: &[],
            regexes: &mut regexes,
            regex_configured: false,
            countries: &countries,
            countries_configured: true,
            proxy_params_enabled: false,
            proxy_operator_or: false,
            protocols: &[],
            transports: &[],
            securities: &[],
            ports: &[],

            ports_configured: false,
        };
        let mut country_code = LazyCountryCode::new("DE Berlin", "DE Berlin", false, false);
        let mut name_match = None;

        assert!(!candidate_matches_criteria(
            "DE Berlin",
            "DE Berlin",
            &mut country_code,
            &[],
            &mut name_match,
            None,
            &mut criteria,
        ));
        assert_eq!(country_code.value.as_deref(), Some(""));
    }

    #[test]
    fn include_mode_without_include_rules_keeps_existing_empty_result() {
        assert!(run_prefix_filter("include", &[], &["US"], &["EU node", "US node"]).is_empty());
    }

    #[test]
    fn compiled_name_matcher_skips_normalization_for_exact_and_prefix_matches() {
        let prefixes = vec!["sub".to_string()];
        let exact_filter = CompiledServerNameFilter::new("same", &prefixes);
        let mut exact_candidate = ServerNameCandidate::new("same", &prefixes);
        assert!(exact_candidate.matches_filter(&exact_filter));
        assert!(exact_candidate.canonical.is_none());
        assert!(exact_candidate.unprefixed_canonical.is_none());

        let prefix_filter = CompiledServerNameFilter::new("DE Berlin", &prefixes);
        let mut prefix_candidate = ServerNameCandidate::new("sub DE Berlin", &prefixes);
        assert!(prefix_candidate.matches_filter(&prefix_filter));
        assert!(prefix_candidate.canonical.is_none());
        assert!(prefix_candidate.unprefixed_canonical.is_none());
    }

    #[test]
    fn compiled_name_matcher_preserves_telemetry_and_static_server_identity() {
        let prefixes = Vec::new();
        let mut telemetry_candidate =
            ServerNameCandidate::new("DE Berlin (#1) [151.02 GiB]", &prefixes);
        let telemetry_filter =
            CompiledServerNameFilter::new("DE Berlin (#1) [154.77 GiB]", &prefixes);
        assert!(telemetry_candidate.matches_filter(&telemetry_filter));

        let mut numbered_candidate = ServerNameCandidate::new("DE Berlin (#2)", &prefixes);
        let numbered_filter = CompiledServerNameFilter::new("DE Berlin (#1)", &prefixes);
        assert!(!numbered_candidate.matches_filter(&numbered_filter));

        let mut protocol_candidate = ServerNameCandidate::new("Frankfurt [VLESS]", &prefixes);
        let protocol_filter = CompiledServerNameFilter::new("Frankfurt", &prefixes);
        assert!(protocol_candidate.matches_filter(&protocol_filter));
    }

    #[test]
    fn compiled_outbound_name_filters_preserve_include_exclude_results() {
        let spec = ServerFilterSpec {
            filter_mode: "mixed".to_string(),
            include_outbounds: vec![
                "DE Berlin (#1) [154.77 GiB]".to_string(),
                "DE Berlin (#2)".to_string(),
            ],
            exclude_outbounds: vec!["DE Berlin (#2)".to_string()],
            ..ServerFilterSpec::default()
        };
        let tags = vec![
            "DE Berlin (#1) [151.02 GiB]".to_string(),
            "DE Berlin (#2)".to_string(),
            "NL Amsterdam".to_string(),
        ];
        let sources: Vec<OutboundSource> = Vec::new();
        let source_tag_map: HashMap<String, Vec<String>> = HashMap::new();
        let outbounds: Vec<Value> = Vec::new();

        assert_eq!(
            apply_server_filter_spec(&tags, &spec, &sources, &source_tag_map, &outbounds),
            vec!["DE Berlin (#1) [151.02 GiB]".to_string()]
        );
    }

    #[test]
    fn compiled_port_filters_preserve_exact_range_and_invalid_semantics() {
        let raw = vec![
            "443".to_string(),
            "8000-8100".to_string(),
            "9000:9010".to_string(),
            "bad".to_string(),
            "8100-8000".to_string(),
            "0".to_string(),
        ];
        let filters = compile_port_filters(&raw);
        assert_eq!(filters.len(), 5);
        assert!(filters.iter().any(|filter| filter.matches(443)));
        assert!(filters.iter().any(|filter| filter.matches(8080)));
        assert!(filters.iter().any(|filter| filter.matches(9005)));
        assert!(!filters.iter().any(|filter| filter.matches(8500)));
        assert!(!filters.iter().any(|filter| filter.matches(0)));
        let reversed = filters
            .iter()
            .find(|filter| filter.start > filter.end)
            .expect("reversed range is retained with its original never-match semantics");
        assert!(!reversed.matches(8050));
    }

    #[test]
    fn proxy_port_filters_are_precompiled_and_invalid_config_stays_rejecting() {
        let spec = ServerFilterSpec {
            filter_mode: "include".to_string(),
            include_proxy_parameters: true,
            include_ports: vec!["8000:8100".to_string()],
            ..ServerFilterSpec::default()
        };
        let tags = vec!["inside".to_string(), "outside".to_string()];
        let sources: Vec<OutboundSource> = Vec::new();
        let source_tag_map: HashMap<String, Vec<String>> = HashMap::new();
        let outbounds = vec![
            serde_json::json!({"tag": "inside", "type": "vless", "server_port": 8080}),
            serde_json::json!({"tag": "outside", "type": "vless", "server_port": 9000}),
        ];
        assert_eq!(
            apply_server_filter_spec(&tags, &spec, &sources, &source_tag_map, &outbounds),
            vec!["inside".to_string()]
        );

        let invalid_spec = ServerFilterSpec {
            filter_mode: "include".to_string(),
            include_proxy_parameters: true,
            include_ports: vec!["not-a-port".to_string()],
            ..ServerFilterSpec::default()
        };
        assert!(
            apply_server_filter_spec(
                &tags,
                &invalid_spec,
                &sources,
                &source_tag_map,
                &outbounds
            )
            .is_empty(),
            "a configured but invalid port filter must not become an unconfigured filter"
        );
    }

    #[test]
    fn active_proxy_parameter_filters_use_outbound_metadata() {
        let include_spec = ServerFilterSpec {
            filter_mode: "include".to_string(),
            include_proxy_parameters: true,
            include_protocols: vec!["vless".to_string()],
            ..ServerFilterSpec::default()
        };
        let exclude_spec = ServerFilterSpec {
            filter_mode: "exclude".to_string(),
            exclude_proxy_parameters: true,
            exclude_protocols: vec!["vless".to_string()],
            ..ServerFilterSpec::default()
        };
        let tags = vec!["node-vless".to_string(), "node-vmess".to_string()];
        let sources: Vec<OutboundSource> = Vec::new();
        let source_tag_map: HashMap<String, Vec<String>> = HashMap::new();
        let outbounds = vec![
            serde_json::json!({"tag": "node-vless", "type": "vless", "server_port": 443}),
            serde_json::json!({"tag": "node-vmess", "type": "vmess", "server_port": 443}),
        ];

        assert_eq!(
            apply_server_filter_spec(&tags, &include_spec, &sources, &source_tag_map, &outbounds,),
            vec!["node-vless".to_string()]
        );
        assert_eq!(
            apply_server_filter_spec(&tags, &exclude_spec, &sources, &source_tag_map, &outbounds,),
            vec!["node-vmess".to_string()]
        );
    }
}
