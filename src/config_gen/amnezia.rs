//! Amnezia VPN share-link parsing, normalization and conversion.

use std::collections::HashSet;

use serde_json::{Map, Value, json};

use crate::deflate::{inflate_zlib_bounded, looks_like_zlib_or_qt};
use crate::store::ParsedProxyNode;

fn strip_ini_comment(raw: &str, preserve_semicolons: bool) -> &str {
    let mut in_angle = false;
    let mut prev_space = true;
    let bytes = raw.as_bytes();
    for (i, &b) in bytes.iter().enumerate() {
        if b == b'<' {
            in_angle = true;
        } else if b == b'>' {
            in_angle = false;
        } else if !in_angle
            && (b == b'#' || (!preserve_semicolons && b == b';'))
            && (i == 0 || prev_space)
        {
            return raw[..i].trim_end();
        }
        prev_space = b == b' ' || b == b'\t';
    }
    raw.trim_end()
}

pub(super) fn normalize_awg_tag_chain(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed == "0" {
        return None;
    }
    if trimmed.starts_with('<') {
        return Some(trimmed.to_string());
    }
    let hex = trimmed
        .strip_prefix("0x")
        .or_else(|| trimmed.strip_prefix("0X"))
        .unwrap_or(trimmed);
    if !hex.is_empty() && hex.len().is_multiple_of(2) && hex.chars().all(|c| c.is_ascii_hexdigit())
    {
        return Some(format!("<b 0x{}>", hex.to_ascii_lowercase()));
    }
    Some(trimmed.to_string())
}

pub(super) fn parse_awg_h_value(raw: &str) -> Option<Value> {
    let t = raw.trim();
    if t.is_empty() {
        return None;
    }
    if let Ok(v) = t.parse::<i64>() {
        if (0..=i64::from(u32::MAX)).contains(&v) {
            return Some(json!(v));
        }
        if (i64::from(i32::MIN)..0).contains(&v) {
            let as_u32 = (v as i32) as u32;
            return Some(json!(as_u32));
        }
        return None;
    }
    if let Some((left, right)) = t.split_once('-')
        && !left.trim().is_empty()
        && let (Ok(lo), Ok(hi)) = (left.trim().parse::<i64>(), right.trim().parse::<i64>())
        && lo <= hi
    {
        let map_u32 = |v: i64| -> Option<u32> {
            if (0..=i64::from(u32::MAX)).contains(&v) {
                Some(v as u32)
            } else if (i64::from(i32::MIN)..0).contains(&v) {
                Some((v as i32) as u32)
            } else {
                None
            }
        };
        if let (Some(u_lo), Some(u_hi)) = (map_u32(lo), map_u32(hi))
            && u_lo <= u_hi
        {
            if u_lo == u_hi {
                return Some(json!(u_lo));
            }
            return Some(json!(format!("{u_lo}-{u_hi}")));
        }
    }
    None
}

pub(super) fn is_valid_non_zero_awg_hpk(raw: &str) -> bool {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return false;
    }
    let no_pad = trimmed.trim_end_matches('=');
    if let Ok(decoded) = B64_STD.decode(trimmed).or_else(|_| B64_URL.decode(no_pad)) {
        return decoded.iter().any(|&b| b != 0);
    }
    trimmed.bytes().any(|b| b != b'A' && b != b'=')
}

pub(super) fn normalize_awg_jmin_jmax(jmin: u16, jmax: u16) -> (u16, u16) {
    if jmin > 0 && jmax == 0 {
        (jmin, jmin)
    } else if jmin > jmax {
        (jmax, jmin)
    } else {
        (jmin, jmax)
    }
}

fn parse_awg_bool(raw: &str) -> Option<bool> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "1" | "true" | "yes" | "on" => Some(true),
        "0" | "false" | "no" | "off" => Some(false),
        _ => None,
    }
}

pub(super) fn parse_awg_int_or_range(raw: &str) -> Option<Value> {
    let t = raw.trim();
    if t.is_empty() {
        return None;
    }
    if let Ok(v) = t.parse::<u32>() {
        return Some(json!(v));
    }
    if let Some((left, right)) = t.split_once('-')
        && !left.trim().is_empty()
        && let (Ok(lo), Ok(hi)) = (left.trim().parse::<u32>(), right.trim().parse::<u32>())
        && lo <= hi
    {
        if lo == hi {
            return Some(json!(lo));
        }
        return Some(json!(format!("{lo}-{hi}")));
    }
    None
}

#[derive(Default)]
struct WgPeerDraft {
    pub_key: String,
    psk: String,
    endpoint: String,
    keepalive: Option<Value>,
}

#[derive(Default)]
struct PhobosConfMeta {
    target: Option<String>,
    key: Option<String>,
    masking: Option<String>,
    max_dummy: Option<u64>,
    obfuscate_bytes: Option<u64>,
    media_pt: Option<u64>,
    media_ssrc: Option<String>,
    media_clock: Option<u64>,
    version: Option<u64>,
}

fn is_phobos_loopback_endpoint(ep: &str) -> bool {
    let trimmed = ep.trim();
    if trimmed.is_empty() {
        return true;
    }
    let host = if let Some(rest) = trimmed.strip_prefix('[') {
        rest.split(']').next().unwrap_or("")
    } else if let Some((h, _)) = trimmed.rsplit_once(':') {
        h
    } else {
        trimmed
    };
    let h = host.trim();
    h.eq_ignore_ascii_case("localhost") || h == "127.0.0.1" || h == "::1" || h == "0.0.0.0"
}

fn parse_phobos_opt_u64(val: &str) -> Option<u64> {
    let t = val.trim();
    if t.is_empty() || t.eq_ignore_ascii_case("none") {
        None
    } else {
        t.parse::<u64>().ok()
    }
}

