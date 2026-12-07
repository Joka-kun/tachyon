//! Protocol URI dispatcher and decoders for imported proxy nodes.
//!
//! Shared URI primitives and Core normalization helpers remain in the parent module.

use std::collections::{HashMap, HashSet};

use super::{
    Map, ParsedProxyNode, Value, build_tls_object, build_tls_object_with_default,
    build_transport_object, decode_b64_flex, decode_ss_userinfo, detect_country_code,
    extract_amnezia_vpn_nodes_inner, json, normalize_awg_tag_chain, normalize_masque_key_b64,
    normalize_masque_vhttp, normalize_utls_fingerprint, parse_amnezia_conf_outbounds_with_prefix,
    parse_awg_bool, parse_awg_h_value, parse_awg_int_or_range, parse_fptn_token_nodes,
    parse_query_params, parse_wdtt_uri, serialize_mieru_outbound, split_host_port, url_decode,
    url_decode_percent,
};
use super::xhttp::build_xhttp_transport;

pub fn parse_proxy_uri(uri: &str, idx: usize) -> Option<ParsedProxyNode> {
    let uri = uri.trim();
    if uri.is_empty() || uri.starts_with('#') {
        return None;
    }
    let fptn_token_prefix = uri
        .get(..5)
        .is_some_and(|head| head.eq_ignore_ascii_case("fptn:"))
        && !uri
            .get(..7)
            .is_some_and(|head| head.eq_ignore_ascii_case("fptn://"));
    let fptnb_token_prefix = uri
        .get(..6)
        .is_some_and(|head| head.eq_ignore_ascii_case("fptnb:"))
        && !uri
            .get(..8)
            .is_some_and(|head| head.eq_ignore_ascii_case("fptnb://"));
    if (fptn_token_prefix || fptnb_token_prefix)
        && let Some(first) = parse_fptn_token_nodes(uri).into_iter().next()
    {
        return Some(first);
    }

    let (scheme, rest) = uri.split_once("://")?;
    let scheme_lower = scheme.to_ascii_lowercase();

    if matches!(scheme_lower.as_str(), "csqtt" | "wdtt" | "qwdtt") {
        return parse_wdtt_uri(uri, &scheme_lower, rest, idx);
    }
    if scheme_lower == "vmess" {
        return parse_vmess_uri(uri, rest, idx);
    }
    if matches!(scheme_lower.as_str(), "mieru" | "mierus") {
        return parse_mieru_uri(uri, &scheme_lower, rest);
    }
    if scheme_lower == "vpn" {
        return parse_vpn_uri(uri, rest, idx);
    }
    if scheme_lower == "phobos" {
        return parse_phobos_uri(uri, rest, idx);
    }
    if (scheme_lower == "fptn" || scheme_lower == "fptnb")
        && let Some(first) = parse_fptn_token_nodes(uri).into_iter().next()
    {
        return Some(first);
    }

    let (before_hash, raw_tag) = match rest.split_once('#') {
        Some((b, t)) => (b, url_decode_percent(t)),
        None => (rest, String::new()),
    };
    let (authority_and_path, query_str) = match before_hash.split_once('?') {
        Some((a, q)) => (a, q),
        None => (before_hash, ""),
    };
    let params = parse_query_params(query_str);

    let (userinfo, host_port_path) = match authority_and_path.rsplit_once('@') {
        Some((u, hp)) => (url_decode_percent(u), hp.to_string()),
        None if scheme_lower == "ss" || scheme_lower == "shadowsocks" => {
            if let Some(decoded) = decode_b64_flex(authority_and_path.trim_end_matches('/'))
                .and_then(|b| String::from_utf8(b).ok())
                && let Some((u, hp)) = decoded.rsplit_once('@')
            {
                (u.to_string(), hp.to_string())
            } else {
                (String::new(), authority_and_path.to_string())
            }
        }
        None => (String::new(), authority_and_path.to_string()),
    };
    let default_port = match scheme_lower.as_str() {
        "ss" | "shadowsocks" => 8388,
        "socks" | "socks5" | "socks5h" | "socks4" | "socks4a" => 1080,
        "http" => 80,
        "wg" | "wireguard" | "awg" | "amneziawg" => 51820,
        "openvpn" | "ovpn" => 1194,
        "ssh" => 22,
        _ => 443,
    };
    let host_port = host_port_path.split('/').next().unwrap_or(&host_port_path);
    let (host, port) = split_host_port(host_port, default_port)?;

    let tag = if !raw_tag.trim().is_empty() {
        raw_tag.trim().to_string()
    } else {
        format!("{scheme_lower}-{host}:{port}-{idx}")
    };
    let country = detect_country_code(&tag);

    let outbound_json = match scheme_lower.as_str() {
        "vless" => {
            let mut obj = Map::new();
            obj.insert("type".into(), json!("vless"));
            obj.insert("tag".into(), json!(tag));
            obj.insert("server".into(), json!(host));
            obj.insert("server_port".into(), json!(port));
            obj.insert("uuid".into(), json!(userinfo));
            if let Some(flow) = params
                .get("flow")
                .map(|s| s.trim())
                .filter(|s| !s.is_empty())
            {
                let norm_flow = if flow.eq_ignore_ascii_case("xtls-rprx-vision-udp443") {
                    "xtls-rprx-vision"
                } else {
                    flow
                };
                obj.insert("flow".into(), json!(norm_flow));
            }
            if let Some(enc) = params
                .get("encryption")
                .filter(|s| !s.is_empty() && *s != "none")
            {
                obj.insert("encryption".into(), json!(enc));
            }
            if let Some(tls) = build_tls_object(&params, &host) {
                obj.insert("tls".into(), tls);
            }
            if let Some(tr) = build_transport_object(&params) {
                obj.insert("transport".into(), tr);
            }
            Value::Object(obj)
        }
        "trojan" | "trojan-go" => {
            let mut obj = Map::new();
            obj.insert("type".into(), json!("trojan"));
            obj.insert("tag".into(), json!(tag));
            obj.insert("server".into(), json!(host));
            obj.insert("server_port".into(), json!(port));
            obj.insert("password".into(), json!(userinfo));
            if let Some(tls) = build_tls_object_with_default(&params, &host, true) {
                obj.insert("tls".into(), tls);
            }
            if let Some(tr) = build_transport_object(&params) {
                obj.insert("transport".into(), tr);
            }
            Value::Object(obj)
        }
        "ss" | "shadowsocks" => {
            let (method, password) = decode_ss_userinfo(&userinfo)?;
            let mut obj = Map::new();
            obj.insert("type".into(), json!("shadowsocks"));
            obj.insert("tag".into(), json!(tag));
            obj.insert("server".into(), json!(host));
            obj.insert("server_port".into(), json!(port));
            obj.insert("method".into(), json!(method));
            obj.insert("password".into(), json!(password));
            if let Some(plugin_raw) = params
                .get("plugin")
                .map(|s| s.trim())
                .filter(|s| !s.is_empty())
            {
                let (plugin, plugin_opts) = plugin_raw
                    .split_once(';')
                    .map(|(p, o)| (p.trim(), o.trim()))
                    .unwrap_or((plugin_raw, ""));
                if !plugin.is_empty() {
                    obj.insert("plugin".into(), json!(plugin));
                }
                if !plugin_opts.is_empty() {
                    obj.insert("plugin_opts".into(), json!(plugin_opts));
                }
            }
            Value::Object(obj)
        }
        "hysteria2" | "hy2" => {
            let sni = params
                .get("sni")
                .or_else(|| params.get("peer"))
                .map(String::as_str)
                .filter(|s| !s.trim().is_empty())
                .unwrap_or(&host)
                .to_string();
            let insecure = params
                .get("insecure")
                .or_else(|| params.get("allowinsecure"))
                .or_else(|| params.get("allow_insecure"))
                .is_some_and(|v| v == "1" || v.eq_ignore_ascii_case("true"));
            let alpn: Vec<String> = params
                .get("alpn")
                .map(|s| {
                    s.split(',')
                        .map(str::trim)
                        .filter(|v| !v.is_empty())
                        .map(String::from)
                        .collect()
                })
                .filter(|v: &Vec<String>| !v.is_empty())
                .unwrap_or_else(|| vec!["h3".to_string()]);
            let mut obj = Map::new();
            obj.insert("type".into(), json!("hysteria2"));
            obj.insert("tag".into(), json!(tag));
            obj.insert("server".into(), json!(host));
            obj.insert("server_port".into(), json!(port));
            if let Some(mport) = params
                .get("mport")
                .or_else(|| params.get("ports"))
                .map(|s| s.trim())
                .filter(|s| !s.is_empty())
            {
                let ports: Vec<String> = mport
                    .split(',')
                    .map(|p| p.trim().replace('-', ":"))
                    .filter(|p| !p.is_empty())
                    .collect();
                if !ports.is_empty() {
                    obj.insert("server_ports".into(), json!(ports));
                }
            }
            obj.insert("password".into(), json!(userinfo));
            let mut tls = Map::new();
            tls.insert("enabled".into(), json!(true));
            tls.insert("server_name".into(), json!(sni));
            tls.insert("insecure".into(), json!(insecure));
            tls.insert("alpn".into(), json!(alpn));
            if let Some(pin) = params
                .get("pinsha256")
                .map(|s| s.trim())
                .filter(|s| !s.is_empty())
            {
                tls.insert("certificate_public_key_sha256".into(), json!([pin]));
            }
            obj.insert("tls".into(), Value::Object(tls));
            if let Some(obfs) = params.get("obfs").filter(|s| !s.is_empty() && *s != "none") {
                obj.insert(
                    "obfs".into(),
                    json!({
                        "type": obfs,
                        "password": params.get("obfs-password").cloned().unwrap_or_default()
                    }),
                );
            }
            Value::Object(obj)
        }
        "tuic" | "tuic5" => {
            let (uuid, password) = userinfo.split_once(':').unwrap_or((userinfo.as_str(), ""));
            let sni = params
                .get("sni")
                .map(String::as_str)
                .filter(|s| !s.is_empty())
                .unwrap_or(&host);
            let insecure = params
                .get("allowinsecure")
                .or_else(|| params.get("allow_insecure"))
                .or_else(|| params.get("insecure"))
                .is_some_and(|v| v == "1" || v.eq_ignore_ascii_case("true"));
            let alpn: Vec<String> = params
                .get("alpn")
                .map(|s| {
                    s.split(',')
                        .map(str::trim)
                        .filter(|v| !v.is_empty())
                        .map(String::from)
                        .collect()
                })
                .filter(|v: &Vec<String>| !v.is_empty())
                .unwrap_or_else(|| vec!["h3".to_string()]);
            let mut obj = Map::new();
            obj.insert("type".into(), json!("tuic"));
            obj.insert("tag".into(), json!(tag));
            obj.insert("server".into(), json!(host));
            obj.insert("server_port".into(), json!(port));
            obj.insert("uuid".into(), json!(uuid));
            obj.insert("password".into(), json!(password));
            obj.insert(
                "congestion_control".into(),
                json!(
                    params
                        .get("congestion_control")
                        .cloned()
                        .unwrap_or_else(|| "bbr".to_string())
                ),
            );
            if let Some(udp_mode) = params
                .get("udp_relay_mode")
                .map(String::as_str)
                .filter(|s| !s.is_empty())
            {
                obj.insert("udp_relay_mode".into(), json!(udp_mode));
            }
            let mut tls = Map::new();
            tls.insert("enabled".into(), json!(true));
            tls.insert("server_name".into(), json!(sni));
            tls.insert("alpn".into(), json!(alpn));
            if insecure {
                tls.insert("insecure".into(), json!(true));
            }
            obj.insert("tls".into(), Value::Object(tls));
            Value::Object(obj)
        }
        "anytls" => {
            let sni = params
                .get("sni")
                .map(String::as_str)
                .filter(|s| !s.trim().is_empty())
                .unwrap_or(&host)
                .to_string();
            let insecure = params
                .get("insecure")
                .or_else(|| params.get("allowinsecure"))
                .or_else(|| params.get("allow_insecure"))
                .is_some_and(|v| v == "1" || v.eq_ignore_ascii_case("true"));
            let mut tls = Map::new();
            tls.insert("enabled".into(), json!(true));
            tls.insert("server_name".into(), json!(sni));
            if insecure {
                tls.insert("insecure".into(), json!(true));
            }
            if let Some(alpn_raw) = params.get("alpn").filter(|s| !s.trim().is_empty()) {
                let alpn: Vec<&str> = alpn_raw
                    .split(',')
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .collect();
                if !alpn.is_empty() {
                    tls.insert("alpn".into(), json!(alpn));
                }
            }
            if let Some(fp_raw) = params
                .get("fp")
                .or_else(|| params.get("fingerprint"))
                .filter(|s| !s.trim().is_empty())
            {
                let fp = normalize_utls_fingerprint(fp_raw);
                if !fp.is_empty() {
                    tls.insert("utls".into(), json!({ "enabled": true, "fingerprint": fp }));
                }
            }
            json!({
                "type": "anytls",
                "tag": tag,
                "server": host,
                "server_port": port,
                "password": userinfo,
                "tls": Value::Object(tls)
            })
        }
        "wg" | "wireguard" | "awg" | "amneziawg" => {
            let mut obj = Map::new();
            obj.insert("type".into(), json!("wireguard"));
            obj.insert("tag".into(), json!(tag));
            obj.insert("server".into(), json!(host));
            obj.insert("server_port".into(), json!(port));
            obj.insert("private_key".into(), json!(userinfo));
            if let Some(pk) = params.get("publickey").or_else(|| params.get("public_key")) {
                obj.insert("peer_public_key".into(), json!(pk));
            }
            if let Some(psk) = params
                .get("presharedkey")
                .or_else(|| params.get("preshared_key"))
                .or_else(|| params.get("psk"))
                .filter(|s| !s.trim().is_empty())
            {
                obj.insert("pre_shared_key".into(), json!(psk.trim()));
            }
            let addrs: Vec<String> = params
                .get("address")
                .map(|raw| {
                    raw.split(',')
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .map(String::from)
                        .collect()
                })
                .filter(|v: &Vec<String>| !v.is_empty())
                .unwrap_or_else(|| vec!["10.0.0.2/32".to_string()]);
            obj.insert("local_address".into(), json!(addrs));
            if let Some(mtu) = params
                .get("mtu")
                .and_then(|s| s.trim().parse::<u16>().ok())
                .filter(|&m| m >= 576)
            {
                obj.insert("mtu".into(), json!(mtu));
            }
            if let Some(res_raw) = params.get("reserved").filter(|s| !s.trim().is_empty()) {
                let bytes: Vec<u8> = res_raw
                    .split(',')
                    .filter_map(|p| p.trim().parse::<u8>().ok())
                    .collect();
                if !bytes.is_empty() {
                    obj.insert("reserved".into(), json!(bytes));
                }
            }
            if let Some(ka) = params
                .get("keepalive")
                .or_else(|| params.get("persistent_keepalive"))
                .or_else(|| params.get("persistent_keepalive_interval"))
                .filter(|s| s.trim() != "0")
                .and_then(|s| parse_awg_int_or_range(s))
            {
                obj.insert("persistent_keepalive_interval".into(), ka);
            }
            if let Some(ports) = params.get("server_ports").filter(|s| !s.is_empty()) {
                let list: Vec<&str> = ports.split(',').collect();
                obj.insert("server_ports".into(), json!(list));
            }
            if let Some(hop) = params.get("hop_interval").filter(|s| !s.is_empty()) {
                obj.insert("hop_interval".into(), json!(hop));
            }
            for awg_key in ["jc", "jmin", "jmax", "s1", "s2", "s3", "s4"] {
                if let Some(v) = params
                    .get(awg_key)
                    .and_then(|s| s.trim().parse::<i64>().ok())
                    && v > 0
                {
                    obj.insert(awg_key.into(), json!(v));
                }
            }
            for h_key in ["h1", "h2", "h3", "h4"] {
                if let Some(raw_h) = params
                    .get(h_key)
                    .filter(|s| !s.trim().is_empty() && s.trim() != "0")
                    && let Some(v) = parse_awg_h_value(raw_h)
                {
                    obj.insert(h_key.into(), v);
                }
            }
            for cps_key in ["i1", "i2", "i3", "i4", "i5", "j1", "j2", "j3"] {
                if let Some(raw_v) = params.get(cps_key)
                    && let Some(norm) = normalize_awg_tag_chain(raw_v)
                {
                    obj.insert(cps_key.into(), json!(norm));
                }
            }
            if let Some(it) = params
                .get("itime")
                .and_then(|s| s.trim().parse::<u32>().ok())
                .filter(|&v| v > 0)
            {
                obj.insert("itime".into(), json!(it));
            }
            if let Some(hpk) = params
                .get("header_protection_key")
                .or_else(|| params.get("hpk"))
                .map(|s| s.trim())
                .filter(|s| !s.is_empty())
            {
                obj.insert("header_protection_key".into(), json!(hpk));
                for sk in ["s1", "s2", "s3", "s4"] {
                    let cur = obj.get(sk).and_then(Value::as_i64).unwrap_or(0);
                    if cur < 12 {
                        obj.insert(sk.into(), json!(20));
                    }
                }
            }
            if let Some(cpa) = params
                .get("content_padding_addition")
                .or_else(|| params.get("cpa"))
                .map(|s| s.trim())
                .filter(|s| !s.is_empty() && *s != "0")
                && let Some(v) = parse_awg_int_or_range(cpa)
            {
                obj.insert("content_padding_addition".into(), v);
            }
            for bool_key in ["random_trailers", "disable_cookies"] {
                if let Some(raw_b) = params.get(bool_key)
                    && parse_awg_bool(raw_b) == Some(true)
                {
                    obj.insert(bool_key.into(), json!(true));
                }
            }
            for range_key in [
                "rekey_after_time",
                "rekey_timeout",
                "reject_after_time",
                "keepalive_timeout",
                "max_handshake_attempts",
            ] {
                if let Some(raw_r) = params
                    .get(range_key)
                    .map(|s| s.trim())
                    .filter(|s| !s.is_empty() && *s != "0")
                    && let Some(v) = parse_awg_int_or_range(raw_r)
                {
                    obj.insert(range_key.into(), v);
                }
            }
            Value::Object(obj)
        }
        "fptn" | "fptnb" => {
            json!({
                "type": "fptn",
                "tag": tag,
                "server": host,
                "server_port": port,
                "token": userinfo,
                "sni": params.get("sni").cloned().unwrap_or_else(|| host.clone()),
            })
        }
        "socks" | "socks5" | "socks5h" | "socks4" | "socks4a" | "http" | "https" => {
            let decoded_userinfo = if !userinfo.is_empty()
                && !userinfo.contains(':')
                && matches!(scheme_lower.as_str(), "socks" | "socks5" | "socks5h")
            {
                decode_b64_flex(&userinfo)
                    .and_then(|b| String::from_utf8(b).ok())
                    .filter(|s| s.contains(':'))
                    .unwrap_or_else(|| userinfo.clone())
            } else {
                userinfo.clone()
            };
            let (u, p) = decoded_userinfo
                .split_once(':')
                .unwrap_or((decoded_userinfo.as_str(), ""));
            let mut obj = Map::new();
            obj.insert(
                "type".into(),
                json!(if scheme_lower == "http" || scheme_lower == "https" {
                    "http"
                } else {
                    "socks"
                }),
            );
            if matches!(scheme_lower.as_str(), "socks4" | "socks4a") {
                obj.insert("version".into(), json!("4a"));
            }
            obj.insert("tag".into(), json!(tag));
            obj.insert("server".into(), json!(host));
            obj.insert("server_port".into(), json!(port));
            if !u.is_empty() {
                obj.insert("username".into(), json!(u));
                obj.insert("password".into(), json!(p));
            }
            if scheme_lower == "https" {
                let sni = params
                    .get("sni")
                    .map(String::as_str)
                    .filter(|s| !s.is_empty())
                    .unwrap_or(&host);
                let insecure = params
                    .get("allowinsecure")
                    .or_else(|| params.get("allow_insecure"))
                    .or_else(|| params.get("insecure"))
                    .is_some_and(|v| v == "1" || v.eq_ignore_ascii_case("true"));
                let mut tls = Map::new();
                tls.insert("enabled".into(), json!(true));
                tls.insert("server_name".into(), json!(sni));
                if insecure {
                    tls.insert("insecure".into(), json!(true));
                }
                obj.insert("tls".into(), Value::Object(tls));
            }
            Value::Object(obj)
        }
        "naive" | "naive+https" | "naive+quic" | "naive+h2" | "naive+http2" | "naive+h3" => {
            let (u, p) = userinfo.split_once(':').unwrap_or((userinfo.as_str(), ""));
            let mut obj = Map::new();
            obj.insert("type".into(), json!("naive"));
            obj.insert("tag".into(), json!(tag));
            obj.insert("server".into(), json!(host));
            obj.insert("server_port".into(), json!(port));
            if !u.is_empty() {
                obj.insert("username".into(), json!(u));
            }
            if !p.is_empty() {
                obj.insert("password".into(), json!(p));
            }
            if matches!(scheme_lower.as_str(), "naive+quic" | "naive+h3")
                || params
                    .get("quic")
                    .is_some_and(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            {
                obj.insert("quic".into(), json!(true));
            }
            if let Some(tls) = build_tls_object_with_default(&params, &host, true) {
                obj.insert("tls".into(), tls);
            }
            Value::Object(obj)
        }
        "hysteria" | "hy" => {
            let auth = if !userinfo.is_empty() {
                userinfo.clone()
            } else {
                params
                    .get("auth")
                    .or_else(|| params.get("auth_str"))
                    .or_else(|| params.get("password"))
                    .cloned()
                    .unwrap_or_default()
            };
            let mut obj = Map::new();
            obj.insert("type".into(), json!("hysteria"));
            obj.insert("tag".into(), json!(tag));
            obj.insert("server".into(), json!(host));
            obj.insert("server_port".into(), json!(port));
            if !auth.is_empty() {
                obj.insert("auth_str".into(), json!(auth));
            }
            if let Some(obfs) = params
                .get("obfs")
                .or_else(|| params.get("obfsparam"))
                .filter(|s| !s.trim().is_empty())
            {
                obj.insert("obfs".into(), json!(obfs.trim()));
            }
            let up = params
                .get("upmbps")
                .or_else(|| params.get("up_mbps"))
                .or_else(|| params.get("up"))
                .and_then(|v| v.trim().parse::<u64>().ok())
                .filter(|&n| n > 0)
                .unwrap_or(100);
            let down = params
                .get("downmbps")
                .or_else(|| params.get("down_mbps"))
                .or_else(|| params.get("down"))
                .and_then(|v| v.trim().parse::<u64>().ok())
                .filter(|&n| n > 0)
                .unwrap_or(100);
            obj.insert("up_mbps".into(), json!(up));
            obj.insert("down_mbps".into(), json!(down));
            if let Some(tls) = build_tls_object_with_default(&params, &host, true) {
                obj.insert("tls".into(), tls);
            }
            Value::Object(obj)
        }
        "snell" => {
            if userinfo.is_empty() {
                return None;
            }
            let raw_version = params
                .get("version")
                .or_else(|| params.get("v"))
                .map(|s| s.trim())
                .filter(|s| !s.is_empty());
            let version = match raw_version {
                Some(raw) => raw.parse::<u64>().ok().filter(|v| (4..=6).contains(v))?,
                None => 5,
            };
            let mut obj = Map::new();
            obj.insert("type".into(), json!("snell"));
            obj.insert("tag".into(), json!(tag));
            obj.insert("server".into(), json!(host));
            obj.insert("server_port".into(), json!(port));
            obj.insert("psk".into(), json!(userinfo));
            obj.insert("version".into(), json!(version));
            if version != 6
                && let Some(obfs) = params
                    .get("obfs")
                    .or_else(|| params.get("plugin"))
                    .map(|s| s.trim().to_ascii_lowercase())
                    .filter(|s| matches!(s.as_str(), "http" | "tls"))
            {
                let mut om = Map::new();
                om.insert("mode".into(), json!(obfs));
                if let Some(h) = params
                    .get("obfs-host")
                    .or_else(|| params.get("obfs_host"))
                    .or_else(|| params.get("host"))
                    .filter(|s| !s.trim().is_empty())
                {
                    om.insert("host".into(), json!(h.trim()));
                }
                obj.insert("obfs".into(), Value::Object(om));
            }
            Value::Object(obj)
        }
        "shadowtls" | "stls" => {
            let pw = if !userinfo.is_empty() {
                userinfo.clone()
            } else {
                params
                    .get("password")
                    .or_else(|| params.get("pass"))
                    .cloned()
                    .unwrap_or_default()
            };
            let version = params
                .get("version")
                .or_else(|| params.get("v"))
                .and_then(|v| v.trim().parse::<u64>().ok())
                .unwrap_or(3);
            let mut obj = Map::new();
            obj.insert("type".into(), json!("shadowtls"));
            obj.insert("tag".into(), json!(tag));
            obj.insert("server".into(), json!(host));
            obj.insert("server_port".into(), json!(port));
            obj.insert("version".into(), json!(version));
            if !pw.is_empty() {
                obj.insert("password".into(), json!(pw));
            }
            if let Some(tls) = build_tls_object_with_default(&params, &host, true) {
                obj.insert("tls".into(), tls);
            }
            Value::Object(obj)
        }
        "ssh" => {
            let (u, p) = userinfo.split_once(':').unwrap_or((userinfo.as_str(), ""));
            let mut obj = Map::new();
            obj.insert("type".into(), json!("ssh"));
            obj.insert("tag".into(), json!(tag));
            obj.insert("server".into(), json!(host));
            obj.insert("server_port".into(), json!(port));
            if !u.is_empty() {
                obj.insert("user".into(), json!(u));
            }
            if !p.is_empty() {
                obj.insert("password".into(), json!(p));
            } else if let Some(pw) = params
                .get("password")
                .or_else(|| params.get("pass"))
                .filter(|s| !s.is_empty())
            {
                obj.insert("password".into(), json!(pw));
            }
            if let Some(pk) = params
                .get("pk")
                .or_else(|| params.get("private_key"))
                .filter(|s| !s.trim().is_empty())
            {
                obj.insert("private_key".into(), json!(pk));
            }
            Value::Object(obj)
        }
        "tailscale" => {
            let mut obj = Map::new();
            obj.insert("type".into(), json!("tailscale"));
            obj.insert("tag".into(), json!(tag));
            if !userinfo.trim().is_empty() {
                obj.insert("auth_key".into(), json!(userinfo.trim()));
            }
            if !host.trim().is_empty() {
                obj.insert("hostname".into(), json!(host.trim()));
            }
            if let Some(cu) = params.get("control_url").filter(|s| !s.trim().is_empty()) {
                obj.insert("control_url".into(), json!(cu.trim()));
            }
            if let Some(en) = params
                .get("exit_node")
                .or_else(|| params.get("use_exit_node"))
                .filter(|s| !s.trim().is_empty())
            {
                obj.insert("exit_node".into(), json!(en.trim()));
            }
            if params
                .get("accept_routes")
                .is_some_and(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            {
                obj.insert("accept_routes".into(), json!(true));
            }
            if params
                .get("ephemeral")
                .is_some_and(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            {
                obj.insert("ephemeral".into(), json!(true));
            }
            Value::Object(obj)
        }
        "masque" => {
            let mut obj = Map::new();
            obj.insert("type".into(), json!("masque"));
            obj.insert("tag".into(), json!(tag));
            obj.insert("server".into(), json!(host));
            obj.insert("server_port".into(), json!(port));

            let profile = params
                .get("profile")
                .map(|s| s.trim().to_ascii_lowercase())
                .filter(|s| matches!(s.as_str(), "cloudflare" | "standard"))
                .unwrap_or_else(|| "cloudflare".to_string());
            obj.insert("profile".into(), json!(profile));

            if let Some(priv_key) = params
                .get("private_key")
                .or_else(|| params.get("priv_key"))
                .or_else(|| params.get("privatekey"))
                .map(|s| normalize_masque_key_b64(s))
                .filter(|s| !s.is_empty())
            {
                obj.insert("private_key".into(), json!(priv_key));
            }
            if let Some(pub_key) = params
                .get("public_key")
                .or_else(|| params.get("pub_key"))
                .or_else(|| params.get("publickey"))
                .or_else(|| params.get("pbk"))
                .or_else(|| params.get("endpoint_pub_key"))
                .map(|s| normalize_masque_key_b64(s))
                .filter(|s| !s.is_empty())
            {
                obj.insert("public_key".into(), json!(pub_key));
            }
            if let Some(ipv4) = params
                .get("ip")
                .or_else(|| params.get("ipv4"))
                .or_else(|| params.get("local_address"))
                .map(|s| s.trim())
                .filter(|s| !s.is_empty())
            {
                obj.insert("ip".into(), json!(ipv4));
            }
            if let Some(ipv6) = params
                .get("ipv6")
                .map(|s| s.trim())
                .filter(|s| !s.is_empty())
            {
                obj.insert("ipv6".into(), json!(ipv6));
            }
            if let Some(u) = params
                .get("uri")
                .map(|s| s.trim())
                .filter(|s| !s.is_empty())
            {
                obj.insert("uri".into(), json!(u));
            }
            if let Some(mtu) = params
                .get("mtu")
                .and_then(|s| s.trim().parse::<u16>().ok())
                .filter(|&m| m > 0)
            {
                obj.insert("mtu".into(), json!(mtu));
            }
            if let Some(vhttp) = params
                .get("vhttp")
                .and_then(|s| normalize_masque_vhttp(s, false))
            {
                obj.insert("vhttp".into(), json!(vhttp));
            }
            let auth_token = params
                .get("auth_token")
                .or_else(|| params.get("token"))
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .or_else(|| {
                    let u = userinfo.trim();
                    (!u.is_empty()).then(|| u.to_string())
                });
            if let Some(token) = auth_token {
                obj.insert("auth_token".into(), json!(token));
            }
            let sni = params
                .get("sni")
                .or_else(|| params.get("server_name"))
                .map(|s| s.trim())
                .filter(|s| !s.is_empty());
            let insecure = params
                .get("insecure")
                .or_else(|| params.get("allowInsecure"))
                .is_some_and(|v| v == "1" || v.eq_ignore_ascii_case("true"));
            if sni.is_some() || insecure {
                let mut tls = json!({ "enabled": true });
                if let Some(s) = sni {
                    tls["server_name"] = json!(s);
                }
                if insecure {
                    tls["insecure"] = json!(true);
                }
                obj.insert("tls".into(), tls);
            }
            Value::Object(obj)
        }
        "mtproto" | "tg" => {
            let secret = if !userinfo.is_empty() {
                userinfo.as_str()
            } else {
                params
                    .get("secret")
                    .map(String::as_str)
                    .map(str::trim)
                    .filter(|s| !s.is_empty())?
            };
            let mut obj = Map::new();
            obj.insert("type".into(), json!("mtproto"));
            obj.insert("tag".into(), json!(tag));
            obj.insert("server".into(), json!(host));
            obj.insert("server_port".into(), json!(port));
            obj.insert("secret".into(), json!(secret));
            Value::Object(obj)
        }
        "trusttunnel" => {
            let (u, p) = userinfo.split_once(':').unwrap_or((userinfo.as_str(), ""));
            let mut obj = Map::new();
            obj.insert("type".into(), json!("trusttunnel"));
            obj.insert("tag".into(), json!(tag));
            obj.insert("server".into(), json!(host));
            obj.insert("server_port".into(), json!(port));
            if !u.is_empty() {
                obj.insert("username".into(), json!(u));
            }
            if !p.is_empty() {
                obj.insert("password".into(), json!(p));
            } else if let Some(pw) = params
                .get("password")
                .or_else(|| params.get("pass"))
                .filter(|s| !s.is_empty())
            {
                obj.insert("password".into(), json!(pw));
            }
            if params
                .get("quic")
                .is_some_and(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            {
                obj.insert("quic".into(), json!(true));
            }
            if let Some(cc) = params
                .get("quic_congestion_control")
                .or_else(|| params.get("quic-congestion-control"))
                .or_else(|| params.get("cc"))
                .filter(|s| !s.trim().is_empty())
            {
                obj.insert("quic_congestion_control".into(), json!(cc.trim()));
            }
            if let Some(tls) = build_tls_object_with_default(&params, &host, true) {
                obj.insert("tls".into(), tls);
            }
            Value::Object(obj)
        }
        "tewfai" => {
            let (uuid, password) = userinfo.split_once(':').unwrap_or((
                userinfo.as_str(),
                params
                    .get("password")
                    .or_else(|| params.get("pass"))
                    .map(String::as_str)
                    .unwrap_or(""),
            ));
            let mut obj = Map::new();
            obj.insert("type".into(), json!("tewfai"));
            obj.insert("tag".into(), json!(tag));
            obj.insert("server".into(), json!(host));
            obj.insert("server_port".into(), json!(port));
            if !uuid.is_empty() {
                obj.insert("uuid".into(), json!(uuid));
            }
            if !password.is_empty() {
                obj.insert("password".into(), json!(password));
            }
            if let Some(tls) = build_tls_object_with_default(&params, &host, true) {
                obj.insert("tls".into(), tls);
            }
            Value::Object(obj)
        }
        "openconnect" | "anyconnect" => {
            let mut obj = Map::new();
            obj.insert("type".into(), json!("openconnect"));
            obj.insert("tag".into(), json!(tag));
            obj.insert("server".into(), json!(host));
            obj.insert("server_port".into(), json!(port));
            obj.insert(
                "flavor".into(),
                json!(
                    params
                        .get("flavor")
                        .map(String::as_str)
                        .filter(|s| !s.is_empty())
                        .unwrap_or("anyconnect")
                ),
            );
            if !userinfo.is_empty() {
                if let Some((u, p)) = userinfo.split_once(':') {
                    if !u.is_empty() {
                        obj.insert("username".into(), json!(u));
                    }
                    if !p.is_empty() {
                        obj.insert("password".into(), json!(p));
                    }
                } else {
                    obj.insert("cookie".into(), json!(userinfo));
                }
            }
            if let Some(c) = params.get("cookie").filter(|s| !s.trim().is_empty()) {
                obj.insert("cookie".into(), json!(c.trim()));
            }
            if let Some(tls) = build_tls_object_with_default(&params, &host, true) {
                obj.insert("tls".into(), tls);
            }
            Value::Object(obj)
        }
        "sudoku" => {
            let mut obj = Map::new();
            obj.insert("type".into(), json!("sudoku"));
            obj.insert("tag".into(), json!(tag));
            obj.insert("server".into(), json!(host));
            obj.insert("server_port".into(), json!(port));
            let key_val = if !userinfo.is_empty() {
                userinfo.as_str()
            } else {
                params
                    .get("uuid")
                    .or_else(|| params.get("key"))
                    .or_else(|| params.get("password"))
                    .map(String::as_str)
                    .unwrap_or("")
            };
            if !key_val.is_empty() {
                obj.insert("uuid".into(), json!(key_val));
            }
            if let Some(pw) = params.get("password").filter(|s| !s.trim().is_empty()) {
                obj.insert("password".into(), json!(pw.trim()));
            }
            if let Some(tls) = build_tls_object(&params, &host) {
                obj.insert("tls".into(), tls);
            }
            Value::Object(obj)
        }
        "openvpn" | "ovpn" => {
            let proto = params
                .get("proto")
                .or_else(|| params.get("network"))
                .or_else(|| params.get("net"))
                .map(|s| s.trim().to_ascii_lowercase())
                .map(|s| if s.starts_with("tcp") { "tcp" } else { "udp" })
                .unwrap_or("udp");
            let mut obj = Map::new();
            obj.insert("type".into(), json!("openvpn-client"));
            obj.insert("tag".into(), json!(tag));
            obj.insert("server".into(), json!(host));
            obj.insert("server_port".into(), json!(port));
            obj.insert("network".into(), json!(proto));
            if !userinfo.is_empty() {
                let (u, p) = userinfo.split_once(':').unwrap_or((userinfo.as_str(), ""));
                if !u.is_empty() {
                    obj.insert("username".into(), json!(u));
                }
                if !p.is_empty() {
                    obj.insert("password".into(), json!(p));
                }
            }
            if let Some(tls) = build_tls_object(&params, &host) {
                obj.insert("tls".into(), tls);
            }
            Value::Object(obj)
        }
        _ => return None,
    };

    Some(ParsedProxyNode {
        tag,
        protocol: scheme_lower,
        server: host,
        server_port: port,
        country,
        raw_uri: uri.to_string(),
        outbound_json,
    })
}

/// Universal URI parser converting a proxy link into a `ParsedProxyNode` with native `tachyon-core` JSON.
fn parse_vmess_uri(full_uri: &str, b64_part: &str, idx: usize) -> Option<ParsedProxyNode> {
    let (body, raw_frag) = match b64_part.split_once('#') {
        Some((b, f)) => (b.trim(), url_decode_percent(f)),
        None => (b64_part.trim(), String::new()),
    };
    if body.contains('@') {
        let (before_query, query_raw) = body.split_once('?').unwrap_or((body, ""));
        let (uuid_raw, host_port_path) = before_query.rsplit_once('@')?;
        let uuid = url_decode_percent(uuid_raw).trim().to_string();
        if uuid.is_empty() {
            return None;
        }
        let host_port = host_port_path.split('/').next().unwrap_or(host_port_path);
        let (host, port) = split_host_port(host_port, 443)?;
        let params = parse_query_params(query_raw);
        let tag = if !raw_frag.trim().is_empty() {
            raw_frag.trim().to_string()
        } else {
            format!("vmess-{host}:{port}-{idx}")
        };
        let country = detect_country_code(&tag);
        let mut obj = Map::new();
        obj.insert("type".into(), json!("vmess"));
        obj.insert("tag".into(), json!(tag));
        obj.insert("server".into(), json!(host));
        obj.insert("server_port".into(), json!(port));
        obj.insert("uuid".into(), json!(uuid));
        let scy = params
            .get("encryption")
            .or_else(|| params.get("security"))
            .filter(|s| !s.trim().is_empty() && *s != "tls" && *s != "none")
            .cloned()
            .unwrap_or_else(|| "auto".to_string());
        obj.insert("security".into(), json!(scy));
        if let Some(tls) = build_tls_object(&params, &host) {
            obj.insert("tls".into(), tls);
        }
        if let Some(tr) = build_transport_object(&params) {
            obj.insert("transport".into(), tr);
        }
        return Some(ParsedProxyNode {
            tag,
            protocol: "vmess".to_string(),
            server: host,
            server_port: port,
            country,
            raw_uri: full_uri.to_string(),
            outbound_json: Value::Object(obj),
        });
    }

    let decoded = decode_b64_flex(body)?;
    let v: Value = serde_json::from_slice(&decoded).ok()?;
    let host = v.get("add")?.as_str()?.to_string();
    let port_u64 = v.get("port").and_then(|p| {
        p.as_u64()
            .or_else(|| p.as_str().and_then(|s| s.parse::<u64>().ok()))
    })?;
    let port = u16::try_from(port_u64).ok().filter(|&p| p >= 1)?;
    let uuid = v.get("id")?.as_str()?.to_string();
    let ps = v.get("ps").and_then(Value::as_str).unwrap_or("");
    let tag = if !ps.trim().is_empty() {
        ps.trim().to_string()
    } else if !raw_frag.trim().is_empty() {
        raw_frag.trim().to_string()
    } else {
        format!("vmess-{host}:{port}-{idx}")
    };
    let country = detect_country_code(&tag);
    let net = v
        .get("net")
        .and_then(Value::as_str)
        .unwrap_or("tcp")
        .trim()
        .to_ascii_lowercase();
    let tls_on = v.get("tls").is_some_and(|tv| {
        tv.as_bool() == Some(true)
            || tv.as_u64() == Some(1)
            || tv.as_str().is_some_and(|s| {
                let lc = s.trim().to_ascii_lowercase();
                lc == "tls" || lc == "1" || lc == "true"
            })
    });
    let sni = v
        .get("sni")
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty())
        .or_else(|| {
            v.get("host")
                .and_then(Value::as_str)
                .filter(|s| !s.trim().is_empty())
        })
        .unwrap_or(&host);
    let security = v
        .get("scy")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("auto");
    let alter_id = v.get("aid").and_then(|a| {
        a.as_u64()
            .or_else(|| a.as_str().and_then(|s| s.trim().parse::<u64>().ok()))
    });

    let mut obj = Map::new();
    obj.insert("type".into(), json!("vmess"));
    obj.insert("tag".into(), json!(tag));
    obj.insert("server".into(), json!(host));
    obj.insert("server_port".into(), json!(port));
    obj.insert("uuid".into(), json!(uuid));
    obj.insert("security".into(), json!(security));
    if let Some(aid) = alter_id
        && aid > 0
    {
        obj.insert("alter_id".into(), json!(aid));
    }
    if tls_on {
        let mut tls = Map::new();
        tls.insert("enabled".into(), json!(true));
        tls.insert("server_name".into(), json!(sni));
        if let Some(fp) = v
            .get("fp")
            .and_then(Value::as_str)
            .map(normalize_utls_fingerprint)
            .filter(|s| !s.is_empty())
        {
            tls.insert("utls".into(), json!({ "enabled": true, "fingerprint": fp }));
        }
        if let Some(alpn_raw) = v
            .get("alpn")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            let alpn: Vec<&str> = alpn_raw
                .split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .collect();
            if !alpn.is_empty() {
                tls.insert("alpn".into(), json!(alpn));
            }
        }
        let insecure = v
            .get("allowInsecure")
            .or_else(|| v.get("insecure"))
            .is_some_and(|iv| {
                iv.as_bool() == Some(true)
                    || iv.as_u64() == Some(1)
                    || iv
                        .as_str()
                        .is_some_and(|s| s == "1" || s.eq_ignore_ascii_case("true"))
            });
        if insecure {
            tls.insert("insecure".into(), json!(true));
        }
        obj.insert("tls".into(), Value::Object(tls));
    }
    let tr_host = v
        .get("host")
        .and_then(Value::as_str)
        .map(str::trim)
        .unwrap_or("");
    let tr_path = v
        .get("path")
        .and_then(Value::as_str)
        .map(str::trim)
        .unwrap_or("");
    match net.as_str() {
        "ws" => {
            let mut tr = Map::new();
            tr.insert("type".into(), json!("ws"));
            tr.insert(
                "path".into(),
                json!(if tr_path.is_empty() { "/" } else { tr_path }),
            );
            if !tr_host.is_empty() {
                tr.insert("headers".into(), json!({ "Host": tr_host }));
            }
            obj.insert("transport".into(), Value::Object(tr));
        }
        "grpc" => {
            obj.insert(
                "transport".into(),
                json!({
                    "type": "grpc",
                    "service_name": tr_path
                }),
            );
        }
        "http" | "h2" => {
            let mut tr = Map::new();
            tr.insert("type".into(), json!("http"));
            tr.insert(
                "path".into(),
                json!(if tr_path.is_empty() { "/" } else { tr_path }),
            );
            if !tr_host.is_empty() {
                let hosts: Vec<&str> = tr_host
                    .split(',')
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .collect();
                if !hosts.is_empty() {
                    tr.insert("host".into(), json!(hosts));
                }
            }
            obj.insert("transport".into(), Value::Object(tr));
        }
        "httpupgrade" => {
            let mut tr = Map::new();
            tr.insert("type".into(), json!("httpupgrade"));
            tr.insert(
                "path".into(),
                json!(if tr_path.is_empty() { "/" } else { tr_path }),
            );
            if !tr_host.is_empty() {
                tr.insert("host".into(), json!(tr_host));
            }
            obj.insert("transport".into(), Value::Object(tr));
        }
        "xhttp" | "splithttp" => {
            let mut primary = v.as_object().cloned().unwrap_or_default();
            primary.insert(
                "path".into(),
                json!(if tr_path.is_empty() { "/" } else { tr_path }),
            );
            if !tr_host.is_empty() {
                primary.insert("host".into(), json!(tr_host));
            }
            let extra_raw = primary.get("extra").cloned();
            obj.insert(
                "transport".into(),
                build_xhttp_transport(&primary, extra_raw.as_ref(), None),
            );
        }
        _ => {}
    }

    Some(ParsedProxyNode {
        tag,
        protocol: "vmess".to_string(),
        server: host,
        server_port: port,
        country,
        raw_uri: full_uri.to_string(),
        outbound_json: Value::Object(obj),
    })
}

fn parse_phobos_uri(full_uri: &str, _rest: &str, idx: usize) -> Option<ParsedProxyNode> {
    let trimmed = full_uri.trim();
    if trimmed.len() <= "phobos://".len()
        || !trimmed[.."phobos://".len()].eq_ignore_ascii_case("phobos://")
    {
        return None;
    }
    let body = &trimmed["phobos://".len()..];
    let (payload_raw, frag_raw) = match body.split_once('#') {
        Some((b, f)) => (b, Some(f)),
        None => (body, None),
    };
    let payload_trimmed = payload_raw.trim();
    let payload = payload_trimmed
        .strip_prefix("v1.")
        .unwrap_or(payload_trimmed);
    let decoded = decode_b64_flex(payload)?;
    let conf_text = String::from_utf8(decoded).ok()?;
    let fallback_tag = format!("phobos-{idx}");
    let (_, mut outbound_json) =
        parse_amnezia_conf_outbounds_with_prefix(&fallback_tag, &conf_text)
            .into_iter()
            .next()?;
    let server = outbound_json
        .get("server")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let server_port = outbound_json
        .get("server_port")
        .and_then(Value::as_u64)
        .unwrap_or(51820) as u16;
    let tag_from_frag = frag_raw
        .map(|f| url_decode_percent(f).trim().to_string())
        .filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("none"));
    let tag = tag_from_frag.unwrap_or_else(|| format!("phobos-{server}:{server_port}-{idx}"));
    if let Some(obj) = outbound_json.as_object_mut() {
        obj.insert("tag".into(), json!(tag));
    }
    let country = detect_country_code(&tag);
    Some(ParsedProxyNode {
        tag,
        protocol: "wireguard".to_string(),
        server,
        server_port,
        country,
        raw_uri: trimmed.to_string(),
        outbound_json,
    })
}

fn parse_vpn_uri(full_uri: &str, _rest: &str, idx: usize) -> Option<ParsedProxyNode> {
    extract_amnezia_vpn_nodes_inner(full_uri, idx, "", 0)
        .ok()
        .and_then(|mut nodes| {
            if nodes.is_empty() {
                None
            } else {
                Some(nodes.swap_remove(0))
            }
        })
}

fn split_mieru_host_optional_port(hp: &str) -> Option<(String, Option<u16>)> {
    let trimmed = hp.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Some(rest) = trimmed.strip_prefix('[') {
        let (ipv6, after) = rest.split_once(']')?;
        let host = ipv6.trim();
        if host.is_empty() || host.chars().any(char::is_whitespace) {
            return None;
        }
        if after.is_empty() {
            return Some((host.to_string(), None));
        }
        let port_str = after.strip_prefix(':')?;
        if port_str.is_empty() || !port_str.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        let port = port_str.parse::<u16>().ok().filter(|&p| p >= 1)?;
        return Some((host.to_string(), Some(port)));
    }

    if let Some((h, p_str)) = trimmed.rsplit_once(':') {
        if h.contains(':') {
            return None;
        }
        let host = h.trim();
        if host.is_empty() || host.chars().any(char::is_whitespace) {
            return None;
        }
        if p_str.is_empty() || !p_str.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        let port = p_str.parse::<u16>().ok().filter(|&p| p >= 1)?;
        return Some((host.to_string(), Some(port)));
    }

    if trimmed.chars().any(char::is_whitespace) {
        return None;
    }
    Some((trimmed.to_string(), None))
}

pub(super) fn first_port_from_specs<'a>(mut specs: impl Iterator<Item = &'a str>) -> Option<u16> {
    specs.find_map(|spec| {
        let first = spec.split(['-', ':']).next()?.trim();
        first.parse::<u16>().ok().filter(|&p| p >= 1)
    })
}

