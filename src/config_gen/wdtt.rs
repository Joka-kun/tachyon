//! WDTT/CSQTT URI parsing and outbound normalization.
//!
//! Keep the protocol-specific wire and credential handling isolated from the
//! general proxy URI dispatcher and Core configuration compiler.

use std::collections::HashMap;

use serde_json::{Map, Value, json};

use super::uri_common::{
    decode_b64_flex, parse_query_params, split_host_port, url_decode, url_decode_percent,
};
use crate::geo::detect_country_code;
use crate::store::{ParsedProxyNode, parse_csqtt_hashes_tokens};

fn parse_wdtt_port_val(raw: &str) -> Option<u16> {
    let p: u16 = raw.trim().parse().ok()?;
    (p >= 1).then_some(p)
}

pub(super) fn parse_json_u16(val: &Value) -> Option<u16> {
    val.as_u64()
        .and_then(|n| u16::try_from(n).ok())
        .filter(|&p| p >= 1)
        .or_else(|| val.as_str().and_then(parse_wdtt_port_val))
}

pub(super) fn strip_ipv6_brackets(host: &str) -> String {
    let t = host.trim();
    if t.starts_with('[') && t.ends_with(']') && t.len() >= 2 {
        t[1..t.len() - 1].trim().to_string()
    } else {
        t.to_string()
    }
}

fn parse_csqtt_v2_peer(raw: &str) -> (String, Option<u16>) {
    let s = raw.trim();
    if s.is_empty() {
        return (String::new(), None);
    }
    if s.bytes().all(|b| b.is_ascii_digit())
        && let Some(p) = parse_wdtt_port_val(s)
    {
        return (String::new(), Some(p));
    }
    if let Some(stripped) = s.strip_prefix('[') {
        if let Some((h, port_str)) = stripped.split_once("]:") {
            return (h.trim().to_string(), parse_wdtt_port_val(port_str));
        }
        if s.ends_with(']') {
            return (strip_ipv6_brackets(s), None);
        }
    }
    if let Some((h, p_str)) = s.rsplit_once(':')
        && !h.contains(':')
        && let Some(port) = parse_wdtt_port_val(p_str)
    {
        return (h.trim().to_string(), Some(port));
    }
    (strip_ipv6_brackets(s), None)
}

fn parse_csqtt_v2_pairs(query: &str) -> Vec<(String, String)> {
    if query.contains('&') {
        return query
            .split('&')
            .filter(|part| !part.is_empty())
            .filter_map(|part| {
                let (k, v) = part.split_once('=')?;
                (!k.is_empty()).then(|| (k.to_string(), v.to_string()))
            })
            .collect();
    }

    const KNOWN_KEYS: &[&str] = &[
        "turn_transport=",
        "turn_username=",
        "turn_password=",
        "turn_server=",
        "device_id=",
        "srtp_mode=",
        "vk_token=",
        "password=",
        "streams=",
        "workers=",
        "server=",
        "hashes=",
        "chunk1=",
        "token=",
        "hash=",
        "host=",
        "peer=",
        "port=",
        "pass=",
        "obfs=",
        "srtp=",
        "mode=",
        "name=",
        "did=",
        "mtu=",
        "ip=",
        "v=",
    ];

    // Every recognized key is ASCII. Compare bytes directly to avoid a
    // normalized String allocation while remaining safe for UTF-8 values:
    // continuation bytes cannot match an ASCII key prefix.
    let bytes = query.as_bytes();
    let mut spans: Vec<(usize, usize)> = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let matched = KNOWN_KEYS.iter().copied().find(|key| {
            if *key == "v=" && i > 0 {
                return false;
            }
            bytes
                .get(i..i + key.len())
                .is_some_and(|candidate| candidate.eq_ignore_ascii_case(key.as_bytes()))
        });
        if let Some(k) = matched {
            spans.push((i, i + k.len()));
            i += k.len();
        } else {
            i += 1;
        }
    }

    if spans.is_empty() {
        return query
            .split_once('=')
            .filter(|(k, _)| !k.is_empty())
            .map(|(k, v)| vec![(k.to_string(), v.to_string())])
            .unwrap_or_default();
    }

    spans
        .iter()
        .enumerate()
        .map(|(idx, &(k_start, val_start))| {
            let val_end = spans.get(idx + 1).map_or(query.len(), |&(next, _)| next);
            let k_name = &query[k_start..val_start - 1];
            let val = &query[val_start..val_end];
            (k_name.to_string(), val.to_string())
        })
        .collect()
}