pub(crate) fn parse_amnezia_conf_outbounds_with_prefix(
    base_prefix: &str,
    conf: &str,
) -> Vec<(String, Value)> {
    let mut priv_key = String::new();
    let mut addresses: Vec<String> = Vec::new();
    let mut mtu: u16 = 0;
    let mut iface_keepalive: Option<Value> = None;
    let mut jc: Option<i64> = None;
    let mut jmin: Option<i64> = None;
    let mut jmax: Option<i64> = None;
    let mut s1: Option<i64> = None;
    let mut s2: Option<i64> = None;
    let mut s3: Option<i64> = None;
    let mut s4: Option<i64> = None;
    let mut h1: Option<Value> = None;
    let mut h2: Option<Value> = None;
    let mut h3: Option<Value> = None;
    let mut h4: Option<Value> = None;
    let mut i_params: [Option<String>; 5] = Default::default();
    let mut j_params: [Option<String>; 3] = Default::default();
    let mut itime: Option<u64> = None;
    let mut header_protection_key: Option<String> = None;
    let mut content_padding_addition: Option<String> = None;
    let mut random_trailers: Option<bool> = None;
    let mut disable_cookies: Option<bool> = None;
    let mut rekey_after_time: Option<Value> = None;
    let mut rekey_timeout: Option<Value> = None;
    let mut reject_after_time: Option<Value> = None;
    let mut keepalive_timeout: Option<Value> = None;
    let mut max_handshake_attempts: Option<Value> = None;
    let mut phobos = PhobosConfMeta::default();
    let mut has_instance_or_client = false;
    let mut has_socks5_section = false;
    let mut has_wg_section = false;

    let mut peers: Vec<WgPeerDraft> = Vec::new();
    let mut section = "";

    for raw_line in conf.lines() {
        let trimmed = raw_line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with(';') {
            continue;
        }
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            let sec_name = trimmed[1..trimmed.len() - 1].trim().to_ascii_lowercase();
            section = match sec_name.as_str() {
                "interface" => {
                    has_wg_section = true;
                    "interface"
                }
                "peer" => {
                    has_wg_section = true;
                    peers.push(WgPeerDraft::default());
                    "peer"
                }
                "instance" | "client" => {
                    has_instance_or_client = true;
                    "instance"
                }
                "socks5" => {
                    has_socks5_section = true;
                    "socks5"
                }
                _ => "other",
            };
            continue;
        }
        let Some((k_raw, v_raw)) = trimmed.split_once('=') else {
            continue;
        };
        let key = k_raw.trim().to_ascii_lowercase();
        let preserve_semi = matches!(
            key.as_str(),
            "i1" | "i2" | "i3" | "i4" | "i5" | "j1" | "j2" | "j3"
        );
        let val = strip_ini_comment(v_raw, preserve_semi).trim();
        if val.is_empty() || val.starts_with('
use super::{
    decode_b64_flex, detect_country_code, format_uri_host_only, normalize_singbox_json_outbounds,
    normalize_xray_json_configs, split_host_port, strip_ipv6_brackets, url_decode,
};

pub(super) const AMNEZIA_VPN_MAX_PAYLOAD_BYTES: usize = 65536;
const MAX_AMNEZIA_DEPTH: usize = 4;

/// Compact multiline or whitespace-wrapped `vpn://` share URIs into a single token line
/// while preserving any `#fragment` label.
pub fn compact_vpn_uri(raw: &str) -> String {
    let trimmed = raw.trim();
    if !trimmed.starts_with("vpn://") {
        return trimmed.to_string();
    }
    match trimmed.split_once('#') {
        Some((head, frag)) => {
            let compact_head: String = head.chars().filter(|c| !c.is_whitespace()).collect();
            let clean_frag = frag.trim();
            if clean_frag.is_empty() {
                compact_head
            } else {
                format!("{compact_head}#{clean_frag}")
            }
        }
        None => trimmed.chars().filter(|c| !c.is_whitespace()).collect(),
    }
}

fn sanitize_amnezia_label(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.len() > 200 {
        return String::new();
    }
    trimmed.chars().filter(|&c| !c.is_control()).collect()
}

fn decode_vpn_uri_payload(uri: &str) -> Result<(String, String), &'static str> {
    let compact = compact_vpn_uri(uri);
    let Some(rest) = compact.strip_prefix("vpn://") else {
        return Err("not_vpn_uri");
    };
    let (b64_part, raw_tag) = match rest.split_once('#') {
        Some((b, t)) => (b.trim(), url_decode(t)),
        None => (rest.trim(), String::new()),
    };
    if b64_part.is_empty() {
        return Err("empty_payload");
    }
    if b64_part.len() > 262_144 {
        return Err("payload_too_large");
    }
    let Some(decoded) = decode_b64_flex(b64_part) else {
        return Err("invalid_base64");
    };
    let raw_bytes = if looks_like_zlib_or_qt(&decoded) {
        inflate_zlib_bounded(&decoded, AMNEZIA_VPN_MAX_PAYLOAD_BYTES)
            .ok_or("decompression_failed")?
    } else if (decoded.len() >= 6 && decoded[0] == 0) || decoded.contains(&0) {
        return Err("decompression_failed");
    } else {
        if decoded.len() > AMNEZIA_VPN_MAX_PAYLOAD_BYTES {
            return Err("payload_too_large");
        }
        decoded
    };
    if raw_bytes.len() > AMNEZIA_VPN_MAX_PAYLOAD_BYTES {
        return Err("payload_too_large");
    }
    if raw_bytes.contains(&0) {
        return Err("decompression_failed");
    }
    let text = String::from_utf8(raw_bytes).map_err(|_| "invalid_utf8")?;
    Ok((text, sanitize_amnezia_label(&raw_tag)))
}

fn substitute_amnezia_placeholders(text: &str, remote_host: &str) -> String {
    let host = remote_host.trim();
    if host.is_empty() {
        return text.to_string();
    }
    let clean_host = strip_ipv6_brackets(host);
    let host_for_port = format_uri_host_only(&clean_host);
    let mut out = text.to_string();
    for placeholder in ["$REMOTE_HOST", "$SERVER_IP_ADDRESS"] {
        let with_colon = format!("{placeholder}:");
        if clean_host.contains(':') && out.contains(&with_colon) {
            out = out.replace(&with_colon, &format!("{host_for_port}:"));
        }
        out = out.replace(placeholder, &clean_host);
    }
    out
}

fn replace_placeholders_in_json(val: &mut Value, remote_host: &str) {
    match val {
        Value::String(s) => {
            if s.contains("$REMOTE_HOST") || s.contains("$SERVER_IP_ADDRESS") {
                *s = substitute_amnezia_placeholders(s, remote_host);
            }
        }
        Value::Array(arr) => {
            for item in arr {
                replace_placeholders_in_json(item, remote_host);
            }
        }
        Value::Object(map) => {
            for v in map.values_mut() {
                replace_placeholders_in_json(v, remote_host);
            }
        }
        _ => {}
    }
}

fn lookup_json_scalar_str(maps: &[&Map<String, Value>], keys: &[&str]) -> Option<String> {
    for map in maps {
        for &k in keys {
            if let Some(v) = map.get(k) {
                match v {
                    Value::String(s) => {
                        let t = s.trim();
                        if !t.is_empty() && !t.starts_with('$') {
                            return Some(t.to_string());
                        }
                    }
                    Value::Number(n) => return Some(n.to_string()),
                    Value::Bool(b) => return Some(b.to_string()),
                    _ => {}
                }
            }
        }
    }
    None
}

fn format_amnezia_endpoint(host: &str, port: &str) -> String {
    let h = strip_ipv6_brackets(host.trim());
    let p = port.trim();
    if h.is_empty() {
        return String::new();
    }
    if p.is_empty() {
        return h;
    }
    format!("{}:{p}", format_uri_host_only(&h))
}

fn finalize_amnezia_wg_conf(
    raw_conf: &str,
    meta_maps: &[&Map<String, Value>],
    remote_host: &str,
) -> String {
    let substituted = substitute_amnezia_placeholders(raw_conf, remote_host);
    let mut lines: Vec<String> = substituted
        .lines()
        .map(|l| l.trim_end_matches('\r').to_string())
        .collect();
    let has_interface = lines
        .iter()
        .any(|l| l.trim().eq_ignore_ascii_case("[interface]"));
    if !has_interface {
        return String::new();
    }

    let mut present_keys: HashSet<String> = HashSet::new();
    let mut iface_idx: Option<usize> = None;
    let mut has_peer = false;
    for (idx, line) in lines.iter().enumerate() {
        let t = line.trim();
        if t.eq_ignore_ascii_case("[interface]") && iface_idx.is_none() {
            iface_idx = Some(idx);
        } else if t.eq_ignore_ascii_case("[peer]") {
            has_peer = true;
        } else if !t.is_empty()
            && !t.starts_with('#')
            && !t.starts_with(';')
            && let Some((k, _)) = t.split_once('=')
        {
            present_keys.insert(k.trim().to_ascii_lowercase());
        }
    }

    const AWG_JSON_TO_INI: &[(&[&str], &str)] = &[
        (&["Jc", "jc"], "Jc"),
        (&["Jmin", "jmin"], "Jmin"),
        (&["Jmax", "jmax"], "Jmax"),
        (&["S1", "s1"], "S1"),
        (&["S2", "s2"], "S2"),
        (&["S3", "s3"], "S3"),
        (&["S4", "s4"], "S4"),
        (&["H1", "h1"], "H1"),
        (&["H2", "h2"], "H2"),
        (&["H3", "h3"], "H3"),
        (&["H4", "h4"], "H4"),
        (&["I1", "i1"], "I1"),
        (&["I2", "i2"], "I2"),
        (&["I3", "i3"], "I3"),
        (&["I4", "i4"], "I4"),
        (&["I5", "i5"], "I5"),
        (&["J1", "j1"], "J1"),
        (&["J2", "j2"], "J2"),
        (&["J3", "j3"], "J3"),
        (&["Itime", "itime"], "Itime"),
        (
            &[
                "HeaderProtectionKey",
                "header_protection_key",
                "headerProtectionKey",
            ],
            "HeaderProtectionKey",
        ),
        (
            &["ContentPaddingAddition", "content_padding_addition"],
            "ContentPaddingAddition",
        ),
        (
            &["RandomTrailers", "random_trailers", "randomTrailers"],
            "RandomTrailers",
        ),
        (
            &["DisableCookies", "disable_cookies", "disableCookies"],
            "DisableCookies",
        ),
        (
            &["RekeyAfterTime", "rekey_after_time", "rekeyAfterTime"],
            "RekeyAfterTime",
        ),
        (
            &["RekeyTimeout", "rekey_timeout", "rekeyTimeout"],
            "RekeyTimeout",
        ),
        (
            &["RejectAfterTime", "reject_after_time", "rejectAfterTime"],
            "RejectAfterTime",
        ),
        (
            &["KeepaliveTimeout", "keepalive_timeout", "keepaliveTimeout"],
            "KeepaliveTimeout",
        ),
        (
            &[
                "MaxHandshakeAttempts",
                "max_handshake_attempts",
                "maxHandshakeAttempts",
            ],
            "MaxHandshakeAttempts",
        ),
        (&["mtu", "MTU"], "MTU"),
    ];

    let mut inject_lines = Vec::new();
    for &(json_keys, ini_name) in AWG_JSON_TO_INI {
        let ini_lower = ini_name.to_ascii_lowercase();
        if present_keys.contains(&ini_lower) {
            continue;
        }
        if let Some(val) = lookup_json_scalar_str(meta_maps, json_keys) {
            inject_lines.push(format!("{ini_name} = {val}"));
        }
    }
    if !present_keys.contains("address")
        && let Some(addr) =
            lookup_json_scalar_str(meta_maps, &["client_ip", "address", "local_address"])
    {
        let formatted = if addr.contains('/') {
            addr
        } else if addr.contains(':') {
            format!("{addr}/128")
        } else {
            format!("{addr}/32")
        };
        inject_lines.push(format!("Address = {formatted}"));
    }
    if !inject_lines.is_empty()
        && let Some(iidx) = iface_idx
    {
        let mut insert_at = iidx + 1;
        while insert_at < lines.len() {
            let t = lines[insert_at].trim();
            if t.starts_with('[') && t.ends_with(']') {
                break;
            }
            insert_at += 1;
        }
        for (off, line) in inject_lines.into_iter().enumerate() {
            lines.insert(insert_at + off, line);
        }
    }

    if !has_peer {
        let peer_pub = lookup_json_scalar_str(
            meta_maps,
            &[
                "server_pub_key",
                "peer_public_key",
                "public_key",
                "publicKey",
            ],
        );
        let psk = lookup_json_scalar_str(
            meta_maps,
            &["psk_key", "pre_shared_key", "preshared_key", "presharedKey"],
        );
        let allowed = lookup_json_scalar_str(meta_maps, &["allowed_ips", "allowedIps"])
            .unwrap_or_else(|| "0.0.0.0/0, ::/0".to_string());
        let port = lookup_json_scalar_str(meta_maps, &["port", "server_port"])
            .unwrap_or_else(|| "51820".to_string());
        let host = lookup_json_scalar_str(meta_maps, &["hostName", "host_name", "server", "host"])
            .filter(|h| !h.is_empty())
            .unwrap_or_else(|| remote_host.trim().to_string());
        let endpoint = format_amnezia_endpoint(&host, &port);
        let keepalive = lookup_json_scalar_str(
            meta_maps,
            &["persistent_keepalive", "persistentKeepalive", "keepalive"],
        )
        .unwrap_or_else(|| "25".to_string());
        if let Some(pk) = peer_pub
            && !endpoint.is_empty()
        {
            lines.push(String::new());
            lines.push("[Peer]".to_string());
            lines.push(format!("PublicKey = {pk}"));
            if let Some(psk_val) = psk {
                lines.push(format!("PresharedKey = {psk_val}"));
            }
            lines.push(format!("AllowedIPs = {allowed}"));
            lines.push(format!("Endpoint = {endpoint}"));
            if keepalive != "0" {
                lines.push(format!("PersistentKeepalive = {keepalive}"));
            }
        }
    }

    lines.join("\n")
}

fn synthesize_wg_conf_from_maps(
    meta_maps: &[&Map<String, Value>],
    remote_host: &str,
) -> Option<String> {
    let priv_key =
        lookup_json_scalar_str(meta_maps, &["client_priv_key", "private_key", "privateKey"])?;
    let addr = lookup_json_scalar_str(meta_maps, &["client_ip", "address", "local_address"])
        .unwrap_or_else(|| "10.8.0.2/32".to_string());
    let addr_cidr = if addr.contains('/') {
        addr
    } else if addr.contains(':') {
        format!("{addr}/128")
    } else {
        format!("{addr}/32")
    };
    let mut conf = format!("[Interface]\nPrivateKey = {priv_key}\nAddress = {addr_cidr}\n");
    if let Some(dns1) = lookup_json_scalar_str(meta_maps, &["dns1", "dns"]) {
        conf.push_str(&format!("DNS = {dns1}\n"));
    }
    Some(finalize_amnezia_wg_conf(&conf, meta_maps, remote_host))
}

fn extract_amnezia_shadowsocks_node(
    meta_maps: &[&Map<String, Value>],
    remote_host: &str,
    tag_name: &str,
    raw_uri: &str,
) -> Result<ParsedProxyNode, &'static str> {
    let server = lookup_json_scalar_str(
        meta_maps,
        &["server", "hostName", "host_name", "host", "address"],
    )
    .map(|s| substitute_amnezia_placeholders(&s, remote_host))
    .filter(|s| !s.trim().is_empty())
    .unwrap_or_else(|| strip_ipv6_brackets(remote_host));
    let port_raw = lookup_json_scalar_str(
        meta_maps,
        &["server_port", "port", "remote_port", "local_port"],
    )
    .unwrap_or_default();
    let server_port = port_raw.trim().parse::<u16>().unwrap_or(0);
    let method =
        lookup_json_scalar_str(meta_maps, &["method", "cipher", "encryption"]).unwrap_or_default();
    let password = lookup_json_scalar_str(meta_maps, &["password", "pass"]).unwrap_or_default();
    if server.is_empty() || server_port == 0 || method.is_empty() || password.is_empty() {
        return Err("incomplete_container");
    }
    let clean_server = strip_ipv6_brackets(&server);
    let mut obj = Map::new();
    obj.insert("type".into(), json!("shadowsocks"));
    obj.insert("tag".into(), json!(tag_name));
    obj.insert("server".into(), json!(clean_server));
    obj.insert("server_port".into(), json!(server_port));
    obj.insert("method".into(), json!(method));
    obj.insert("password".into(), json!(password));
    if let Some(plugin) = lookup_json_scalar_str(meta_maps, &["plugin"]) {
        obj.insert("plugin".into(), json!(plugin));
    }
    if let Some(plugin_opts) = lookup_json_scalar_str(meta_maps, &["plugin_opts", "pluginOpts"]) {
        obj.insert("plugin_opts".into(), json!(plugin_opts));
    }
    let country = detect_country_code(tag_name);
    Ok(ParsedProxyNode {
        tag: tag_name.to_string(),
        protocol: "shadowsocks".to_string(),
        server: clean_server,
        server_port,
        country,
        raw_uri: raw_uri.to_string(),
        outbound_json: Value::Object(obj),
    })
}

