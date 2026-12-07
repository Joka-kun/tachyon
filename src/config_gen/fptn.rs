//! FPTN token normalization, decoding and outbound expansion.

use std::collections::HashSet;

use base64::Engine as _;
use base64::engine::general_purpose::{STANDARD as B64_STD, URL_SAFE_NO_PAD as B64_URL};
use serde_json::{Map, Value, json};

use super::{detect_country_code, parse_proxy_uri};
use crate::store::{ParsedProxyNode, RouterStoreData};

#[inline]
fn starts_with_ascii_case_insensitive(value: &str, prefix: &str) -> bool {
    value
        .get(..prefix.len())
        .is_some_and(|head| head.eq_ignore_ascii_case(prefix))
}

/// Decode all servers from an FPTN token (`fptn:`, `fptn://`, `fptnb:`, `fptnb://`, or raw JSON)
/// into individual `ParsedProxyNode` entries.
pub(crate) fn parse_fptn_token_nodes(uri: &str) -> Vec<ParsedProxyNode> {
    let uri_trimmed = uri.trim();
    let is_fptn = ["fptn:", "fptnb:", "fptn//", "fptnb//"]
        .iter()
        .any(|prefix| starts_with_ascii_case_insensitive(uri_trimmed, prefix));
    if !is_fptn {
        return Vec::new();
    }
    let Some(decoded) = decode_fptn_token_json(uri_trimmed) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    // The decoded JSON owns these host strings for the lifetime of this set.
    let mut seen_hosts: HashSet<(&str, u16)> = HashSet::new();
    for key in [
        "servers",
        "censorship_zone_servers",
        "censored_zone_servers",
    ] {
        let Some(arr) = decoded.get(key).and_then(Value::as_array) else {
            continue;
        };
        for srv in arr {
            let Some(host) = srv
                .get("host")
                .or_else(|| srv.get("ip"))
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
            else {
                continue;
            };
            let port = srv.get("port").and_then(Value::as_u64).unwrap_or(443) as u16;
            if port == 0 {
                continue;
            }
            if !seen_hosts.insert((host, port)) {
                continue;
            }
            let srv_name = srv
                .get("name")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or(host);
            let tag = format!("fptn-{srv_name}");
            let country = detect_country_code(&tag);
            let mut obj = Map::new();
            obj.insert("type".into(), json!("fptn"));
            obj.insert("tag".into(), json!(tag));
            obj.insert("server".into(), json!(host));
            obj.insert("server_port".into(), json!(port));
            if let Some(u) = decoded.get("username").and_then(Value::as_str) {
                obj.insert("username".into(), json!(u));
            }
            if let Some(p) = decoded.get("password").and_then(Value::as_str) {
                obj.insert("password".into(), json!(p));
            }
            if let Some(fp) = srv
                .get("md5_fingerprint")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
            {
                obj.insert("md5_fingerprint".into(), json!(fp));
            }
            out.push(ParsedProxyNode {
                tag,
                protocol: "fptn".to_string(),
                server: host.to_string(),
                server_port: port,
                country,
                raw_uri: uri_trimmed.to_string(),
                outbound_json: Value::Object(obj),
            });
        }
    }
    out
}

fn parse_fptn_prefix(trimmed: &str) -> Option<(bool, &str)> {
    for (prefix, is_brotli) in [
        ("fptnb://", true),
        ("fptnb//", true),
        ("fptnb:", true),
        ("fptn://", false),
        ("fptn//", false),
        ("fptn:", false),
    ] {
        if starts_with_ascii_case_insensitive(trimmed, prefix) {
            let rest = trimmed[prefix.len()..].trim_start_matches('/');
            return Some((is_brotli, rest));
        }
    }
    None
}

fn is_valid_fptn_payload_object(val: &Value) -> bool {
    let Some(obj) = val.as_object() else {
        return false;
    };
    let has_creds = obj
        .get("username")
        .and_then(Value::as_str)
        .is_some_and(|s| !s.trim().is_empty())
        && obj
            .get("password")
            .and_then(Value::as_str)
            .is_some_and(|s| !s.trim().is_empty());
    let has_srv_arr = [
        "servers",
        "censorship_zone_servers",
        "censored_zone_servers",
    ]
    .into_iter()
    .any(|k| obj.get(k).is_some_and(Value::is_array));
    has_creds && (has_srv_arr || count_fptn_token_servers(val) > 0)
}