pub(super) fn append_mieru_port_specs(
    raw: &str,
    query_specs: &mut Vec<String>,
    seen_specs: &mut HashSet<String>,
    has_explicit_range: &mut bool,
    force_range: bool,
) -> bool {
    if force_range {
        *has_explicit_range = true;
    }
    for raw_tok in raw.split(|c: char| c == ',' || c.is_whitespace()) {
        let norm = raw_tok.trim().replace(':', "-");
        if norm.is_empty() {
            continue;
        }
        let spec = if let Some((lo_s, hi_s)) = norm.split_once('-') {
            if lo_s.is_empty()
                || hi_s.is_empty()
                || !lo_s.bytes().all(|b| b.is_ascii_digit())
                || !hi_s.bytes().all(|b| b.is_ascii_digit())
            {
                return false;
            }
            let Ok(lo) = lo_s.parse::<u32>() else {
                return false;
            };
            let Ok(hi) = hi_s.parse::<u32>() else {
                return false;
            };
            if !(1..=65535).contains(&lo) || !(1..=65535).contains(&hi) || lo > hi {
                return false;
            }
            if lo == hi {
                lo.to_string()
            } else {
                *has_explicit_range = true;
                format!("{lo}-{hi}")
            }
        } else {
            if !norm.bytes().all(|b| b.is_ascii_digit()) {
                return false;
            }
            let Ok(p) = norm.parse::<u16>() else {
                return false;
            };
            if p == 0 {
                return false;
            }
            p.to_string()
        };
        if seen_specs.insert(spec.clone()) {
            query_specs.push(spec);
        }
    }
    true
}