fn is_amnezia_generic_tag(tag: &str) -> bool {
    let tl = tag.trim().to_ascii_lowercase();
    tl.is_empty()
        || tl == "proxy"
        || tl == "outbound"
        || tl.starts_with("xray-")
        || tl.starts_with("singbox-")
        || tl.starts_with("vless-")
        || tl.starts_with("vmess-")
        || tl.starts_with("trojan-")
}

fn retag_parsed_node(node: &mut ParsedProxyNode, desired_tag: &str) {
    if desired_tag.trim().is_empty() {
        return;
    }
    node.tag = desired_tag.trim().to_string();
    node.country = detect_country_code(&node.tag);
    if let Some(obj) = node.outbound_json.as_object_mut() {
        obj.insert("tag".into(), json!(node.tag));
    }
}

fn extract_amnezia_container_nodes(
    container: &Map<String, Value>,
    outer_host: &str,
    base_tag: &str,
    idx: usize,
    raw_uri: &str,
    depth: usize,
) -> Result<Vec<ParsedProxyNode>, &'static str> {
    if depth >= MAX_AMNEZIA_DEPTH {
        return Err("recursion_limit_exceeded");
    }
    let kind = container
        .get("container")
        .and_then(Value::as_str)
        .map(|s| s.trim().to_ascii_lowercase())
        .unwrap_or_default();
    let local_host =
        lookup_json_scalar_str(&[container], &["hostName", "host_name", "server", "host"])
            .unwrap_or_else(|| outer_host.to_string());

    let sub_obj: Option<&Map<String, Value>> = [
        kind.as_str(),
        "awg",
        "amnezia-awg",
        "amnezia-awg2",
        "wireguard",
        "amnezia-wireguard",
        "xray",
        "amnezia-xray",
        "xray-reality",
        "amnezia-ssxray",
        "ssxray",
        "shadowsocks",
        "amnezia-shadowsocks",
        "ss",
        "amnezia-ss",
    ]
    .into_iter()
    .filter(|k| !k.is_empty())
    .find_map(|k| container.get(k).and_then(Value::as_object));

    let lc_val: Option<Value> = sub_obj
        .and_then(|s| s.get("last_config"))
        .or_else(|| container.get("last_config"))
        .and_then(|v| match v {
            Value::String(s) => {
                let subst = substitute_amnezia_placeholders(s, &local_host);
                let tr = subst.trim();
                if tr.starts_with('{') {
                    serde_json::from_str::<Value>(tr).ok()
                } else {
                    None
                }
            }
            Value::Object(_) => {
                let mut cloned = v.clone();
                replace_placeholders_in_json(&mut cloned, &local_host);
                Some(cloned)
            }
            _ => None,
        });
    let lc_map = lc_val.as_ref().and_then(Value::as_object);

    let is_wg_kind = matches!(
        kind.as_str(),
        "amnezia-awg" | "amnezia-awg2" | "amnezia-wireguard" | "wireguard" | "awg" | "awg2" | "wg"
    ) || (kind.is_empty()
        && (container.contains_key("awg")
            || container.contains_key("amnezia-awg")
            || container.contains_key("wireguard")
            || container.contains_key("amnezia-wireguard")
            || container.contains_key("wg_config")
            || container.contains_key("awg_config")));

    let is_xray_kind = matches!(
        kind.as_str(),
        "amnezia-xray" | "xray" | "xray-reality" | "amnezia-ssxray" | "ssxray"
    ) || (kind.is_empty()
        && (container.contains_key("xray")
            || container.contains_key("amnezia-xray")
            || container.contains_key("xray-reality")
            || container.contains_key("amnezia-ssxray")
            || container.contains_key("ssxray")));

    let is_ss_kind = matches!(
        kind.as_str(),
        "amnezia-shadowsocks" | "shadowsocks" | "amnezia-ss" | "ss"
    ) || (kind.is_empty()
        && (container.contains_key("shadowsocks")
            || container.contains_key("amnezia-shadowsocks")
            || container.contains_key("ss")));

    if is_wg_kind {
        let mut meta_maps: Vec<&Map<String, Value>> = Vec::new();
        if let Some(m) = lc_map {
            meta_maps.push(m);
        }
        if let Some(m) = sub_obj {
            meta_maps.push(m);
        }
        meta_maps.push(container);

        let raw_conf = meta_maps.iter().find_map(|m| {
            ["config", "wg_config", "awg_config", "last_config"]
                .iter()
                .find_map(|k| m.get(*k).and_then(Value::as_str))
                .map(str::trim)
                .filter(|s| !s.is_empty() && !s.starts_with('{'))
        });

        let conf_text = if let Some(raw_str) = raw_conf {
            if raw_str.starts_with("vpn://") {
                return extract_amnezia_vpn_nodes_inner(raw_str, idx, base_tag, depth + 1);
            }
            finalize_amnezia_wg_conf(raw_str, &meta_maps, &local_host)
        } else if let Some(synthesized) = synthesize_wg_conf_from_maps(&meta_maps, &local_host) {
            synthesized
        } else {
            return Err("incomplete_container");
        };

        let peers = parse_amnezia_conf_outbounds_with_prefix(base_tag, &conf_text);
        if peers.is_empty() {
            return Err("incomplete_container");
        }
        return Ok(peers
            .into_iter()
            .map(|(tag, val)| {
                let server = val
                    .get("server")
                    .and_then(Value::as_str)
                    .unwrap_or("127.0.0.1")
                    .to_string();
                let server_port = val
                    .get("server_port")
                    .and_then(Value::as_u64)
                    .unwrap_or(51820) as u16;
                let country = detect_country_code(&tag);
                ParsedProxyNode {
                    tag,
                    protocol: "wireguard".to_string(),
                    server,
                    server_port,
                    country,
                    raw_uri: raw_uri.to_string(),
                    outbound_json: val,
                }
            })
            .collect());
    }

    if is_xray_kind {
        let Some(xc) = lc_val.as_ref().or_else(|| {
            sub_obj
                .and_then(|s| s.get("config"))
                .or_else(|| container.get("config"))
        }) else {
            return Err("incomplete_container");
        };
        let mut xc_owned = xc.clone();
        replace_placeholders_in_json(&mut xc_owned, &local_host);
        let xray_cfg = if xc_owned
            .get("outbounds")
            .and_then(Value::as_array)
            .is_some()
        {
            None
        } else if xc_owned.get("protocol").and_then(Value::as_str).is_some()
            || xc_owned.get("type").and_then(Value::as_str).is_some()
        {
            Some(json!({ "outbounds": [&xc_owned] }))
        } else {
            return Err("incomplete_container");
        };
        let xray_input = xray_cfg.as_ref().unwrap_or(&xc_owned);
        let mut nodes = normalize_xray_json_configs(std::slice::from_ref(xray_input));
        if nodes.is_empty() {
            // Borrow the existing outbound array instead of cloning the full JSON subtree.
            let raw_outbounds = xc_owned
                .get("outbounds")
                .and_then(Value::as_array)
                .map(Vec::as_slice)
                .unwrap_or_else(|| std::slice::from_ref(&xc_owned));
            nodes = normalize_singbox_json_outbounds(raw_outbounds);
        }
        if nodes.is_empty() {
            return Err("incomplete_container");
        }
        let multi = nodes.len() > 1;
        for (nidx, n) in nodes.iter_mut().enumerate() {
            n.raw_uri = raw_uri.to_string();
            if is_amnezia_generic_tag(&n.tag) && !base_tag.trim().is_empty() {
                let desired = if multi {
                    format!("{base_tag} ({})", nidx + 1)
                } else {
                    base_tag.to_string()
                };
                retag_parsed_node(n, &desired);
            }
        }
        return Ok(nodes);
    }

    if is_ss_kind {
        let mut meta_maps: Vec<&Map<String, Value>> = Vec::new();
        if let Some(m) = lc_map {
            meta_maps.push(m);
        }
        if let Some(m) = sub_obj {
            meta_maps.push(m);
        }
        meta_maps.push(container);
        let node = extract_amnezia_shadowsocks_node(&meta_maps, &local_host, base_tag, raw_uri)?;
        return Ok(vec![node]);
    }

    Err("unsupported_container")
}