/// Counts valid servers across all supported FPTN server arrays.
pub fn count_fptn_token_servers(decoded: &Value) -> usize {
    let mut count = 0usize;
    for key in [
        "servers",
        "censorship_zone_servers",
        "censored_zone_servers",
    ] {
        if let Some(arr) = decoded.get(key).and_then(Value::as_array) {
            for item in arr {
                let has_host = item
                    .get("host")
                    .or_else(|| item.get("ip"))
                    .and_then(Value::as_str)
                    .is_some_and(|s| !s.trim().is_empty());
                if item.is_object() && has_host {
                    count += 1;
                }
            }
        }
    }
    count
}

/// Normalizes an FPTN token (`fptn:`, `fptn://`, `fptnb:`, `fptnb://`, multi-line, or raw JSON)
/// into a canonical single-line `fptn:` or `fptnb:` token accepted by `tachyon-core`.
pub fn normalize_fptn_token_input(raw_token: &str) -> Option<String> {
    let trimmed = raw_token.trim();
    if trimmed.is_empty() {
        return None;
    }
    if trimmed.starts_with('{') {
        let val: Value = serde_json::from_str(trimmed).ok()?;
        if !is_valid_fptn_payload_object(&val) {
            return None;
        }
        let compact = serde_json::to_vec(&val).ok()?;
        return Some(format!("fptn:{}", B64_STD.encode(&compact)));
    }
    let (is_brotli, mut body) = parse_fptn_prefix(trimmed)?;
    if let Some((before_hash, _)) = body.split_once('#') {
        body = before_hash;
    }
    let clean: String = body.chars().filter(|c| !c.is_whitespace()).collect();
    if clean.is_empty() {
        return None;
    }
    Some(if is_brotli {
        format!("fptnb:{clean}")
    } else {
        format!("fptn:{clean}")
    })
}

/// Decodes an FPTN access token (`fptn:`, `fptn://`, `fptnb:`, `fptnb://`, raw JSON, or multi-line)
/// into its JSON payload, falling back to `<core_bin> fptn decode` for Brotli `fptnb:` tokens.
pub fn decode_fptn_token_json_with_core_bin(
    raw_token: &str,
    core_bin: Option<&str>,
) -> Option<Value> {
    let trimmed = raw_token.trim();
    if trimmed.is_empty() {
        return None;
    }
    if trimmed.starts_with('{')
        && let Ok(val) = serde_json::from_str::<Value>(trimmed)
        && is_valid_fptn_payload_object(&val)
    {
        return Some(val);
    }

    let (is_brotli, mut body) = parse_fptn_prefix(trimmed).unwrap_or((false, trimmed));
    if let Some((before_hash, _)) = body.split_once('#') {
        body = before_hash;
    }
    let clean: String = body.chars().filter(|c| !c.is_whitespace()).collect();
    if clean.is_empty() {
        return None;
    }

    let mut padded = clean.replace('-', "+").replace('_', "/");
    while !padded.len().is_multiple_of(4) {
        padded.push('=');
    }
    if let Ok(decoded) = B64_STD
        .decode(&padded)
        .or_else(|_| B64_URL.decode(clean.trim_end_matches('=')))
        && let Ok(val) = serde_json::from_slice::<Value>(&decoded)
        && val.is_object()
    {
        return Some(val);
    }

    if is_brotli {
        const MAX_FPTN_DECODED_BYTES: usize = 4 * 1024 * 1024;
        let cli_token = format!("fptnb:{clean}");
        let mut candidates: Vec<String> = Vec::new();
        if let Some(bin) = core_bin.map(str::trim).filter(|s| !s.is_empty()) {
            candidates.push(bin.to_string());
        }
        let platform_core_bin = crate::platform::paths()
            .bin_dir
            .join("tachyon-core")
            .to_string_lossy()
            .replace('\\', "/");
        for fallback in [
            platform_core_bin.as_str(),
            "/usr/bin/tachyon-core",
            "/usr/sbin/tachyon-core",
            "tachyon-core",
        ] {
            if !fallback.is_empty() && !candidates.iter().any(|c| c == fallback) {
                candidates.push(fallback.to_string());
            }
        }
        for bin in candidates {
            if bin.starts_with('/') && !std::path::Path::new(&bin).is_file() {
                continue;
            }
            if let Ok(out) = std::process::Command::new(&bin)
                .args(["fptn", "decode", &cli_token])
                .output()
                && out.status.success()
                && out.stdout.len() <= MAX_FPTN_DECODED_BYTES
                && let Ok(val) = serde_json::from_slice::<Value>(&out.stdout)
                && val.is_object()
            {
                return Some(val);
            }
        }
    }
    None
}