#[allow(clippy::too_many_arguments)]
pub(super) fn build_mieru_parsed_node(
    full_uri: &str,
    scheme_lower: &str,
    host: String,
    auth_port: Option<u16>,
    query_specs: Vec<String>,
    has_explicit_range: bool,
    username: String,
    password: String,
    transport_raw: Option<&str>,
    multiplexing: Option<&str>,
    traffic_pattern: Option<&str>,
    handshake_mode: Option<&str>,
    tag_override: &str,
    profile: Option<&str>,
) -> Option<ParsedProxyNode> {
    if host.is_empty() || username.is_empty() || password.is_empty() {
        return None;
    }

    let single_port: Option<u16>;
    let mut port_ranges: Vec<String> = Vec::new();
    if !query_specs.is_empty() {
        let single_query_port = if query_specs.len() == 1
            && !has_explicit_range
            && query_specs[0].bytes().all(|b| b.is_ascii_digit())
        {
            query_specs[0].parse::<u16>().ok().filter(|&p| p >= 1)
        } else {
            None
        };
        if let Some(sqp) = single_query_port {
            if auth_port.is_none() || auth_port == Some(sqp) || scheme_lower == "mierus" {
                single_port = Some(sqp);
            } else {
                single_port = auth_port;
                port_ranges = query_specs;
            }
        } else {
            port_ranges = query_specs;
            single_port = auth_port;
        }
    } else {
        single_port = Some(auth_port?);
    }

    let transport = if transport_raw
        .map(|s| s.trim().eq_ignore_ascii_case("UDP"))
        .unwrap_or(false)
    {
        "UDP"
    } else {
        "TCP"
    };

    let display_port = port_ranges
        .first()
        .cloned()
        .or_else(|| single_port.map(|p| p.to_string()))
        .unwrap_or_default();
    let tag_trim = tag_override.trim();
    let tag = if !tag_trim.is_empty() {
        tag_trim.to_string()
    } else if let Some(prof) = profile.map(str::trim).filter(|s| !s.is_empty()) {
        prof.to_string()
    } else {
        format!("{host}:{display_port}")
    };
    let country = detect_country_code(&tag);

    let mut obj = Map::new();
    obj.insert("type".into(), json!("mieru"));
    obj.insert("tag".into(), json!(tag));
    obj.insert("server".into(), json!(host));
    obj.insert("transport".into(), json!(transport));
    obj.insert("username".into(), json!(username));
    obj.insert("password".into(), json!(password));
    if !port_ranges.is_empty() {
        obj.insert("server_ports".into(), json!(port_ranges));
    }
    if let Some(sp) = single_port {
        obj.insert("server_port".into(), json!(sp));
    }
    if let Some(mux) = multiplexing.map(str::trim).filter(|s| !s.is_empty()) {
        obj.insert("multiplexing".into(), json!(mux));
    }
    if let Some(tp) = traffic_pattern.map(str::trim).filter(|s| !s.is_empty()) {
        obj.insert("traffic_pattern".into(), json!(tp));
    }
    if let Some(hm) = handshake_mode.map(str::trim).filter(|s| !s.is_empty()) {
        obj.insert("handshake_mode".into(), json!(hm));
    }

    let summary_port = single_port
        .or_else(|| first_port_from_specs(port_ranges.iter().map(String::as_str)))
        .unwrap_or(0);
    let out_val = Value::Object(obj);
    let raw_uri = if full_uri.is_empty() {
        serialize_mieru_outbound(&out_val).unwrap_or_else(|| "clash:mieru".to_string())
    } else {
        full_uri.to_string()
    };

    Some(ParsedProxyNode {
        tag,
        protocol: "mieru".to_string(),
        server: host,
        server_port: summary_port,
        country,
        raw_uri,
        outbound_json: out_val,
    })
}