pub(super) fn extract_amnezia_vpn_nodes_inner(
    raw_input: &str,
    idx: usize,
    default_tag_prefix: &str,
    depth: usize,
) -> Result<Vec<ParsedProxyNode>, &'static str> {
    if depth >= MAX_AMNEZIA_DEPTH {
        return Err("recursion_limit_exceeded");
    }
    let trimmed = raw_input.trim();
    let (payload, frag_tag, orig_uri) = if trimmed.starts_with("vpn://") {
        let compact = compact_vpn_uri(trimmed);
        let (text, frag) = decode_vpn_uri_payload(&compact)?;
        (text, frag, compact)
    } else {
        (trimmed.to_string(), String::new(), trimmed.to_string())
    };

    let ptrim = payload.trim();
    if ptrim.starts_with("vpn://") {
        let inner = extract_amnezia_vpn_nodes_inner(ptrim, idx, default_tag_prefix, depth + 1)?;
        if !frag_tag.is_empty() && inner.len() == 1 {
            let mut single = inner;
            retag_parsed_node(&mut single[0], &frag_tag);
            return Ok(single);
        }
        return Ok(inner);
    }

    if ptrim.starts_with('{') {
        let Ok(root) = serde_json::from_str::<Value>(ptrim) else {
            return Err("invalid_json");
        };
        let Some(root_obj) = root.as_object() else {
            return Err("invalid_json");
        };

        // Named .conf import wrapper: `{ "name": "...", "config": "..." }`
        if let (Some(named), Some(inner_cfg)) = (
            root_obj.get("name").and_then(Value::as_str),
            root_obj.get("config").and_then(Value::as_str),
        ) {
            let clean_name = sanitize_amnezia_label(named);
            let effective_prefix = if !frag_tag.is_empty() {
                frag_tag
            } else if !clean_name.is_empty() {
                clean_name
            } else if !default_tag_prefix.trim().is_empty() {
                default_tag_prefix.trim().to_string()
            } else {
                format!("vpn-{idx}")
            };
            let cfg_trim = inner_cfg.trim();
            if cfg_trim.starts_with("vpn://") {
                return extract_amnezia_vpn_nodes_inner(
                    cfg_trim,
                    idx,
                    &effective_prefix,
                    depth + 1,
                );
            }
            let peers = parse_amnezia_conf_outbounds_with_prefix(&effective_prefix, inner_cfg);
            if peers.is_empty() {
                return Err("incomplete_container");
            }
            return Ok(peers
                .into_iter()
                .map(|(tag, val)| {
                    let server = val
                        .get("server")
                        .and_then(Value::as_str)
                        .unwrap_or("127.0.0.1")
                        .to_string();
                    let server_port = val
                        .get("server_port")
                        .and_then(Value::as_u64)
                        .unwrap_or(51820) as u16;
                    let country = detect_country_code(&tag);
                    ParsedProxyNode {
                        tag,
                        protocol: "wireguard".to_string(),
                        server,
                        server_port,
                        country,
                        raw_uri: orig_uri.clone(),
                        outbound_json: val,
                    }
                })
                .collect());
        }

        if root_obj.contains_key("cloud_api_key") || root_obj.contains_key("api_key") {
            return Err("cloud_api_key");
        }
        if let Some(proto) = root_obj.get("protocol").and_then(Value::as_str)
            && proto.to_ascii_lowercase().contains("cloud")
        {
            return Err("cloud_api_key");
        }

        let outer_host =
            lookup_json_scalar_str(&[root_obj], &["hostName", "host_name", "server", "host"])
                .unwrap_or_default();
        let outer_name = lookup_json_scalar_str(&[root_obj], &["description", "name"])
            .map(|s| sanitize_amnezia_label(&s))
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| sanitize_amnezia_label(&outer_host));

        let base_tag = if !frag_tag.is_empty() {
            frag_tag
        } else if !outer_name.is_empty() {
            outer_name
        } else if !default_tag_prefix.trim().is_empty() {
            default_tag_prefix.trim().to_string()
        } else {
            format!("vpn-{idx}")
        };

        if let Some(containers) = root_obj.get("containers").and_then(Value::as_array) {
            if containers.is_empty() || containers.len() > 32 {
                return Err("incomplete_container");
            }
            let def_kind = root_obj
                .get("defaultContainer")
                .and_then(Value::as_str)
                .map(|s| s.trim().to_ascii_lowercase())
                .unwrap_or_default();
            let mut ordered: Vec<&Map<String, Value>> = Vec::with_capacity(containers.len());
            for c in containers {
                if let Some(m) = c.as_object()
                    && m.get("container")
                        .and_then(Value::as_str)
                        .is_some_and(|k| k.trim().eq_ignore_ascii_case(&def_kind))
                {
                    ordered.push(m);
                }
            }
            for c in containers {
                if let Some(m) = c.as_object()
                    && !m
                        .get("container")
                        .and_then(Value::as_str)
                        .is_some_and(|k| k.trim().eq_ignore_ascii_case(&def_kind))
                {
                    ordered.push(m);
                }
            }

            let mut all_nodes = Vec::new();
            let mut last_err: Option<&'static str> = None;
            for c_map in ordered {
                let c_kind = c_map
                    .get("container")
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .unwrap_or("");
                let c_tag = if containers.len() > 1 && !c_kind.is_empty() {
                    let short = c_kind.strip_prefix("amnezia-").unwrap_or(c_kind);
                    format!("{base_tag} [{short}]")
                } else {
                    base_tag.clone()
                };
                match extract_amnezia_container_nodes(
                    c_map,
                    &outer_host,
                    if all_nodes.is_empty() {
                        &base_tag
                    } else {
                        &c_tag
                    },
                    idx,
                    &orig_uri,
                    depth + 1,
                ) {
                    Ok(nodes) => all_nodes.extend(nodes),
                    Err(e) => {
                        if last_err.is_none() || e == "incomplete_container" {
                            last_err = Some(e);
                        }
                    }
                }
            }
            if !all_nodes.is_empty() {
                return Ok(all_nodes);
            }
            return Err(last_err.unwrap_or("unsupported_container"));
        }

        if root_obj.contains_key("container")
            || root_obj.contains_key("awg")
            || root_obj.contains_key("wireguard")
            || root_obj.contains_key("xray")
            || root_obj.contains_key("shadowsocks")
        {
            return extract_amnezia_container_nodes(
                root_obj,
                &outer_host,
                &base_tag,
                idx,
                &orig_uri,
                depth + 1,
            );
        }

        if root_obj
            .get("outbounds")
            .and_then(Value::as_array)
            .is_some()
        {
            let mut root_val = Value::Object(root_obj.clone());
            replace_placeholders_in_json(&mut root_val, &outer_host);
            let mut nodes = normalize_xray_json_configs(std::slice::from_ref(&root_val));
            if nodes.is_empty()
                && let Some(arr) = root_val.get("outbounds").and_then(Value::as_array)
            {
                nodes = normalize_singbox_json_outbounds(arr);
            }
            if !nodes.is_empty() {
                return Ok(nodes);
            }
        }
        if let Some(raw_wg_str) = root_obj
            .get("config")
            .or_else(|| root_obj.get("wg_config"))
            .or_else(|| root_obj.get("awg_config"))
            .and_then(Value::as_str)
        {
            if raw_wg_str.trim().starts_with("vpn://") {
                return extract_amnezia_vpn_nodes_inner(raw_wg_str, idx, &base_tag, depth + 1);
            }
            let conf = finalize_amnezia_wg_conf(raw_wg_str, &[root_obj], &outer_host);
            let peers = parse_amnezia_conf_outbounds_with_prefix(&base_tag, &conf);
            if !peers.is_empty() {
                return Ok(peers
                    .into_iter()
                    .map(|(tag, val)| {
                        let server = val
                            .get("server")
                            .and_then(Value::as_str)
                            .unwrap_or("127.0.0.1")
                            .to_string();
                        let server_port = val
                            .get("server_port")
                            .and_then(Value::as_u64)
                            .unwrap_or(51820) as u16;
                        let country = detect_country_code(&tag);
                        ParsedProxyNode {
                            tag,
                            protocol: "wireguard".to_string(),
                            server,
                            server_port,
                            country,
                            raw_uri: orig_uri.clone(),
                            outbound_json: val,
                        }
                    })
                    .collect());
            }
        }
        return Err("unsupported_container");
    }

    let tag_prefix = if !frag_tag.is_empty() {
        frag_tag
    } else if !default_tag_prefix.trim().is_empty() {
        default_tag_prefix.trim().to_string()
    } else {
        format!("vpn-{idx}")
    };
    let peers = parse_amnezia_conf_outbounds_with_prefix(&tag_prefix, ptrim);
    if peers.is_empty() {
        return Err("missing_endpoint_or_keys");
    }
    Ok(peers
        .into_iter()
        .map(|(tag, outbound_json)| {
            let server = outbound_json
                .get("server")
                .and_then(Value::as_str)
                .unwrap_or("127.0.0.1")
                .to_string();
            let server_port = outbound_json
                .get("server_port")
                .and_then(Value::as_u64)
                .unwrap_or(51820) as u16;
            let country = detect_country_code(&tag);
            ParsedProxyNode {
                tag,
                protocol: "wireguard".to_string(),
                server,
                server_port,
                country,
                raw_uri: orig_uri.clone(),
                outbound_json,
            }
        })
        .collect())
}