/// Decodes a Base64-encoded `fptn://`, `fptn:`, `fptnb:`, or raw JSON FPTN token into its JSON payload.
pub fn decode_fptn_token_json(raw_token: &str) -> Option<Value> {
    decode_fptn_token_json_with_core_bin(raw_token, None)
}

/// Expands an `fptn://` access token into per-server `tachyon-core` FPTN outbounds,
/// sorting `preferred_server` to the front when specified.
pub fn expand_fptn_token_outbounds(
    base_tag: &str,
    raw_token: &str,
    sni_override: &str,
    bypass_method: &str,
    preferred_server: &str,
) -> Vec<(String, Value)> {
    let Some(decoded) = decode_fptn_token_json(raw_token) else {
        return Vec::new();
    };
    let username = decoded
        .get("username")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let password = decoded
        .get("password")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    if username.is_empty() || password.is_empty() {
        return Vec::new();
    }
    let mut servers: Vec<&Value> = Vec::new();
    for key in [
        "servers",
        "censorship_zone_servers",
        "censored_zone_servers",
    ] {
        if let Some(arr) = decoded.get(key).and_then(Value::as_array) {
            for item in arr {
                if item.is_object() {
                    servers.push(item);
                }
            }
        }
    }
    if servers.is_empty() {
        return Vec::new();
    }
    let preferred = preferred_server.trim();
    if !preferred.is_empty() {
        servers.sort_by_key(|srv| {
            let name = srv.get("name").and_then(Value::as_str).unwrap_or("");
            let host = srv
                .get("host")
                .or_else(|| srv.get("ip"))
                .and_then(Value::as_str)
                .unwrap_or("");
            if name.eq_ignore_ascii_case(preferred) || host.eq_ignore_ascii_case(preferred) {
                0usize
            } else {
                1usize
            }
        });
    }
    let server_count = servers.len();
    let mut out = Vec::new();
    let mut used_tags: HashSet<String> = HashSet::new();
    for (idx, srv) in servers.into_iter().enumerate() {
        let host = srv
            .get("host")
            .or_else(|| srv.get("ip"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim();
        if host.is_empty() {
            continue;
        }
        let port = srv.get("port").and_then(Value::as_u64).unwrap_or(443) as u16;
        let name = srv
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or(host)
            .trim();
        let base_member_tag = if server_count == 1 && idx == 0 {
            base_tag.to_string()
        } else {
            format!("{base_tag}/{name}")
        };
        let mut member_tag = base_member_tag.clone();
        let mut dup_n = 2usize;
        while !used_tags.insert(member_tag.clone()) {
            member_tag = format!("{base_member_tag}-{dup_n}");
            dup_n += 1;
        }
        let mut obj = Map::new();
        obj.insert("type".into(), json!("fptn"));
        obj.insert("tag".into(), json!(member_tag));
        obj.insert("server".into(), json!(host));
        obj.insert("server_port".into(), json!(port));
        obj.insert("username".into(), json!(username));
        obj.insert("password".into(), json!(password));
        if let Some(fp) = srv
            .get("md5_fingerprint")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
        {
            obj.insert("md5_fingerprint".into(), json!(fp));
        }
        if !sni_override.is_empty() {
            obj.insert("sni".into(), json!(sni_override));
        }
        if !bypass_method.is_empty() {
            obj.insert("bypass_method".into(), json!(bypass_method));
        }
        out.push((member_tag, Value::Object(obj)));
    }
    out
}

/// Extracts all IPv4 FPTN server addresses across enabled outbound sources and sections
/// so `net_stack` can exclude them from TProxy self-interception.
pub fn extract_fptn_server_ips(store: &RouterStoreData) -> Vec<String> {
    let mut ips = Vec::new();
    fn push_ip(ips: &mut Vec<String>, candidate: &str) {
        let trimmed = candidate.trim();
        if trimmed.parse::<std::net::Ipv4Addr>().is_ok() && !ips.iter().any(|x| x == trimmed) {
            ips.push(trimmed.to_string());
        }
    }
    fn inspect_token(ips: &mut Vec<String>, tok: &str) {
        if let Some(decoded) = decode_fptn_token_json(tok) {
            for key in [
                "servers",
                "censorship_zone_servers",
                "censored_zone_servers",
            ] {
                if let Some(arr) = decoded.get(key).and_then(Value::as_array) {
                    for srv in arr {
                        if let Some(h) = srv
                            .get("host")
                            .or_else(|| srv.get("ip"))
                            .and_then(Value::as_str)
                        {
                            push_ip(ips, h);
                        }
                    }
                }
            }
        }
    }
    for src in &store.outbound_sources {
        if !src.enabled || src.source_type != "fptn" {
            continue;
        }
        if !src.server.is_empty() {
            push_ip(&mut ips, &src.server);
        }
        if !src.fptn_access_token.is_empty() {
            inspect_token(&mut ips, &src.fptn_access_token);
        }
        for link in &src.proxy_links {
            inspect_token(&mut ips, link);
            if let Some(node) = parse_proxy_uri(link, 0) {
                push_ip(&mut ips, &node.server);
            }
        }
    }
    for sec in &store.sections {
        if !sec.enabled {
            continue;
        }
        if !sec.fptn_access_token.is_empty() {
            inspect_token(&mut ips, &sec.fptn_access_token);
        }
        if !sec.fptn_preferred_server.is_empty() {
            push_ip(&mut ips, &sec.fptn_preferred_server);
        }
    }
    ips
}

#[cfg(test)]
mod tests {
    use base64::Engine as _;
    use base64::engine::general_purpose::STANDARD as B64_STD;
    use serde_json::json;

    use super::{expand_fptn_token_outbounds, parse_fptn_prefix, parse_fptn_token_nodes};

    #[test]
    fn fptn_prefix_detection_is_ascii_case_insensitive() {
        assert_eq!(
            parse_fptn_prefix("FPTNB://YWJj"),
            Some((true, "YWJj"))
        );
        assert_eq!(
            parse_fptn_prefix("FpTn://YWJj"),
            Some((false, "YWJj"))
        );
        assert_eq!(parse_fptn_prefix("not-fptn://YWJj"), None);
    }

    #[test]
    fn fptn_node_parser_deduplicates_borrowed_hosts_by_port() {
        let payload = json!({
            "username": "user",
            "password": "pass",
            "servers": [
                { "name": "first", "host": "198.51.100.10", "port": 443 },
                { "name": "duplicate", "host": "198.51.100.10", "port": 443 },
                { "name": "alternate-port", "host": "198.51.100.10", "port": 8443 }
            ]
        });
        let token = format!(
            "FPTN:{}",
            B64_STD.encode(serde_json::to_vec(&payload).expect("serialize FPTN payload"))
        );

        let nodes = parse_fptn_token_nodes(&token);
        let endpoints: Vec<(&str, u16)> = nodes
            .iter()
            .map(|node| (node.server.as_str(), node.server_port))
            .collect();
        assert_eq!(
            endpoints,
            vec![("198.51.100.10", 443), ("198.51.100.10", 8443)]
        );
    }

    #[test]
    fn preferred_server_match_is_case_insensitive_and_stable() {
        let payload = json!({
            "username": "user",
            "password": "pass",
            "servers": [
                { "name": "DE-1", "host": "198.51.100.10", "port": 443 },
                { "name": "NL-1", "host": "198.51.100.11", "port": 443 },
                { "name": "NL-2", "host": "198.51.100.12", "port": 443 }
            ]
        });
        let token = format!(
            "fptn:{}",
            B64_STD.encode(serde_json::to_vec(&payload).expect("serialize FPTN payload"))
        );

        let expanded = expand_fptn_token_outbounds("fptn", &token, "", "", "nl-2");
        let tags: Vec<&str> = expanded.iter().map(|(tag, _)| tag.as_str()).collect();
        assert_eq!(tags, vec!["fptn/NL-2", "fptn/DE-1", "fptn/NL-1"]);
    }
}