pub(super) struct WdttParams<'a> {
    pub(super) server: &'a str,
    pub(super) server_port: u16,
    pub(super) password: &'a str,
    pub(super) mode: &'a str,
    pub(super) obfs: &'a str,
    pub(super) raw_port: u16,
    pub(super) wg_port: u16,
    pub(super) local_port: u16,
    pub(super) hashes: &'a [String],
    pub(super) vk_auth_mode: &'a str,
    pub(super) vk_cookie: &'a str,
    pub(super) vk_client_ids: &'a [String],
    pub(super) turn_server: &'a str,
    pub(super) turn_urls: &'a [String],
    pub(super) turn_username: &'a str,
    pub(super) turn_password: &'a str,
    pub(super) turn_transport: &'a str,
    pub(super) workers: u16,
    pub(super) device_id: &'a str,
    pub(super) mtu: u16,
    pub(super) chunk1: bool,
    pub(super) wg_private_key: &'a str,
    pub(super) wg_peer_public_key: &'a str,
    pub(super) wg_address: &'a str,
}

pub(super) struct WdttUriOverrides<'a> {
    pub(super) workers: u16,
    pub(super) mtu: u16,
    pub(super) device_id: &'a str,
    pub(super) obfs: &'a str,
    pub(super) vk_auth_mode: &'a str,
    pub(super) vk_cookie: &'a str,
    pub(super) turn_server: &'a str,
    pub(super) turn_transport: &'a str,
}

fn is_valid_wdtt_vk_auth_mode(mode: &str) -> bool {
    matches!(
        mode,
        "vkcalls"
            | "legacy"
            | "cookie"
            | "oneme"
            | "max"
            | "yandex"
            | "telemost"
            | "auto"
            | "anonymous"
            | "token"
    )
}

pub(super) fn apply_wdtt_uri_overrides(obj: &mut Map<String, Value>, ov: &WdttUriOverrides<'_>) {
    if (1..=126).contains(&ov.workers) {
        obj.insert("workers".into(), json!(ov.workers));
    }
    if (576..=1500).contains(&ov.mtu) {
        obj.insert("mtu".into(), json!(ov.mtu));
    }
    let did = ov.device_id.trim();
    if !did.is_empty() && !obj.contains_key("device_id") {
        obj.insert("device_id".into(), json!(did));
    }
    let obfs = ov.obfs.trim().to_ascii_lowercase();
    if matches!(obfs.as_str(), "audio" | "video" | "unified") {
        obj.insert("obfs".into(), json!(obfs));
    }
    let vk_auth = ov.vk_auth_mode.trim().to_ascii_lowercase();
    if is_valid_wdtt_vk_auth_mode(&vk_auth) {
        obj.insert("vk_auth_mode".into(), json!(vk_auth));
    }
    if !ov.vk_cookie.is_empty() {
        obj.insert("vk_cookie".into(), json!(ov.vk_cookie));
    }
    if !ov.turn_server.trim().is_empty() {
        obj.insert("turn_server".into(), json!(ov.turn_server.trim()));
    }
    let turn_tr = ov.turn_transport.trim().to_ascii_lowercase();
    if matches!(turn_tr.as_str(), "auto" | "tcp" | "udp" | "tcp_tls" | "tls") {
        obj.insert("turn_transport".into(), json!(turn_tr));
    }
}