/// Diagnose an Amnezia `vpn://` share link without throwing or mutating state,
/// distinguishing compression, encoding, cloud-API, unsupported container, and
/// incomplete configuration errors.
pub fn diagnose_amnezia_vpn_uri(uri: &str) -> Result<(), &'static str> {
    if !uri.trim().starts_with("vpn://") {
        return Err("not_vpn_uri");
    }
    extract_amnezia_vpn_nodes_inner(uri, 0, "", 0).map(|_| ())
}
) {
            continue;
        }
        if matches!(section, "instance" | "socks5" | "")
            && key == "mode"
            && val.eq_ignore_ascii_case("socks5")
        {
            return Vec::new();
        }
        match section {
            "instance" => match key.as_str() {
                "target" => {
                    if !val.eq_ignore_ascii_case("none") {
                        phobos.target = Some(val.to_string());
                    }
                }
                "key" | "obfuscator_key" => {
                    if !val.eq_ignore_ascii_case("none") {
                        phobos.key = Some(val.to_string());
                    }
                }
                "masking" | "obfuscator_masking" => {
                    phobos.masking = Some(val.to_ascii_lowercase());
                }
                "max-dummy" | "max_dummy" | "obfuscator_max_dummy" => {
                    phobos.max_dummy = parse_phobos_opt_u64(val);
                }
                "obfuscate-bytes" | "obfuscate_bytes" | "obfuscator_bytes" => {
                    phobos.obfuscate_bytes = parse_phobos_opt_u64(val);
                }
                "media-pt" | "media_pt" | "obfuscator_media_pt" => {
                    phobos.media_pt = parse_phobos_opt_u64(val);
                }
                "media-ssrc" | "media_ssrc" | "obfuscator_media_ssrc" => {
                    if !val.eq_ignore_ascii_case("none") {
                        phobos.media_ssrc = Some(val.to_string());
                    }
                }
                "media-clock" | "media_clock" | "obfuscator_media_clock" => {
                    phobos.media_clock = parse_phobos_opt_u64(val);
                }
                "version" => {
                    phobos.version = parse_phobos_opt_u64(val);
                }
                _ => {}
            },
            "socks5" | "other" => {}
            "peer" => {
                if val.eq_ignore_ascii_case("none")
                    && matches!(
                        key.as_str(),
                        "presharedkey"
                            | "preshared_key"
                            | "pre_shared_key"
                            | "psk"
                            | "persistentkeepalive"
                            | "persistent_keepalive"
                            | "persistent_keepalive_interval"
                            | "endpoint"
                    )
                {
                    continue;
                }
                if let Some(peer) = peers.last_mut() {
                    match key.as_str() {
                        "publickey" | "public_key" | "peer_public_key" => {
                            peer.pub_key = val.to_string();
                        }
                        "presharedkey" | "preshared_key" | "pre_shared_key" | "psk" => {
                            peer.psk = val.to_string();
                        }
                        "endpoint" => {
                            peer.endpoint = val.to_string();
                        }
                        "persistentkeepalive"
                        | "persistent_keepalive"
                        | "persistent_keepalive_interval" => {
                            peer.keepalive =
                                parse_awg_int_or_range(val).filter(|v| v.as_u64() != Some(0));
                        }
                        _ => {}
                    }
                }
            }
            _ => {
                if val.eq_ignore_ascii_case("none")
                    && matches!(
                        key.as_str(),
                        "mtu"
                            | "dns"
                            | "presharedkey"
                            | "preshared_key"
                            | "pre_shared_key"
                            | "psk"
                            | "persistentkeepalive"
                            | "persistent_keepalive"
                            | "persistent_keepalive_interval"
                            | "reserved"
                            | "listenport"
                            | "listen_port"
                            | "table"
                            | "address"
                    )
                {
                    continue;
                }
                match key.as_str() {
                    "privatekey" | "private_key" | "client_priv_key" => {
                        priv_key = val.to_string();
                    }
                    "publickey" | "public_key" | "peer_public_key" => {
                        if peers.is_empty() {
                            peers.push(WgPeerDraft::default());
                        }
                        if let Some(p) = peers.last_mut()
                            && p.pub_key.is_empty()
                        {
                            p.pub_key = val.to_string();
                        }
                    }
                    "presharedkey" | "preshared_key" | "pre_shared_key" | "psk" => {
                        if peers.is_empty() {
                            peers.push(WgPeerDraft::default());
                        }
                        if let Some(p) = peers.last_mut()
                            && p.psk.is_empty()
                        {
                            p.psk = val.to_string();
                        }
                    }
                    "endpoint" => {
                        if peers.is_empty() {
                            peers.push(WgPeerDraft::default());
                        }
                        if let Some(p) = peers.last_mut()
                            && p.endpoint.is_empty()
                        {
                            p.endpoint = val.to_string();
                        }
                    }
                    "persistentkeepalive"
                    | "persistent_keepalive"
                    | "persistent_keepalive_interval" => {
                        iface_keepalive =
                            parse_awg_int_or_range(val).filter(|v| v.as_u64() != Some(0));
                    }
                    "address" | "local_address" | "ip" | "client_ip" => {
                        for part in val.split(',') {
                            let p = part.trim();
                            if !p.is_empty() && !addresses.iter().any(|existing| existing == p) {
                                addresses.push(p.to_string());
                            }
                        }
                    }
                    "mtu" => mtu = val.parse().unwrap_or(0),
                    "jc" => jc = val.parse().ok(),
                    "jmin" => jmin = val.parse().ok(),
                    "jmax" => jmax = val.parse().ok(),
                    "s1" => s1 = val.parse().ok(),
                    "s2" => s2 = val.parse().ok(),
                    "s3" => s3 = val.parse().ok(),
                    "s4" => s4 = val.parse().ok(),
                    "h1" => h1 = parse_awg_h_value(val),
                    "h2" => h2 = parse_awg_h_value(val),
                    "h3" => h3 = parse_awg_h_value(val),
                    "h4" => h4 = parse_awg_h_value(val),
                    "i1" => i_params[0] = Some(val.to_string()),
                    "i2" => i_params[1] = Some(val.to_string()),
                    "i3" => i_params[2] = Some(val.to_string()),
                    "i4" => i_params[3] = Some(val.to_string()),
                    "i5" => i_params[4] = Some(val.to_string()),
                    "j1" => j_params[0] = Some(val.to_string()),
                    "j2" => j_params[1] = Some(val.to_string()),
                    "j3" => j_params[2] = Some(val.to_string()),
                    "itime" => itime = val.parse().ok(),
                    "contentpaddingaddition" | "content_padding_addition" => {
                        content_padding_addition = Some(val.to_string());
                    }
                    "randomtrailers" | "random_trailers" => {
                        random_trailers = parse_awg_bool(val);
                    }
                    "disablecookies" | "disable_cookies" => {
                        disable_cookies = parse_awg_bool(val);
                    }
                    "rekeyaftertime" | "rekey_after_time" => {
                        rekey_after_time = parse_awg_int_or_range(val);
                    }
                    "rekeytimeout" | "rekey_timeout" => {
                        rekey_timeout = parse_awg_int_or_range(val);
                    }
                    "rejectaftertime" | "reject_after_time" => {
                        reject_after_time = parse_awg_int_or_range(val);
                    }
                    "keepalivetimeout" | "keepalive_timeout" => {
                        keepalive_timeout = parse_awg_int_or_range(val);
                    }
                    "maxhandshakeattempts" | "max_handshake_attempts" => {
                        max_handshake_attempts = parse_awg_int_or_range(val);
                    }
                    "headerprotectionkey" | "header_protection_key" => {
                        if decode_b64_flex(val).is_some_and(|b| b.len() == 32) {
                            header_protection_key = Some(val.to_string());
                        } else {
                            return Vec::new();
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    if (has_socks5_section && !has_wg_section) || priv_key.is_empty() {
        return Vec::new();
    }
    if addresses.is_empty() {
        addresses.push("10.8.0.2/32".to_string());
    }
    if header_protection_key.is_some() {
        for slot in [&mut s1, &mut s2, &mut s3, &mut s4] {
            if slot.is_none_or(|v| v < 12) {
                *slot = Some(20);
            }
        }
    }

    let mut obf_map = Map::new();
    if has_instance_or_client {
        if let Some(ref k) = phobos.key {
            obf_map.insert("key".into(), json!(k));
        }
        if let Some(ref m) = phobos.masking {
            obf_map.insert("masking".into(), json!(m));
        }
        if let Some(v) = phobos.max_dummy {
            obf_map.insert("max_dummy".into(), json!(v));
        }
        if let Some(v) = phobos.obfuscate_bytes {
            obf_map.insert("obfuscate_bytes".into(), json!(v));
        }
        if let Some(v) = phobos.media_pt {
            obf_map.insert("media_pt".into(), json!(v));
        }
        if let Some(ref v) = phobos.media_ssrc {
            obf_map.insert("media_ssrc".into(), json!(v));
        }
        if let Some(v) = phobos.media_clock {
            obf_map.insert("media_clock".into(), json!(v));
        }
        if let Some(v) = phobos.version {
            obf_map.insert("version".into(), json!(v));
        }
    }

    let valid_peers: Vec<(String, String, u16, String, Option<Value>)> = peers
        .into_iter()
        .filter_map(|p| {
            let eff_endpoint = if (p.endpoint.is_empty()
                || is_phobos_loopback_endpoint(&p.endpoint))
                && phobos.target.is_some()
            {
                phobos.target.as_deref().unwrap_or("")
            } else {
                p.endpoint.as_str()
            };
            if p.pub_key.is_empty() || eff_endpoint.is_empty() {
                return None;
            }
            let (host, port) = split_host_port(eff_endpoint, 51820)?;
            let ka = p.keepalive.or_else(|| iface_keepalive.clone());
            Some((host, p.pub_key, port, p.psk, ka))
        })
        .collect();
    if valid_peers.is_empty() {
        return Vec::new();
    }

    let has_awg = jc.is_some_and(|v| v > 0)
        || jmin.is_some_and(|v| v > 0)
        || jmax.is_some_and(|v| v > 0)
        || s1.is_some_and(|v| v > 0)
        || s2.is_some_and(|v| v > 0)
        || s3.is_some_and(|v| v > 0)
        || s4.is_some_and(|v| v > 0)
        || h1.is_some()
        || h2.is_some()
        || h3.is_some()
        || h4.is_some()
        || i_params.iter().any(Option::is_some)
        || j_params.iter().any(Option::is_some)
        || itime.is_some_and(|v| v > 0)
        || header_protection_key.is_some()
        || content_padding_addition.is_some()
        || random_trailers.is_some()
        || disable_cookies.is_some()
        || rekey_after_time.is_some()
        || rekey_timeout.is_some()
        || reject_after_time.is_some()
        || keepalive_timeout.is_some()
        || max_handshake_attempts.is_some();

    let multi_peer = valid_peers.len() > 1;
    let mut out = Vec::with_capacity(valid_peers.len());
    for (pidx, (host, pub_key, port, psk, keepalive)) in valid_peers.into_iter().enumerate() {
        let tag = if multi_peer {
            format!("{base_prefix} ({})", pidx + 1)
        } else {
            base_prefix.to_string()
        };
        let mut obj = Map::new();
        obj.insert("type".into(), json!("wireguard"));
        obj.insert("tag".into(), json!(tag));
        obj.insert("server".into(), json!(host));
        obj.insert("server_port".into(), json!(port));
        obj.insert("private_key".into(), json!(priv_key));
        obj.insert("peer_public_key".into(), json!(pub_key));
        obj.insert("local_address".into(), json!(addresses));
        if !psk.is_empty() {
            obj.insert("pre_shared_key".into(), json!(psk));
        }
        if mtu > 0 {
            obj.insert("mtu".into(), json!(mtu));
        }
        if let Some(ka) = keepalive {
            obj.insert("persistent_keepalive_interval".into(), ka);
        }
        if has_awg {
            if let Some(v) = jc {
                obj.insert("jc".into(), json!(v));
            }
            if let Some(v) = jmin {
                obj.insert("jmin".into(), json!(v));
            }
            if let Some(v) = jmax {
                obj.insert("jmax".into(), json!(v));
            }
            if let Some(v) = s1 {
                obj.insert("s1".into(), json!(v));
            }
            if let Some(v) = s2 {
                obj.insert("s2".into(), json!(v));
            }
            if let Some(v) = s3
                && v > 0
            {
                obj.insert("s3".into(), json!(v));
            }
            if let Some(v) = s4
                && v > 0
            {
                obj.insert("s4".into(), json!(v));
            }
            if let Some(ref v) = h1 {
                obj.insert("h1".into(), v.clone());
            }
            if let Some(ref v) = h2 {
                obj.insert("h2".into(), v.clone());
            }
            if let Some(ref v) = h3 {
                obj.insert("h3".into(), v.clone());
            }
            if let Some(ref v) = h4 {
                obj.insert("h4".into(), v.clone());
            }
            for (name, val_opt) in [
                ("i1", &i_params[0]),
                ("i2", &i_params[1]),
                ("i3", &i_params[2]),
                ("i4", &i_params[3]),
                ("i5", &i_params[4]),
                ("j1", &j_params[0]),
                ("j2", &j_params[1]),
                ("j3", &j_params[2]),
            ] {
                if let Some(val) = val_opt
                    && let Some(norm) = normalize_awg_tag_chain(val)
                {
                    obj.insert(name.into(), json!(norm));
                }
            }
            if let Some(it) = itime
                && it > 0
            {
                obj.insert("itime".into(), json!(it));
            }
            if let Some(ref hpk) = header_protection_key {
                obj.insert("header_protection_key".into(), json!(hpk));
            }
            if let Some(ref cpa) = content_padding_addition {
                obj.insert("content_padding_addition".into(), json!(cpa));
            }
            if let Some(rt) = random_trailers {
                obj.insert("random_trailers".into(), json!(rt));
            }
            if let Some(dc) = disable_cookies {
                obj.insert("disable_cookies".into(), json!(dc));
            }
            if let Some(ref rat) = rekey_after_time {
                obj.insert("rekey_after_time".into(), rat.clone());
            }
            if let Some(ref rkt) = rekey_timeout {
                obj.insert("rekey_timeout".into(), rkt.clone());
            }
            if let Some(ref rjt) = reject_after_time {
                obj.insert("reject_after_time".into(), rjt.clone());
            }
            if let Some(ref kat) = keepalive_timeout {
                obj.insert("keepalive_timeout".into(), kat.clone());
            }
            if let Some(ref mha) = max_handshake_attempts {
                obj.insert("max_handshake_attempts".into(), mha.clone());
            }
        }
        if !obf_map.is_empty() {
            obj.insert("obfuscator".into(), Value::Object(obf_map.clone()));
        }
        out.push((tag, Value::Object(obj)));
    }
    out
}

pub(super) fn parse_amnezia_conf_outbounds(src_id: &str, idx: usize, conf: &str) -> Vec<(String, Value)> {
    let base_tag = if idx == 0 {
        format!("awgconf-{src_id}")
    } else {
        format!("awgconf-{src_id}-{idx}")
    };
    parse_amnezia_conf_outbounds_with_prefix(&base_tag, conf)
}

use super::{
    decode_b64_flex, detect_country_code, format_uri_host_only, normalize_singbox_json_outbounds,
    normalize_xray_json_configs, split_host_port, strip_ipv6_brackets, url_decode,
};

pub(super) const AMNEZIA_VPN_MAX_PAYLOAD_BYTES: usize = 65536;
const MAX_AMNEZIA_DEPTH: usize = 4;

/// Compact multiline or whitespace-wrapped `vpn://` share URIs into a single token line
/// while preserving any `#fragment` label.
pub fn compact_vpn_uri(raw: &str) -> String {
    let trimmed = raw.trim();
    if !trimmed.starts_with("vpn://") {
        return trimmed.to_string();
    }
    match trimmed.split_once('#') {
        Some((head, frag)) => {
            let compact_head: String = head.chars().filter(|c| !c.is_whitespace()).collect();
            let clean_frag = frag.trim();
            if clean_frag.is_empty() {
                compact_head
            } else {
                format!("{compact_head}#{clean_frag}")
            }
        }
        None => trimmed.chars().filter(|c| !c.is_whitespace()).collect(),
    }
}

fn sanitize_amnezia_label(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.len() > 200 {
        return String::new();
    }
    trimmed.chars().filter(|&c| !c.is_control()).collect()
}

fn decode_vpn_uri_payload(uri: &str) -> Result<(String, String), &'static str> {
    let compact = compact_vpn_uri(uri);
    let Some(rest) = compact.strip_prefix("vpn://") else {
        return Err("not_vpn_uri");
    };
    let (b64_part, raw_tag) = match rest.split_once('#') {
        Some((b, t)) => (b.trim(), url_decode(t)),
        None => (rest.trim(), String::new()),
    };
    if b64_part.is_empty() {
        return Err("empty_payload");
    }
    if b64_part.len() > 262_144 {
        return Err("payload_too_large");
    }
    let Some(decoded) = decode_b64_flex(b64_part) else {
        return Err("invalid_base64");
    };
    let raw_bytes = if looks_like_zlib_or_qt(&decoded) {
        inflate_zlib_bounded(&decoded, AMNEZIA_VPN_MAX_PAYLOAD_BYTES)
            .ok_or("decompression_failed")?
    } else if (decoded.len() >= 6 && decoded[0] == 0) || decoded.contains(&0) {
        return Err("decompression_failed");
    } else {
        if decoded.len() > AMNEZIA_VPN_MAX_PAYLOAD_BYTES {
            return Err("payload_too_large");
        }
        decoded
    };
    if raw_bytes.len() > AMNEZIA_VPN_MAX_PAYLOAD_BYTES {
        return Err("payload_too_large");
    }
    if raw_bytes.contains(&0) {
        return Err("decompression_failed");
    }
    let text = String::from_utf8(raw_bytes).map_err(|_| "invalid_utf8")?;
    Ok((text, sanitize_amnezia_label(&raw_tag)))
}

fn substitute_amnezia_placeholders(text: &str, remote_host: &str) -> String {
    let host = remote_host.trim();
    if host.is_empty() {
        return text.to_string();
    }
    let clean_host = strip_ipv6_brackets(host);
    let host_for_port = format_uri_host_only(&clean_host);
    let mut out = text.to_string();
    for placeholder in ["$REMOTE_HOST", "$SERVER_IP_ADDRESS"] {
        let with_colon = format!("{placeholder}:");
        if clean_host.contains(':') && out.contains(&with_colon) {
            out = out.replace(&with_colon, &format!("{host_for_port}:"));
        }
        out = out.replace(placeholder, &clean_host);
    }
    out
}

fn replace_placeholders_in_json(val: &mut Value, remote_host: &str) {
    match val {
        Value::String(s) => {
            if s.contains("$REMOTE_HOST") || s.contains("$SERVER_IP_ADDRESS") {
                *s = substitute_amnezia_placeholders(s, remote_host);
            }
        }
        Value::Array(arr) => {
            for item in arr {
                replace_placeholders_in_json(item, remote_host);
            }
        }
        Value::Object(map) => {
            for v in map.values_mut() {
                replace_placeholders_in_json(v, remote_host);
            }
        }
        _ => {}
    }
}

fn lookup_json_scalar_str(maps: &[&Map<String, Value>], keys: &[&str]) -> Option<String> {
    for map in maps {
        for &k in keys {
            if let Some(v) = map.get(k) {
                match v {
                    Value::String(s) => {
                        let t = s.trim();
                        if !t.is_empty() && !t.starts_with('$') {
                            return Some(t.to_string());
                        }
                    }
                    Value::Number(n) => return Some(n.to_string()),
                    Value::Bool(b) => return Some(b.to_string()),
                    _ => {}
                }
            }
        }
    }
    None
}

fn format_amnezia_endpoint(host: &str, port: &str) -> String {
    let h = strip_ipv6_brackets(host.trim());
    let p = port.trim();
    if h.is_empty() {
        return String::new();
    }
    if p.is_empty() {
        return h;
    }
    format!("{}:{p}", format_uri_host_only(&h))
}

fn finalize_amnezia_wg_conf(
    raw_conf: &str,
    meta_maps: &[&Map<String, Value>],
    remote_host: &str,
) -> String {
    let substituted = substitute_amnezia_placeholders(raw_conf, remote_host);
    let mut lines: Vec<String> = substituted
        .lines()
        .map(|l| l.trim_end_matches('\r').to_string())
        .collect();
    let has_interface = lines
        .iter()
        .any(|l| l.trim().eq_ignore_ascii_case("[interface]"));
    if !has_interface {
        return String::new();
    }

    let mut present_keys: HashSet<String> = HashSet::new();
    let mut iface_idx: Option<usize> = None;
    let mut has_peer = false;
    for (idx, line) in lines.iter().enumerate() {
        let t = line.trim();
        if t.eq_ignore_ascii_case("[interface]") && iface_idx.is_none() {
            iface_idx = Some(idx);
        } else if t.eq_ignore_ascii_case("[peer]") {
            has_peer = true;
        } else if !t.is_empty()
            && !t.starts_with('#')
            && !t.starts_with(';')
            && let Some((k, _)) = t.split_once('=')
        {
            present_keys.insert(k.trim().to_ascii_lowercase());
        }
    }

    const AWG_JSON_TO_INI: &[(&[&str], &str)] = &[
        (&["Jc", "jc"], "Jc"),
        (&["Jmin", "jmin"], "Jmin"),
        (&["Jmax", "jmax"], "Jmax"),
        (&["S1", "s1"], "S1"),
        (&["S2", "s2"], "S2"),
        (&["S3", "s3"], "S3"),
        (&["S4", "s4"], "S4"),
        (&["H1", "h1"], "H1"),
        (&["H2", "h2"], "H2"),
        (&["H3", "h3"], "H3"),
        (&["H4", "h4"], "H4"),
        (&["I1", "i1"], "I1"),
        (&["I2", "i2"], "I2"),
        (&["I3", "i3"], "I3"),
        (&["I4", "i4"], "I4"),
        (&["I5", "i5"], "I5"),
        (&["J1", "j1"], "J1"),
        (&["J2", "j2"], "J2"),
        (&["J3", "j3"], "J3"),
        (&["Itime", "itime"], "Itime"),
        (
            &[
                "HeaderProtectionKey",
                "header_protection_key",
                "headerProtectionKey",
            ],
            "HeaderProtectionKey",
        ),
        (
            &["ContentPaddingAddition", "content_padding_addition"],
            "ContentPaddingAddition",
        ),
        (
            &["RandomTrailers", "random_trailers", "randomTrailers"],
            "RandomTrailers",
        ),
        (
            &["DisableCookies", "disable_cookies", "disableCookies"],
            "DisableCookies",
        ),
        (
            &["RekeyAfterTime", "rekey_after_time", "rekeyAfterTime"],
            "RekeyAfterTime",
        ),
        (
            &["RekeyTimeout", "rekey_timeout", "rekeyTimeout"],
            "RekeyTimeout",
        ),
        (
            &["RejectAfterTime", "reject_after_time", "rejectAfterTime"],
            "RejectAfterTime",
        ),
        (
            &["KeepaliveTimeout", "keepalive_timeout", "keepaliveTimeout"],
            "KeepaliveTimeout",
        ),
        (
            &[
                "MaxHandshakeAttempts",
                "max_handshake_attempts",
                "maxHandshakeAttempts",
            ],
            "MaxHandshakeAttempts",
        ),
        (&["mtu", "MTU"], "MTU"),
    ];

    let mut inject_lines = Vec::new();
    for &(json_keys, ini_name) in AWG_JSON_TO_INI {
        let ini_lower = ini_name.to_ascii_lowercase();
        if present_keys.contains(&ini_lower) {
            continue;
        }
        if let Some(val) = lookup_json_scalar_str(meta_maps, json_keys) {
            inject_lines.push(format!("{ini_name} = {val}"));
        }
    }
    if !present_keys.contains("address")
        && let Some(addr) =
            lookup_json_scalar_str(meta_maps, &["client_ip", "address", "local_address"])
    {
        let formatted = if addr.contains('/') {
            addr
        } else if addr.contains(':') {
            format!("{addr}/128")
        } else {
            format!("{addr}/32")
        };
        inject_lines.push(format!("Address = {formatted}"));
    }
    if !inject_lines.is_empty()
        && let Some(iidx) = iface_idx
    {
        let mut insert_at = iidx + 1;
        while insert_at < lines.len() {
            let t = lines[insert_at].trim();
            if t.starts_with('[') && t.ends_with(']') {
                break;
            }
            insert_at += 1;
        }
        for (off, line) in inject_lines.into_iter().enumerate() {
            lines.insert(insert_at + off, line);
        }
    }

    if !has_peer {
        let peer_pub = lookup_json_scalar_str(
            meta_maps,
            &[
                "server_pub_key",
                "peer_public_key",
                "public_key",
                "publicKey",
            ],
        );
        let psk = lookup_json_scalar_str(
            meta_maps,
            &["psk_key", "pre_shared_key", "preshared_key", "presharedKey"],
        );
        let allowed = lookup_json_scalar_str(meta_maps, &["allowed_ips", "allowedIps"])
            .unwrap_or_else(|| "0.0.0.0/0, ::/0".to_string());
        let port = lookup_json_scalar_str(meta_maps, &["port", "server_port"])
            .unwrap_or_else(|| "51820".to_string());
        let host = lookup_json_scalar_str(meta_maps, &["hostName", "host_name", "server", "host"])
            .filter(|h| !h.is_empty())
            .unwrap_or_else(|| remote_host.trim().to_string());
        let endpoint = format_amnezia_endpoint(&host, &port);
        let keepalive = lookup_json_scalar_str(
            meta_maps,
            &["persistent_keepalive", "persistentKeepalive", "keepalive"],
        )
        .unwrap_or_else(|| "25".to_string());
        if let Some(pk) = peer_pub
            && !endpoint.is_empty()
        {
            lines.push(String::new());
            lines.push("[Peer]".to_string());
            lines.push(format!("PublicKey = {pk}"));
            if let Some(psk_val) = psk {
                lines.push(format!("PresharedKey = {psk_val}"));
            }
            lines.push(format!("AllowedIPs = {allowed}"));
            lines.push(format!("Endpoint = {endpoint}"));
            if keepalive != "0" {
                lines.push(format!("PersistentKeepalive = {keepalive}"));
            }
        }
    }

    lines.join("\n")
}

fn synthesize_wg_conf_from_maps(
    meta_maps: &[&Map<String, Value>],
    remote_host: &str,
) -> Option<String> {
    let priv_key =
        lookup_json_scalar_str(meta_maps, &["client_priv_key", "private_key", "privateKey"])?;
    let addr = lookup_json_scalar_str(meta_maps, &["client_ip", "address", "local_address"])
        .unwrap_or_else(|| "10.8.0.2/32".to_string());
    let addr_cidr = if addr.contains('/') {
        addr
    } else if addr.contains(':') {
        format!("{addr}/128")
    } else {
        format!("{addr}/32")
    };
    let mut conf = format!("[Interface]\nPrivateKey = {priv_key}\nAddress = {addr_cidr}\n");
    if let Some(dns1) = lookup_json_scalar_str(meta_maps, &["dns1", "dns"]) {
        conf.push_str(&format!("DNS = {dns1}\n"));
    }
    Some(finalize_amnezia_wg_conf(&conf, meta_maps, remote_host))
}

fn extract_amnezia_shadowsocks_node(
    meta_maps: &[&Map<String, Value>],
    remote_host: &str,
    tag_name: &str,
    raw_uri: &str,
) -> Result<ParsedProxyNode, &'static str> {
    let server = lookup_json_scalar_str(
        meta_maps,
        &["server", "hostName", "host_name", "host", "address"],
    )
    .map(|s| substitute_amnezia_placeholders(&s, remote_host))
    .filter(|s| !s.trim().is_empty())
    .unwrap_or_else(|| strip_ipv6_brackets(remote_host));
    let port_raw = lookup_json_scalar_str(
        meta_maps,
        &["server_port", "port", "remote_port", "local_port"],
    )
    .unwrap_or_default();
    let server_port = port_raw.trim().parse::<u16>().unwrap_or(0);
    let method =
        lookup_json_scalar_str(meta_maps, &["method", "cipher", "encryption"]).unwrap_or_default();
    let password = lookup_json_scalar_str(meta_maps, &["password", "pass"]).unwrap_or_default();
    if server.is_empty() || server_port == 0 || method.is_empty() || password.is_empty() {
        return Err("incomplete_container");
    }
    let clean_server = strip_ipv6_brackets(&server);
    let mut obj = Map::new();
    obj.insert("type".into(), json!("shadowsocks"));
    obj.insert("tag".into(), json!(tag_name));
    obj.insert("server".into(), json!(clean_server));
    obj.insert("server_port".into(), json!(server_port));
    obj.insert("method".into(), json!(method));
    obj.insert("password".into(), json!(password));
    if let Some(plugin) = lookup_json_scalar_str(meta_maps, &["plugin"]) {
        obj.insert("plugin".into(), json!(plugin));
    }
    if let Some(plugin_opts) = lookup_json_scalar_str(meta_maps, &["plugin_opts", "pluginOpts"]) {
        obj.insert("plugin_opts".into(), json!(plugin_opts));
    }
    let country = detect_country_code(tag_name);
    Ok(ParsedProxyNode {
        tag: tag_name.to_string(),
        protocol: "shadowsocks".to_string(),
        server: clean_server,
        server_port,
        country,
        raw_uri: raw_uri.to_string(),
        outbound_json: Value::Object(obj),
    })
}

fn is_amnezia_generic_tag(tag: &str) -> bool {
    let tl = tag.trim().to_ascii_lowercase();
    tl.is_empty()
        || tl == "proxy"
        || tl == "outbound"
        || tl.starts_with("xray-")
        || tl.starts_with("singbox-")
        || tl.starts_with("vless-")
        || tl.starts_with("vmess-")
        || tl.starts_with("trojan-")
}

fn retag_parsed_node(node: &mut ParsedProxyNode, desired_tag: &str) {
    if desired_tag.trim().is_empty() {
        return;
    }
    node.tag = desired_tag.trim().to_string();
    node.country = detect_country_code(&node.tag);
    if let Some(obj) = node.outbound_json.as_object_mut() {
        obj.insert("tag".into(), json!(node.tag));
    }
}

fn extract_amnezia_container_nodes(
    container: &Map<String, Value>,
    outer_host: &str,
    base_tag: &str,
    idx: usize,
    raw_uri: &str,
    depth: usize,
) -> Result<Vec<ParsedProxyNode>, &'static str> {
    if depth >= MAX_AMNEZIA_DEPTH {
        return Err("recursion_limit_exceeded");
    }
    let kind = container
        .get("container")
        .and_then(Value::as_str)
        .map(|s| s.trim().to_ascii_lowercase())
        .unwrap_or_default();
    let local_host =
        lookup_json_scalar_str(&[container], &["hostName", "host_name", "server", "host"])
            .unwrap_or_else(|| outer_host.to_string());

    let sub_obj: Option<&Map<String, Value>> = [
        kind.as_str(),
        "awg",
        "amnezia-awg",
        "amnezia-awg2",
        "wireguard",
        "amnezia-wireguard",
        "xray",
        "amnezia-xray",
        "xray-reality",
        "amnezia-ssxray",
        "ssxray",
        "shadowsocks",
        "amnezia-shadowsocks",
        "ss",
        "amnezia-ss",
    ]
    .into_iter()
    .filter(|k| !k.is_empty())
    .find_map(|k| container.get(k).and_then(Value::as_object));

    let lc_val: Option<Value> = sub_obj
        .and_then(|s| s.get("last_config"))
        .or_else(|| container.get("last_config"))
        .and_then(|v| match v {
            Value::String(s) => {
                let subst = substitute_amnezia_placeholders(s, &local_host);
                let tr = subst.trim();
                if tr.starts_with('{') {
                    serde_json::from_str::<Value>(tr).ok()
                } else {
                    None
                }
            }
            Value::Object(_) => {
                let mut cloned = v.clone();
                replace_placeholders_in_json(&mut cloned, &local_host);
                Some(cloned)
            }
            _ => None,
        });
    let lc_map = lc_val.as_ref().and_then(Value::as_object);

    let is_wg_kind = matches!(
        kind.as_str(),
        "amnezia-awg" | "amnezia-awg2" | "amnezia-wireguard" | "wireguard" | "awg" | "awg2" | "wg"
    ) || (kind.is_empty()
        && (container.contains_key("awg")
            || container.contains_key("amnezia-awg")
            || container.contains_key("wireguard")
            || container.contains_key("amnezia-wireguard")
            || container.contains_key("wg_config")
            || container.contains_key("awg_config")));

    let is_xray_kind = matches!(
        kind.as_str(),
        "amnezia-xray" | "xray" | "xray-reality" | "amnezia-ssxray" | "ssxray"
    ) || (kind.is_empty()
        && (container.contains_key("xray")
            || container.contains_key("amnezia-xray")
            || container.contains_key("xray-reality")
            || container.contains_key("amnezia-ssxray")
            || container.contains_key("ssxray")));

    let is_ss_kind = matches!(
        kind.as_str(),
        "amnezia-shadowsocks" | "shadowsocks" | "amnezia-ss" | "ss"
    ) || (kind.is_empty()
        && (container.contains_key("shadowsocks")
            || container.contains_key("amnezia-shadowsocks")
            || container.contains_key("ss")));

    if is_wg_kind {
        let mut meta_maps: Vec<&Map<String, Value>> = Vec::new();
        if let Some(m) = lc_map {
            meta_maps.push(m);
        }
        if let Some(m) = sub_obj {
            meta_maps.push(m);
        }
        meta_maps.push(container);

        let raw_conf = meta_maps.iter().find_map(|m| {
            ["config", "wg_config", "awg_config", "last_config"]
                .iter()
                .find_map(|k| m.get(*k).and_then(Value::as_str))
                .map(str::trim)
                .filter(|s| !s.is_empty() && !s.starts_with('{'))
        });

        let conf_text = if let Some(raw_str) = raw_conf {
            if raw_str.starts_with("vpn://") {
                return extract_amnezia_vpn_nodes_inner(raw_str, idx, base_tag, depth + 1);
            }
            finalize_amnezia_wg_conf(raw_str, &meta_maps, &local_host)
        } else if let Some(synthesized) = synthesize_wg_conf_from_maps(&meta_maps, &local_host) {
            synthesized
        } else {
            return Err("incomplete_container");
        };

        let peers = parse_amnezia_conf_outbounds_with_prefix(base_tag, &conf_text);
        if peers.is_empty() {
            return Err("incomplete_container");
        }
        return Ok(peers
            .into_iter()
            .map(|(tag, val)| {
                let server = val
                    .get("server")
                    .and_then(Value::as_str)
                    .unwrap_or("127.0.0.1")
                    .to_string();
                let server_port = val
                    .get("server_port")
                    .and_then(Value::as_u64)
                    .unwrap_or(51820) as u16;
                let country = detect_country_code(&tag);
                ParsedProxyNode {
                    tag,
                    protocol: "wireguard".to_string(),
                    server,
                    server_port,
                    country,
                    raw_uri: raw_uri.to_string(),
                    outbound_json: val,
                }
            })
            .collect());
    }

    if is_xray_kind {
        let Some(xc) = lc_val.as_ref().or_else(|| {
            sub_obj
                .and_then(|s| s.get("config"))
                .or_else(|| container.get("config"))
        }) else {
            return Err("incomplete_container");
        };
        let mut xc_owned = xc.clone();
        replace_placeholders_in_json(&mut xc_owned, &local_host);
        let xray_cfg = if xc_owned
            .get("outbounds")
            .and_then(Value::as_array)
            .is_some()
        {
            None
        } else if xc_owned.get("protocol").and_then(Value::as_str).is_some()
            || xc_owned.get("type").and_then(Value::as_str).is_some()
        {
            Some(json!({ "outbounds": [&xc_owned] }))
        } else {
            return Err("incomplete_container");
        };
        let xray_input = xray_cfg.as_ref().unwrap_or(&xc_owned);
        let mut nodes = normalize_xray_json_configs(std::slice::from_ref(xray_input));
        if nodes.is_empty() {
            // Borrow the existing outbound array instead of cloning the full JSON subtree.
            let raw_outbounds = xc_owned
                .get("outbounds")
                .and_then(Value::as_array)
                .map(Vec::as_slice)
                .unwrap_or_else(|| std::slice::from_ref(&xc_owned));
            nodes = normalize_singbox_json_outbounds(raw_outbounds);
        }
        if nodes.is_empty() {
            return Err("incomplete_container");
        }
        let multi = nodes.len() > 1;
        for (nidx, n) in nodes.iter_mut().enumerate() {
            n.raw_uri = raw_uri.to_string();
            if is_amnezia_generic_tag(&n.tag) && !base_tag.trim().is_empty() {
                let desired = if multi {
                    format!("{base_tag} ({})", nidx + 1)
                } else {
                    base_tag.to_string()
                };
                retag_parsed_node(n, &desired);
            }
        }
        return Ok(nodes);
    }

    if is_ss_kind {
        let mut meta_maps: Vec<&Map<String, Value>> = Vec::new();
        if let Some(m) = lc_map {
            meta_maps.push(m);
        }
        if let Some(m) = sub_obj {
            meta_maps.push(m);
        }
        meta_maps.push(container);
        let node = extract_amnezia_shadowsocks_node(&meta_maps, &local_host, base_tag, raw_uri)?;
        return Ok(vec![node]);
    }

    Err("unsupported_container")
}

pub(super) fn extract_amnezia_vpn_nodes_inner(
    raw_input: &str,
    idx: usize,
    default_tag_prefix: &str,
    depth: usize,
) -> Result<Vec<ParsedProxyNode>, &'static str> {
    if depth >= MAX_AMNEZIA_DEPTH {
        return Err("recursion_limit_exceeded");
    }
    let trimmed = raw_input.trim();
    let (payload, frag_tag, orig_uri) = if trimmed.starts_with("vpn://") {
        let compact = compact_vpn_uri(trimmed);
        let (text, frag) = decode_vpn_uri_payload(&compact)?;
        (text, frag, compact)
    } else {
        (trimmed.to_string(), String::new(), trimmed.to_string())
    };

    let ptrim = payload.trim();
    if ptrim.starts_with("vpn://") {
        let inner = extract_amnezia_vpn_nodes_inner(ptrim, idx, default_tag_prefix, depth + 1)?;
        if !frag_tag.is_empty() && inner.len() == 1 {
            let mut single = inner;
            retag_parsed_node(&mut single[0], &frag_tag);
            return Ok(single);
        }
        return Ok(inner);
    }

    if ptrim.starts_with('{') {
        let Ok(root) = serde_json::from_str::<Value>(ptrim) else {
            return Err("invalid_json");
        };
        let Some(root_obj) = root.as_object() else {
            return Err("invalid_json");
        };

        // Named .conf import wrapper: `{ "name": "...", "config": "..." }`
        if let (Some(named), Some(inner_cfg)) = (
            root_obj.get("name").and_then(Value::as_str),
            root_obj.get("config").and_then(Value::as_str),
        ) {
            let clean_name = sanitize_amnezia_label(named);
            let effective_prefix = if !frag_tag.is_empty() {
                frag_tag
            } else if !clean_name.is_empty() {
                clean_name
            } else if !default_tag_prefix.trim().is_empty() {
                default_tag_prefix.trim().to_string()
            } else {
                format!("vpn-{idx}")
            };
            let cfg_trim = inner_cfg.trim();
            if cfg_trim.starts_with("vpn://") {
                return extract_amnezia_vpn_nodes_inner(
                    cfg_trim,
                    idx,
                    &effective_prefix,
                    depth + 1,
                );
            }
            let peers = parse_amnezia_conf_outbounds_with_prefix(&effective_prefix, inner_cfg);
            if peers.is_empty() {
                return Err("incomplete_container");
            }
            return Ok(peers
                .into_iter()
                .map(|(tag, val)| {
                    let server = val
                        .get("server")
                        .and_then(Value::as_str)
                        .unwrap_or("127.0.0.1")
                        .to_string();
                    let server_port = val
                        .get("server_port")
                        .and_then(Value::as_u64)
                        .unwrap_or(51820) as u16;
                    let country = detect_country_code(&tag);
                    ParsedProxyNode {
                        tag,
                        protocol: "wireguard".to_string(),
                        server,
                        server_port,
                        country,
                        raw_uri: orig_uri.clone(),
                        outbound_json: val,
                    }
                })
                .collect());
        }

        if root_obj.contains_key("cloud_api_key") || root_obj.contains_key("api_key") {
            return Err("cloud_api_key");
        }
        if let Some(proto) = root_obj.get("protocol").and_then(Value::as_str)
            && proto.to_ascii_lowercase().contains("cloud")
        {
            return Err("cloud_api_key");
        }

        let outer_host =
            lookup_json_scalar_str(&[root_obj], &["hostName", "host_name", "server", "host"])
                .unwrap_or_default();
        let outer_name = lookup_json_scalar_str(&[root_obj], &["description", "name"])
            .map(|s| sanitize_amnezia_label(&s))
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| sanitize_amnezia_label(&outer_host));

        let base_tag = if !frag_tag.is_empty() {
            frag_tag
        } else if !outer_name.is_empty() {
            outer_name
        } else if !default_tag_prefix.trim().is_empty() {
            default_tag_prefix.trim().to_string()
        } else {
            format!("vpn-{idx}")
        };

        if let Some(containers) = root_obj.get("containers").and_then(Value::as_array) {
            if containers.is_empty() || containers.len() > 32 {
                return Err("incomplete_container");
            }
            let def_kind = root_obj
                .get("defaultContainer")
                .and_then(Value::as_str)
                .map(|s| s.trim().to_ascii_lowercase())
                .unwrap_or_default();
            let mut ordered: Vec<&Map<String, Value>> = Vec::with_capacity(containers.len());
            for c in containers {
                if let Some(m) = c.as_object()
                    && m.get("container")
                        .and_then(Value::as_str)
                        .is_some_and(|k| k.trim().eq_ignore_ascii_case(&def_kind))
                {
                    ordered.push(m);
                }
            }
            for c in containers {
                if let Some(m) = c.as_object()
                    && !m
                        .get("container")
                        .and_then(Value::as_str)
                        .is_some_and(|k| k.trim().eq_ignore_ascii_case(&def_kind))
                {
                    ordered.push(m);
                }
            }

            let mut all_nodes = Vec::new();
            let mut last_err: Option<&'static str> = None;
            for c_map in ordered {
                let c_kind = c_map
                    .get("container")
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .unwrap_or("");
                let c_tag = if containers.len() > 1 && !c_kind.is_empty() {
                    let short = c_kind.strip_prefix("amnezia-").unwrap_or(c_kind);
                    format!("{base_tag} [{short}]")
                } else {
                    base_tag.clone()
                };
                match extract_amnezia_container_nodes(
                    c_map,
                    &outer_host,
                    if all_nodes.is_empty() {
                        &base_tag
                    } else {
                        &c_tag
                    },
                    idx,
                    &orig_uri,
                    depth + 1,
                ) {
                    Ok(nodes) => all_nodes.extend(nodes),
                    Err(e) => {
                        if last_err.is_none() || e == "incomplete_container" {
                            last_err = Some(e);
                        }
                    }
                }
            }
            if !all_nodes.is_empty() {
                return Ok(all_nodes);
            }
            return Err(last_err.unwrap_or("unsupported_container"));
        }

        if root_obj.contains_key("container")
            || root_obj.contains_key("awg")
            || root_obj.contains_key("wireguard")
            || root_obj.contains_key("xray")
            || root_obj.contains_key("shadowsocks")
        {
            return extract_amnezia_container_nodes(
                root_obj,
                &outer_host,
                &base_tag,
                idx,
                &orig_uri,
                depth + 1,
            );
        }

        if root_obj
            .get("outbounds")
            .and_then(Value::as_array)
            .is_some()
        {
            let mut root_val = Value::Object(root_obj.clone());
            replace_placeholders_in_json(&mut root_val, &outer_host);
            let mut nodes = normalize_xray_json_configs(std::slice::from_ref(&root_val));
            if nodes.is_empty()
                && let Some(arr) = root_val.get("outbounds").and_then(Value::as_array)
            {
                nodes = normalize_singbox_json_outbounds(arr);
            }
            if !nodes.is_empty() {
                return Ok(nodes);
            }
        }
        if let Some(raw_wg_str) = root_obj
            .get("config")
            .or_else(|| root_obj.get("wg_config"))
            .or_else(|| root_obj.get("awg_config"))
            .and_then(Value::as_str)
        {
            if raw_wg_str.trim().starts_with("vpn://") {
                return extract_amnezia_vpn_nodes_inner(raw_wg_str, idx, &base_tag, depth + 1);
            }
            let conf = finalize_amnezia_wg_conf(raw_wg_str, &[root_obj], &outer_host);
            let peers = parse_amnezia_conf_outbounds_with_prefix(&base_tag, &conf);
            if !peers.is_empty() {
                return Ok(peers
                    .into_iter()
                    .map(|(tag, val)| {
                        let server = val
                            .get("server")
                            .and_then(Value::as_str)
                            .unwrap_or("127.0.0.1")
                            .to_string();
                        let server_port = val
                            .get("server_port")
                            .and_then(Value::as_u64)
                            .unwrap_or(51820) as u16;
                        let country = detect_country_code(&tag);
                        ParsedProxyNode {
                            tag,
                            protocol: "wireguard".to_string(),
                            server,
                            server_port,
                            country,
                            raw_uri: orig_uri.clone(),
                            outbound_json: val,
                        }
                    })
                    .collect());
            }
        }
        return Err("unsupported_container");
    }

    let tag_prefix = if !frag_tag.is_empty() {
        frag_tag
    } else if !default_tag_prefix.trim().is_empty() {
        default_tag_prefix.trim().to_string()
    } else {
        format!("vpn-{idx}")
    };
    let peers = parse_amnezia_conf_outbounds_with_prefix(&tag_prefix, ptrim);
    if peers.is_empty() {
        return Err("missing_endpoint_or_keys");
    }
    Ok(peers
        .into_iter()
        .map(|(tag, outbound_json)| {
            let server = outbound_json
                .get("server")
                .and_then(Value::as_str)
                .unwrap_or("127.0.0.1")
                .to_string();
            let server_port = outbound_json
                .get("server_port")
                .and_then(Value::as_u64)
                .unwrap_or(51820) as u16;
            let country = detect_country_code(&tag);
            ParsedProxyNode {
                tag,
                protocol: "wireguard".to_string(),
                server,
                server_port,
                country,
                raw_uri: orig_uri.clone(),
                outbound_json,
            }
        })
        .collect())
}

/// Diagnose an Amnezia `vpn://` share link without throwing or mutating state,
/// distinguishing compression, encoding, cloud-API, unsupported container, and
/// incomplete configuration errors.
pub fn diagnose_amnezia_vpn_uri(uri: &str) -> Result<(), &'static str> {
    if !uri.trim().starts_with("vpn://") {
        return Err("not_vpn_uri");
    }
    extract_amnezia_vpn_nodes_inner(uri, 0, "", 0).map(|_| ())
}