fn parse_mieru_uri(full_uri: &str, scheme_lower: &str, rest: &str) -> Option<ParsedProxyNode> {
    let (before_hash, raw_fragment) = match rest.split_once('#') {
        Some((b, f)) => (b, url_decode_percent(f).trim().to_string()),
        None => (rest, String::new()),
    };
    let (authority_and_path, query_str) = match before_hash.split_once('?') {
        Some((a, q)) => (a, q),
        None => (before_hash, ""),
    };
    let authority = authority_and_path
        .split('/')
        .next()
        .unwrap_or(authority_and_path);

    let (raw_userinfo, host_port_part) = match authority.rsplit_once('@') {
        Some((u, hp)) => (u, hp),
        None => ("", authority),
    };
    let (host, auth_port) = split_mieru_host_optional_port(host_port_part)?;

    let (username, mut password) = if raw_userinfo.is_empty() {
        (String::new(), String::new())
    } else if let Some((raw_u, raw_p)) = raw_userinfo.split_once(':') {
        (url_decode_percent(raw_u), url_decode_percent(raw_p))
    } else {
        (url_decode_percent(raw_userinfo), String::new())
    };

    let mut params: HashMap<String, String> = HashMap::new();
    let mut query_specs: Vec<String> = Vec::new();
    let mut seen_specs: HashSet<String> = HashSet::new();
    let mut has_explicit_range = false;

    for pair in query_str.split('&') {
        if pair.is_empty() {
            continue;
        }
        let (raw_k, raw_v) = pair.split_once('=').unwrap_or((pair, ""));
        let key = url_decode(raw_k).trim().to_ascii_lowercase();
        if key.is_empty() {
            continue;
        }
        let val = if matches!(
            key.as_str(),
            "traffic-pattern" | "traffic_pattern" | "password" | "pass"
        ) {
            url_decode_percent(raw_v)
        } else {
            url_decode(raw_v)
        }
        .trim()
        .to_string();
        if !val.is_empty()
            && matches!(
                key.as_str(),
                "port" | "ports" | "port-range" | "server_ports"
            )
            && !append_mieru_port_specs(
                &val,
                &mut query_specs,
                &mut seen_specs,
                &mut has_explicit_range,
                key != "port",
            )
        {
            return None;
        }
        params.insert(key, val);
    }

    if password.is_empty() {
        password = params
            .get("password")
            .or_else(|| params.get("pass"))
            .cloned()
            .unwrap_or_default();
    }

    build_mieru_parsed_node(
        full_uri,
        scheme_lower,
        host,
        auth_port,
        query_specs,
        has_explicit_range,
        username,
        password,
        params
            .get("protocol")
            .or_else(|| params.get("transport"))
            .or_else(|| params.get("network"))
            .map(String::as_str),
        params
            .get("multiplexing")
            .or_else(|| params.get("mux"))
            .map(String::as_str),
        params
            .get("traffic-pattern")
            .or_else(|| params.get("traffic_pattern"))
            .map(String::as_str),
        params
            .get("handshake-mode")
            .or_else(|| params.get("handshake_mode"))
            .map(String::as_str),
        &raw_fragment,
        params.get("profile").map(String::as_str),
    )
}