pub(super) fn build_wdtt_outbound_value(tag: &str, p: &WdttParams<'_>) -> Option<Value> {
    let server = p.server.trim();
    if server.is_empty() || p.password.is_empty() {
        return None;
    }
    let mode_lc = p.mode.trim().to_ascii_lowercase();
    let mode = match mode_lc.as_str() {
        "wg" | "raw" | "csqtt" | "csqtt_v1" => mode_lc.as_str(),
        _ => "csqtt",
    };
    let default_port = if mode == "wg" || mode == "raw" {
        56000
    } else {
        46000
    };
    let port = if p.server_port > 0 {
        p.server_port
    } else {
        default_port
    };

    let mut obj = Map::new();
    obj.insert("type".into(), json!("wdtt"));
    obj.insert("tag".into(), json!(tag));
    obj.insert("server".into(), json!(server));
    obj.insert("server_port".into(), json!(port));
    obj.insert("password".into(), json!(p.password));
    obj.insert("mode".into(), json!(mode));
    if p.raw_port > 0 {
        obj.insert("raw_port".into(), json!(p.raw_port));
    }
    if p.wg_port > 0 {
        obj.insert("wg_port".into(), json!(p.wg_port));
    }
    if p.local_port > 0 {
        obj.insert("local_port".into(), json!(p.local_port));
    }
    let obfs = p.obfs.trim().to_ascii_lowercase();
    if matches!(obfs.as_str(), "audio" | "video" | "unified") {
        obj.insert("obfs".into(), json!(obfs));
    }
    if !p.hashes.is_empty() {
        obj.insert("hashes".into(), json!(p.hashes));
    }
    let vk_auth = p.vk_auth_mode.trim().to_ascii_lowercase();
    if is_valid_wdtt_vk_auth_mode(&vk_auth) {
        obj.insert("vk_auth_mode".into(), json!(vk_auth));
    }
    if !p.vk_cookie.is_empty() {
        obj.insert("vk_cookie".into(), json!(p.vk_cookie));
    }
    if !p.vk_client_ids.is_empty() {
        obj.insert("vk_client_ids".into(), json!(p.vk_client_ids));
    }
    if !p.turn_server.trim().is_empty() {
        obj.insert("turn_server".into(), json!(p.turn_server.trim()));
    }
    if !p.turn_urls.is_empty() {
        obj.insert("turn_urls".into(), json!(p.turn_urls));
    }
    if !p.turn_username.is_empty() {
        obj.insert("turn_username".into(), json!(p.turn_username));
    }
    if !p.turn_password.is_empty() {
        obj.insert("turn_password".into(), json!(p.turn_password));
    }
    let turn_tr = p.turn_transport.trim().to_ascii_lowercase();
    if matches!(turn_tr.as_str(), "auto" | "tcp" | "udp" | "tcp_tls" | "tls") {
        obj.insert("turn_transport".into(), json!(turn_tr));
    }
    if (1..=126).contains(&p.workers) {
        obj.insert("workers".into(), json!(p.workers));
    }
    if !p.device_id.trim().is_empty() {
        obj.insert("device_id".into(), json!(p.device_id.trim()));
    }
    if (576..=1500).contains(&p.mtu) {
        obj.insert("mtu".into(), json!(p.mtu));
    }
    if p.chunk1 {
        obj.insert("chunk1".into(), json!(true));
    }
    if !p.wg_private_key.trim().is_empty() {
        obj.insert("wg_private_key".into(), json!(p.wg_private_key.trim()));
    }
    if !p.wg_peer_public_key.trim().is_empty() {
        obj.insert(
            "wg_peer_public_key".into(),
            json!(p.wg_peer_public_key.trim()),
        );
    }
    if !p.wg_address.trim().is_empty() {
        obj.insert("wg_address".into(), json!(p.wg_address.trim()));
    }
    Some(Value::Object(obj))
}

fn make_wdtt_node(
    full_uri: &str,
    frag_tag: &str,
    name_fallback: &str,
    default_prefix: &str,
    p: &WdttParams<'_>,
) -> Option<ParsedProxyNode> {
    let server = strip_ipv6_brackets(p.server);
    if server.is_empty() || p.password.is_empty() {
        return None;
    }
    let port = if p.server_port > 0 {
        p.server_port
    } else if p.mode == "wg" || p.mode == "raw" {
        56000
    } else {
        46000
    };
    let tag = if !frag_tag.is_empty() {
        frag_tag.to_string()
    } else if !name_fallback.trim().is_empty() {
        name_fallback.trim().to_string()
    } else {
        format!("{default_prefix}-{server}:{port}")
    };
    let mut normalized = WdttParams {
        server: &server,
        server_port: port,
        password: p.password,
        mode: p.mode,
        obfs: p.obfs,
        raw_port: p.raw_port,
        wg_port: p.wg_port,
        local_port: p.local_port,
        hashes: p.hashes,
        vk_auth_mode: p.vk_auth_mode,
        vk_cookie: p.vk_cookie,
        vk_client_ids: p.vk_client_ids,
        turn_server: p.turn_server,
        turn_urls: p.turn_urls,
        turn_username: p.turn_username,
        turn_password: p.turn_password,
        turn_transport: p.turn_transport,
        workers: p.workers,
        device_id: p.device_id,
        mtu: p.mtu,
        chunk1: p.chunk1,
        wg_private_key: p.wg_private_key,
        wg_peer_public_key: p.wg_peer_public_key,
        wg_address: p.wg_address,
    };
    if normalized.mode.is_empty() {
        normalized.mode = "wg";
    }
    let outbound_json = build_wdtt_outbound_value(&tag, &normalized)?;
    let country = detect_country_code(&tag);
    Some(ParsedProxyNode {
        tag,
        protocol: "wdtt".to_string(),
        server,
        server_port: port,
        country,
        raw_uri: full_uri.to_string(),
        outbound_json,
    })
}

