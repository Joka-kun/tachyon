//! Protocol URI dispatcher for imported proxy nodes.
//!
//! Protocol-specific decoders remain shared in the parent module until their
//! dependency boundaries are independently qualified.

use super::{
    Map, ParsedProxyNode, Value, build_tls_object, build_tls_object_with_default,
    build_transport_object, decode_b64_flex, decode_ss_userinfo, detect_country_code, json,
    normalize_awg_tag_chain, normalize_masque_key_b64, normalize_masque_vhttp,
    normalize_utls_fingerprint, parse_awg_bool, parse_awg_h_value, parse_awg_int_or_range,
    parse_fptn_token_nodes, parse_mieru_uri, parse_phobos_uri, parse_query_params, parse_vmess_uri,
    parse_vpn_uri, parse_wdtt_uri, split_host_port, url_decode_percent,
};

pub fn parse_proxy_uri(uri: &str, idx: usize) -> Option<ParsedProxyNode> {
    let uri = uri.trim();
    if uri.is_empty() || uri.starts_with('#') {
        return None;
    }
    let lower_uri = uri.to_ascii_lowercase();
    if (lower_uri.starts_with("fptn:") || lower_uri.starts_with("fptnb:"))
        && !lower_uri.starts_with("fptn://")
        && !lower_uri.starts_with("fptnb://")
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
