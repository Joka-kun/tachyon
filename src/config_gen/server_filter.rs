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

fn collapse_ascii_spaces_trim(s: &str) -> String {
    let trimmed = s.trim();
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

    out = collapse_ascii_spaces_trim(&out);
    if removed_bracket {
        for d_tail in [" |", " \u{2022}", " \u{2014}", " \u{2013}", " -"] {
            if out.len() > d_tail.len()
                && let Some(stripped) = out.strip_suffix(d_tail)
            {
                out = stripped.trim().to_string();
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
        out = out[..best_idx].trim().to_string();
    }

    out = collapse_ascii_spaces_trim(&out);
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

pub(super) fn server_tag_matches(tag: &str, filter: &str, known_prefixes: &[String]) -> bool {
    server_filter_name_matches(tag, filter, known_prefixes)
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