pub(super) fn parse_wdtt_uri(
    full_uri: &str,
    scheme_lower: &str,
    rest: &str,
    _idx: usize,
) -> Option<ParsedProxyNode> {
    let (body, frag_tag) = match rest.split_once('#') {
        Some((b, f)) => (b.trim(), url_decode_percent(f).trim().to_string()),
        None => (rest.trim(), String::new()),
    };
    if body.is_empty() {
        return None;
    }

    let body_lc = body.to_ascii_lowercase();

    // 0. csqtt://connect?v=2&host=...&peer=...&password=...
    if scheme_lower == "csqtt" && (body_lc.starts_with("connect?") || body_lc == "connect") {
        let query = body.split_once('?').map_or("", |(_, q)| q);
        let mut params: HashMap<String, String> = HashMap::new();
        for (k_raw, v_raw) in parse_csqtt_v2_pairs(query) {
            let k = k_raw.trim().to_ascii_lowercase();
            if k.is_empty() {
                continue;
            }
            let v = if k == "hashes" || k == "hash" {
                url_decode_percent(&v_raw)
            } else {
                url_decode(&v_raw)
            };
            params.insert(k, v);
        }
        let (peer_host, peer_port) = params
            .get("peer")
            .map(|s| parse_csqtt_v2_peer(s))
            .unwrap_or_default();
        let server = params
            .get("host")
            .or_else(|| params.get("server"))
            .or_else(|| params.get("ip"))
            .map(|s| strip_ipv6_brackets(s))
            .filter(|s| !s.is_empty())
            .unwrap_or(peer_host);
        let password = params
            .get("password")
            .or_else(|| params.get("pass"))
            .cloned()
            .unwrap_or_default();
        if server.is_empty() || password.is_empty() {
            return None;
        }
        let server_port = peer_port
            .or_else(|| params.get("port").and_then(|s| parse_wdtt_port_val(s)))
            .unwrap_or(46000);
        let mode_lc = params
            .get("mode")
            .map(|s| s.trim().to_ascii_lowercase())
            .unwrap_or_default();
        let mode = if matches!(mode_lc.as_str(), "csqtt_v1" | "wg" | "raw") {
            mode_lc
        } else if params.get("v").is_some_and(|v| v.trim() == "1") {
            "csqtt_v1".to_string()
        } else {
            "csqtt".to_string()
        };
        let hashes = params
            .get("hashes")
            .or_else(|| params.get("hash"))
            .map(|raw| parse_csqtt_hashes_tokens([raw.as_str()]))
            .unwrap_or_default();
        let workers = params
            .get("workers")
            .or_else(|| params.get("streams"))
            .and_then(|s| s.trim().parse::<u16>().ok())
            .filter(|&w| (1..=126).contains(&w))
            .unwrap_or(0);
        let mtu = params
            .get("mtu")
            .and_then(|s| s.trim().parse::<u16>().ok())
            .filter(|&m| (576..=1500).contains(&m))
            .unwrap_or(0);
        let raw_port = params
            .get("raw_port")
            .or_else(|| params.get("raw"))
            .and_then(|s| parse_wdtt_port_val(s))
            .unwrap_or(0);
        let chunk1 = params.get("chunk1").is_some_and(|v| {
            matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "true" | "yes")
        });
        return make_wdtt_node(
            full_uri,
            &frag_tag,
            params.get("name").map_or("", String::as_str),
            "csqtt",
            &WdttParams {
                server: &server,
                server_port,
                password: &password,
                mode: &mode,
                obfs: params.get("obfs").map_or("", String::as_str),
                raw_port,
                wg_port: 0,
                local_port: 0,
                hashes: &hashes,
                vk_auth_mode: "",
                vk_cookie: "",
                vk_client_ids: &[],
                turn_server: params.get("turn_server").map_or("", String::as_str),
                turn_urls: &[],
                turn_username: params.get("turn_username").map_or("", String::as_str),
                turn_password: params.get("turn_password").map_or("", String::as_str),
                turn_transport: params.get("turn_transport").map_or("", String::as_str),
                workers,
                device_id: params
                    .get("did")
                    .or_else(|| params.get("device_id"))
                    .map_or("", String::as_str),
                mtu,
                chunk1,
                wg_private_key: "",
                wg_peer_public_key: "",
                wg_address: "",
            },
        );
    }

    // 1. qwdtt://config?ip=...&dtls=...&hashes=...&pass=<unencoded_password>
    if scheme_lower == "qwdtt" {
        let query_raw = body.split_once('?').map_or(body, |(_, q)| q);
        let has_known_qwdtt_keys_after = |tail: &str| {
            let tail_lc = tail.to_ascii_lowercase();
            [
                "&ip=",
                "&server=",
                "&host=",
                "&dtls=",
                "&port=",
                "&raw=",
                "&hashes=",
                "&hash=",
                "&mode=",
                "&vpn=",
                "&obfs=",
                "&streams=",
                "&workers=",
                "&name=",
            ]
            .iter()
            .any(|k| tail_lc.contains(k))
        };
        let params = if let Some((head, tail)) = query_raw.split_once("&pass=")
            && !has_known_qwdtt_keys_after(tail)
        {
            let mut p = parse_query_params(head);
            p.insert("pass".to_string(), url_decode_percent(tail));
            p
        } else if let Some(tail) = query_raw.strip_prefix("pass=")
            && !has_known_qwdtt_keys_after(tail)
        {
            let mut p = HashMap::new();
            p.insert("pass".to_string(), url_decode_percent(tail));
            p
        } else {
            parse_query_params(query_raw)
        };
        let server = params
            .get("ip")
            .or_else(|| params.get("server"))
            .or_else(|| params.get("host"))
            .map(|s| strip_ipv6_brackets(s))
            .unwrap_or_default();
        let password = params
            .get("pass")
            .or_else(|| params.get("password"))
            .cloned()
            .unwrap_or_default();
        if server.is_empty() || password.is_empty() {
            return None;
        }
        let mode_lc = params
            .get("mode")
            .or_else(|| params.get("vpn"))
            .map(|s| s.trim().to_ascii_lowercase())
            .unwrap_or_default();
        let mode = match mode_lc.as_str() {
            "raw" | "csqtt" | "csqtt_v1" => mode_lc,
            _ => "wg".to_string(),
        };
        let dtls_port = params
            .get("dtls")
            .or_else(|| params.get("port"))
            .and_then(|s| parse_wdtt_port_val(s))
            .unwrap_or(if mode == "csqtt" || mode == "csqtt_v1" {
                46000
            } else {
                56000
            });
        let raw_port = params
            .get("raw")
            .and_then(|s| parse_wdtt_port_val(s))
            .unwrap_or(0);
        let server_port = if mode == "raw" && raw_port > 0 {
            raw_port
        } else {
            dtls_port
        };
        let hashes = params
            .get("hashes")
            .or_else(|| params.get("hash"))
            .map(|raw| parse_csqtt_hashes_tokens([raw.as_str()]))
            .unwrap_or_default();
        let workers = params
            .get("streams")
            .or_else(|| params.get("workers"))
            .and_then(|s| s.trim().parse::<u16>().ok())
            .filter(|&w| (1..=126).contains(&w))
            .unwrap_or(0);
        return make_wdtt_node(
            full_uri,
            &frag_tag,
            params.get("name").map_or("", String::as_str),
            "wdtt",
            &WdttParams {
                server: &server,
                server_port,
                password: &password,
                mode: &mode,
                obfs: params.get("obfs").map_or("", String::as_str),
                raw_port,
                wg_port: 0,
                local_port: 0,
                hashes: &hashes,
                vk_auth_mode: "",
                vk_cookie: "",
                vk_client_ids: &[],
                turn_server: "",
                turn_urls: &[],
                turn_username: "",
                turn_password: "",
                turn_transport: "",
                workers,
                device_id: "",
                mtu: 0,
                chunk1: false,
                wg_private_key: "",
                wg_peer_public_key: "",
                wg_address: "",
            },
        );
    }

    // 2. Base64 / URL-safe Base64 JSON: wdtt://eyJ... or csqtt://eyJ...
    let b64_candidate = body.trim_end_matches('/');
    if !b64_candidate.contains(':')
        && !b64_candidate.contains('?')
        && !b64_candidate.contains('@')
        && let Some(decoded) = decode_b64_flex(b64_candidate)
        && let Ok(Value::Object(jmap)) = serde_json::from_slice::<Value>(&decoded)
    {
        let server = jmap
            .get("ip")
            .or_else(|| jmap.get("add"))
            .or_else(|| jmap.get("server"))
            .or_else(|| jmap.get("host"))
            .and_then(Value::as_str)
            .map(strip_ipv6_brackets)
            .unwrap_or_default();
        let password = jmap
            .get("pass")
            .or_else(|| jmap.get("id"))
            .or_else(|| jmap.get("password"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        if server.is_empty() || password.is_empty() {
            return None;
        }
        let raw_mode = jmap
            .get("vpn")
            .or_else(|| jmap.get("mode"))
            .and_then(Value::as_str)
            .map(|s| s.trim().to_ascii_lowercase())
            .unwrap_or_default();
        let mode = if scheme_lower == "csqtt" {
            if raw_mode == "csqtt_v1" {
                "csqtt_v1".to_string()
            } else {
                "csqtt".to_string()
            }
        } else if matches!(raw_mode.as_str(), "raw" | "csqtt" | "csqtt_v1") {
            raw_mode
        } else {
            "wg".to_string()
        };
        let dtls_port = jmap
            .get("dtls")
            .or_else(|| jmap.get("port"))
            .and_then(parse_json_u16)
            .unwrap_or(if mode == "csqtt" || mode == "csqtt_v1" {
                46000
            } else {
                56000
            });
        let raw_port = jmap.get("raw").and_then(parse_json_u16).unwrap_or(0);
        let server_port = if mode == "raw" {
            if raw_port > 0 {
                raw_port
            } else if dtls_port <= 65532 {
                dtls_port + 3
            } else {
                dtls_port
            }
        } else {
            dtls_port
        };
        let hashes = match jmap.get("hash").or_else(|| jmap.get("hashes")) {
            Some(Value::String(s)) => parse_csqtt_hashes_tokens([s.as_str()]),
            Some(Value::Array(arr)) => {
                let items: Vec<&str> = arr.iter().filter_map(Value::as_str).collect();
                parse_csqtt_hashes_tokens(items)
            }
            _ => Vec::new(),
        };
        let workers = jmap
            .get("workers")
            .or_else(|| jmap.get("streams"))
            .and_then(parse_json_u16)
            .filter(|&w| (1..=126).contains(&w))
            .unwrap_or(0);
        let mtu = jmap
            .get("mtu")
            .and_then(parse_json_u16)
            .filter(|&m| (576..=1500).contains(&m))
            .unwrap_or(0);
        let turn_urls: Vec<String> = jmap
            .get("turn_urls")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter_map(Value::as_str)
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default();
        return make_wdtt_node(
            full_uri,
            &frag_tag,
            jmap.get("name")
                .or_else(|| jmap.get("ps"))
                .and_then(Value::as_str)
                .unwrap_or(""),
            "wdtt",
            &WdttParams {
                server: &server,
                server_port,
                password: &password,
                mode: &mode,
                obfs: jmap.get("obfs").and_then(Value::as_str).unwrap_or(""),
                raw_port,
                wg_port: 0,
                local_port: 0,
                hashes: &hashes,
                vk_auth_mode: "",
                vk_cookie: "",
                vk_client_ids: &[],
                turn_server: jmap
                    .get("turn_server")
                    .and_then(Value::as_str)
                    .unwrap_or(""),
                turn_urls: &turn_urls,
                turn_username: jmap
                    .get("turn_username")
                    .and_then(Value::as_str)
                    .unwrap_or(""),
                turn_password: jmap
                    .get("turn_password")
                    .and_then(Value::as_str)
                    .unwrap_or(""),
                turn_transport: jmap
                    .get("turn_transport")
                    .and_then(Value::as_str)
                    .unwrap_or(""),
                workers,
                device_id: jmap
                    .get("did")
                    .or_else(|| jmap.get("device_id"))
                    .and_then(Value::as_str)
                    .unwrap_or(""),
                mtu,
                chunk1: jmap.get("chunk1").and_then(Value::as_bool).unwrap_or(false),
                wg_private_key: "",
                wg_peer_public_key: "",
                wg_address: "",
            },
        );
    }

    // 3. Colon format: wdtt://host:dtls_port:wg_port:local_port:pass:hash1,hash2#remark
    if !body.contains('?') && !body.contains('@') {
        let split_host = if let Some(rest_br) = body.strip_prefix('[') {
            rest_br
                .split_once("]:")
                .map(|(h, t)| (h.trim().to_string(), t))
        } else {
            body.split_once(':').map(|(h, t)| (h.trim().to_string(), t))
        };
        if let Some((host_part, tail)) = split_host
            && !host_part.is_empty()
            && !tail.is_empty()
        {
            let parts: Vec<&str> = tail.splitn(5, ':').collect();
            if parts.len() == 5
                && let Some(dtls_port) = parse_wdtt_port_val(parts[0])
            {
                let pass = url_decode_percent(parts[3].trim());
                if !pass.is_empty() {
                    let wg_port = parse_wdtt_port_val(parts[1]).unwrap_or(0);
                    let local_port = parse_wdtt_port_val(parts[2]).unwrap_or(0);
                    let hashes_raw = url_decode_percent(parts[4].trim());
                    let hashes = parse_csqtt_hashes_tokens([hashes_raw.as_str()]);
                    let mode = if scheme_lower == "csqtt" {
                        "csqtt"
                    } else {
                        "wg"
                    };
                    return make_wdtt_node(
                        full_uri,
                        &frag_tag,
                        "",
                        "wdtt",
                        &WdttParams {
                            server: &host_part,
                            server_port: dtls_port,
                            password: &pass,
                            mode,
                            obfs: "",
                            raw_port: 0,
                            wg_port,
                            local_port,
                            hashes: &hashes,
                            vk_auth_mode: "",
                            vk_cookie: "",
                            vk_client_ids: &[],
                            turn_server: "",
                            turn_urls: &[],
                            turn_username: "",
                            turn_password: "",
                            turn_transport: "",
                            workers: 0,
                            device_id: "",
                            mtu: 0,
                            chunk1: false,
                            wg_private_key: "",
                            wg_peer_public_key: "",
                            wg_address: "",
                        },
                    );
                }
            }
        }
    }

    // 4. Standard query URI: wdtt://[pass@]host[:port]?pass=...&hashes=...&mode=...#remark
    let (before_q, q_str) = body.split_once('?').unwrap_or((body, ""));
    let (userinfo, hp) = match before_q.split_once('@') {
        Some((u, h)) => (url_decode_percent(u), h),
        None => (String::new(), before_q),
    };
    let default_port = if scheme_lower == "csqtt" {
        46000
    } else {
        56000
    };
    let (server, port) = split_host_port(hp.trim_end_matches('/'), default_port)?;
    if server.is_empty() || port == 0 {
        return None;
    }
    let mut query: HashMap<String, String> = HashMap::new();
    for pair in q_str.split('&') {
        if pair.is_empty() {
            continue;
        }
        let (k_raw, v_raw) = pair.split_once('=').unwrap_or((pair, ""));
        let k = k_raw.trim().to_ascii_lowercase();
        if k.is_empty() {
            continue;
        }
        let v = if k == "hashes" || k == "hash" {
            url_decode_percent(v_raw)
        } else {
            url_decode(v_raw)
        };
        query.insert(k, v);
    }
    let password = if !userinfo.is_empty() {
        userinfo
    } else {
        query
            .get("pass")
            .or_else(|| query.get("password"))
            .or_else(|| query.get("id"))
            .cloned()
            .unwrap_or_default()
    };
    if password.is_empty() {
        return None;
    }
    let raw_mode = query
        .get("mode")
        .or_else(|| query.get("vpn"))
        .map(|s| s.trim().to_ascii_lowercase())
        .unwrap_or_default();
    let mode = if scheme_lower == "csqtt" {
        if raw_mode == "csqtt_v1" {
            "csqtt_v1".to_string()
        } else {
            "csqtt".to_string()
        }
    } else if matches!(raw_mode.as_str(), "raw" | "csqtt" | "csqtt_v1") {
        raw_mode
    } else {
        "wg".to_string()
    };
    let hashes = query
        .get("hashes")
        .or_else(|| query.get("hash"))
        .map(|raw| parse_csqtt_hashes_tokens([raw.as_str()]))
        .unwrap_or_default();
    let workers = query
        .get("workers")
        .or_else(|| query.get("streams"))
        .and_then(|s| s.trim().parse::<u16>().ok())
        .filter(|&w| (1..=126).contains(&w))
        .unwrap_or(0);
    let mtu = query
        .get("mtu")
        .and_then(|s| s.trim().parse::<u16>().ok())
        .filter(|&m| (576..=1500).contains(&m))
        .unwrap_or(0);
    let raw_port = query
        .get("raw_port")
        .or_else(|| query.get("raw"))
        .and_then(|s| parse_wdtt_port_val(s))
        .unwrap_or(0);
    let chunk1 = query
        .get("chunk1")
        .is_some_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "true" | "yes"));
    make_wdtt_node(
        full_uri,
        &frag_tag,
        query
            .get("name")
            .or_else(|| query.get("ps"))
            .map_or("", String::as_str),
        "wdtt",
        &WdttParams {
            server: &server,
            server_port: port,
            password: &password,
            mode: &mode,
            obfs: query.get("obfs").map_or("", String::as_str),
            raw_port,
            wg_port: 0,
            local_port: 0,
            hashes: &hashes,
            vk_auth_mode: "",
            vk_cookie: "",
            vk_client_ids: &[],
            turn_server: query.get("turn_server").map_or("", String::as_str),
            turn_urls: &[],
            turn_username: query.get("turn_username").map_or("", String::as_str),
            turn_password: query.get("turn_password").map_or("", String::as_str),
            turn_transport: query.get("turn_transport").map_or("", String::as_str),
            workers,
            device_id: query
                .get("did")
                .or_else(|| query.get("device_id"))
                .map_or("", String::as_str),
            mtu,
            chunk1,
            wg_private_key: "",
            wg_peer_public_key: "",
            wg_address: "",
        },
    )
}

#[cfg(test)]
mod tests {
    use super::parse_csqtt_v2_pairs;

    #[test]
    fn parses_ampersand_delimited_csqtt_v2_pairs() {
        assert_eq!(
            parse_csqtt_v2_pairs("host=example.org&password=secret&peer=127.0.0.1:46000"),
            vec![
                ("host".to_string(), "example.org".to_string()),
                ("password".to_string(), "secret".to_string()),
                ("peer".to_string(), "127.0.0.1:46000".to_string()),
            ]
        );
    }

    #[test]
    fn parses_concatenated_csqtt_v2_pairs_case_insensitively() {
        assert_eq!(
            parse_csqtt_v2_pairs("HOST=example.orgPASSWORD=secretPEER=127.0.0.1:46000"),
            vec![
                ("HOST".to_string(), "example.org".to_string()),
                ("PASSWORD".to_string(), "secret".to_string()),
                ("PEER".to_string(), "127.0.0.1:46000".to_string()),
            ]
        );
    }

    #[test]
    fn scans_utf8_values_without_corrupting_byte_offsets() {
        assert_eq!(
            parse_csqtt_v2_pairs("host=例え.examplePASSWORD=secret"),
            vec![
                ("host".to_string(), "例え.example".to_string()),
                ("PASSWORD".to_string(), "secret".to_string()),
            ]
        );
    }

    #[test]
    fn parses_version_prefix_and_concatenated_keys() {
        assert_eq!(
            parse_csqtt_v2_pairs("v=2HOST=example.orgPASSWORD=secret"),
            vec![
                ("v".to_string(), "2".to_string()),
                ("HOST".to_string(), "example.org".to_string()),
                ("PASSWORD".to_string(), "secret".to_string()),
            ]
        );
    }

    #[test]
    fn preserves_literal_version_marker_inside_values() {
        assert_eq!(
            parse_csqtt_v2_pairs("host=example.orgPASSWORD=containsv=literal"),
            vec![
                ("host".to_string(), "example.org".to_string()),
                ("PASSWORD".to_string(), "containsv=literal".to_string()),
            ]
        );
    }
}
