//! Xray JSON outbound conversion and normalization.

use super::*;

fn xray_duration_seconds(raw: &str) -> Option<f64> {
    let text = raw.trim();
    if text.is_empty() {
        return None;
    }
    if text.bytes().all(|b| b.is_ascii_digit() || b == b'.')
        && text != "."
        && let Ok(v) = text.parse::<f64>()
        && v.is_finite()
    {
        return Some(v);
    }
    let mut total = 0.0_f64;
    let mut found = false;
    let mut rest = text;
    while !rest.is_empty() {
        let num_end = rest
            .find(|c: char| !c.is_ascii_digit() && c != '.')
            .unwrap_or(rest.len());
        if num_end == 0 {
            return None;
        }
        let num_str = &rest[..num_end];
        if num_str == "." {
            return None;
        }
        let num: f64 = num_str.parse().ok()?;
        if !num.is_finite() {
            return None;
        }
        rest = &rest[num_end..];
        let (unit_len, scale) = if rest.starts_with("ns") {
            (2, 1e-9)
        } else if rest.starts_with("us") {
            (2, 1e-6)
        } else if rest.starts_with("µs") {
            ("µs".len(), 1e-6)
        } else if rest.starts_with("μs") {
            ("μs".len(), 1e-6)
        } else if rest.starts_with("ms") {
            (2, 1e-3)
        } else if rest.starts_with('d') {
            (1, 86_400.0)
        } else if rest.starts_with('h') {
            (1, 3_600.0)
        } else if rest.starts_with('m') {
            (1, 60.0)
        } else if rest.starts_with('s') {
            (1, 1.0)
        } else {
            return None;
        };
        total += num * scale;
        found = true;
        rest = &rest[unit_len..];
    }
    found.then_some(total)
}

pub(super) fn xray_clamp_probe_interval(raw: &str) -> String {
    let trimmed = raw.trim();
    if let Some(secs) = xray_duration_seconds(trimmed)
        && secs < 30.0
    {
        return "30s".to_string();
    }
    trimmed.to_string()
}

fn json_bool_at(val: &Value, keys: &[&str]) -> bool {
    keys.iter().any(|k| {
        val.get(*k).is_some_and(|v| {
            v.as_bool() == Some(true)
                || v.as_i64() == Some(1)
                || v.as_str().is_some_and(|s| {
                    let s = s.trim();
                    s == "1" || s.eq_ignore_ascii_case("true")
                })
        })
    })
}

fn json_opt_bool_at(val: &Value, keys: &[&str]) -> Option<bool> {
    keys.iter().find_map(|k| {
        let v = val.get(*k)?;
        if let Some(b) = v.as_bool() {
            return Some(b);
        }
        if let Some(n) = v.as_i64() {
            return Some(n != 0);
        }
        v.as_str().and_then(|s| {
            let s = s.trim();
            if s == "1" || s.eq_ignore_ascii_case("true") || s.eq_ignore_ascii_case("yes") {
                Some(true)
            } else if s == "0"
                || s.eq_ignore_ascii_case("false")
                || s.eq_ignore_ascii_case("no")
            {
                Some(false)
            } else {
                None
            }
        })
    })
}

fn json_port_at(vals: &[Option<&Value>]) -> Option<u16> {
    for v in vals.iter().flatten() {
        if let Some(p) = parse_json_u16(v)
            && p > 0
        {
            return Some(p);
        }
    }
    None
}

fn parse_packet_size_range(val: &Value) -> Option<(u64, u64)> {
    let raw = val.as_str()?.trim();
    let (a, b) = raw.split_once('-')?;
    let lo = a.trim().parse::<u64>().ok()?;
    let hi = b.trim().parse::<u64>().ok()?;
    if lo > 0 && hi >= lo {
        Some((lo, hi))
    } else {
        None
    }
}

fn xray_tls_from_stream(stream: &Value, network: &str) -> Option<Value> {
    let security = json_str_at(stream, &["security"]).unwrap_or("");
    let is_reality = security.eq_ignore_ascii_case("reality");
    let has_tls_security = is_reality
        || security.eq_ignore_ascii_case("tls")
        || security.eq_ignore_ascii_case("xtls");
    let reality = stream.get("realitySettings").unwrap_or(&Value::Null);
    let tls_settings = stream.get("tlsSettings").unwrap_or(&Value::Null);
    let settings = if is_reality {
        reality
    } else {
        tls_settings
    };
    let has_settings = settings.as_object().is_some_and(|m| !m.is_empty());
    if !has_tls_security && !has_settings {
        return None;
    }

    let mut tls = Map::new();
    tls.insert("enabled".into(), json!(true));
    if let Some(sni) = json_str_at(settings, &["serverName", "server_name", "sni"]) {
        tls.insert("server_name".into(), json!(sni));
    }
    if json_bool_at(settings, &["allowInsecure", "insecure"]) {
        tls.insert("insecure".into(), json!(true));
    }
    let mut alpn: Vec<String> = match settings.get("alpn") {
        Some(Value::Array(arr)) => arr
            .iter()
            .filter_map(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(String::from)
            .collect(),
        Some(Value::String(s)) => s
            .split(',')
            .map(str::trim)
            .filter(|v| !v.is_empty())
            .map(String::from)
            .collect(),
        _ => Vec::new(),
    };
    if alpn.is_empty() {
        if network.eq_ignore_ascii_case("xhttp")
            || network.eq_ignore_ascii_case("splithttp")
        {
            alpn.push("h2".to_string());
            alpn.push("http/1.1".to_string());
        } else if network.eq_ignore_ascii_case("ws")
            || network.eq_ignore_ascii_case("httpupgrade")
        {
            alpn.push("http/1.1".to_string());
        } else if network.eq_ignore_ascii_case("http")
            || network.eq_ignore_ascii_case("h2")
            || network.eq_ignore_ascii_case("grpc")
        {
            alpn.push("h2".to_string());
        }
    }
    if !alpn.is_empty() {
        tls.insert("alpn".into(), json!(alpn));
    }
    if let Some(raw_fp) = json_str_at(settings, &["fingerprint", "fp"]) {
        let fp = normalize_utls_fingerprint(raw_fp);
        if !fp.is_empty() {
            tls.insert("utls".into(), json!({ "enabled": true, "fingerprint": fp }));
        }
    }
    if let Some(pin) = json_str_at(
        settings,
        &["pinnedPeerCertSha256", "pinned_peer_cert_sha256"],
    ) {
        tls.insert("certificate_sha256".into(), json!([pin]));
    }
    let has_reality = reality.as_object().is_some_and(|m| !m.is_empty());
    if is_reality || has_reality {
        let mut r_obj = Map::new();
        r_obj.insert("enabled".into(), json!(true));
        if let Some(pk) = json_str_at(reality, &["publicKey", "public_key"])
            .or_else(|| json_str_at(settings, &["publicKey", "public_key"]))
        {
            r_obj.insert("public_key".into(), json!(pk));
        }
        if let Some(sid) = json_str_at(reality, &["shortId", "short_id"])
            .or_else(|| json_str_at(settings, &["shortId", "short_id"]))
        {
            r_obj.insert("short_id".into(), json!(sid));
        }
        if let Some(mlkem) = json_opt_bool_at(
            reality,
            &[
                "support_x25519mlkem768",
                "supportX25519MLKEM768",
                "support-x25519mlkem768",
            ],
        )
        .or_else(|| {
            json_opt_bool_at(
                settings,
                &[
                    "support_x25519mlkem768",
                    "supportX25519MLKEM768",
                    "support-x25519mlkem768",
                ],
            )
        }) {
            r_obj.insert("support_x25519mlkem768".into(), json!(mlkem));
        } else if json_str_at(reality, &["mldsa65Verify", "pqv"])
            .or_else(|| json_str_at(settings, &["mldsa65Verify", "pqv"]))
            .is_some()
        {
            r_obj.insert("support_x25519mlkem768".into(), json!(true));
        }
        tls.insert("reality".into(), Value::Object(r_obj));
        if !tls.contains_key("utls") {
            tls.insert(
                "utls".into(),
                json!({ "enabled": true, "fingerprint": "chrome" }),
            );
        }
    }
    let has_tcp_frag = stream
        .get("finalmask")
        .and_then(|fm| fm.get("tcp"))
        .and_then(Value::as_array)
        .is_some_and(|arr| {
            arr.iter().any(|e| {
                json_str_at(e, &["type"]).is_some_and(|t| t.eq_ignore_ascii_case("fragment"))
            })
        });
    if json_bool_at(settings, &["fragment", "tls_fragment"]) || has_tcp_frag {
        tls.insert("fragment".into(), json!(true));
    }
    Some(Value::Object(tls))
}

fn xray_transport_from_stream(stream: &Value) -> Option<Value> {
    let network = json_str_at(stream, &["network"]).unwrap_or("");
    match network {
        n if n.is_empty() || n.eq_ignore_ascii_case("tcp") => None,
        n if n.eq_ignore_ascii_case("ws") => {
            let s = stream.get("wsSettings").unwrap_or(&Value::Null);
            let mut tr = Map::new();
            tr.insert("type".into(), json!("ws"));
            tr.insert(
                "path".into(),
                json!(json_str_at(s, &["path"]).unwrap_or("/")),
            );
            if let Some(host) = s
                .get("headers")
                .and_then(|h| json_str_at(h, &["Host", "host"]))
                .or_else(|| json_str_at(s, &["host"]))
            {
                tr.insert("headers".into(), json!({ "Host": host }));
            }
            Some(Value::Object(tr))
        }
        n if n.eq_ignore_ascii_case("grpc") => {
            let s = stream.get("grpcSettings").unwrap_or(&Value::Null);
            let mut tr = Map::new();
            tr.insert("type".into(), json!("grpc"));
            if let Some(sn) = json_str_at(s, &["serviceName", "service_name"]) {
                tr.insert("service_name".into(), json!(sn));
            }
            Some(Value::Object(tr))
        }
        n if n.eq_ignore_ascii_case("http") || n.eq_ignore_ascii_case("h2") => {
            let s = stream.get("httpSettings").unwrap_or(&Value::Null);
            let mut tr = Map::new();
            tr.insert("type".into(), json!("http"));
            if let Some(path) = s.get("path").and_then(|p| {
                p.as_array()
                    .and_then(|a| a.first())
                    .and_then(Value::as_str)
                    .or_else(|| p.as_str())
            }) {
                tr.insert("path".into(), json!(path));
            }
            if let Some(host) = s.get("host") {
                if let Some(arr) = host.as_array() {
                    tr.insert("host".into(), Value::Array(arr.clone()));
                } else if let Some(h) = host.as_str()
                    && !h.trim().is_empty()
                {
                    let hosts: Vec<&str> = h
                        .split(',')
                        .map(str::trim)
                        .filter(|v| !v.is_empty())
                        .collect();
                    tr.insert("host".into(), json!(hosts));
                }
            }
            Some(Value::Object(tr))
        }
        n if n.eq_ignore_ascii_case("httpupgrade") => {
            let s = stream.get("httpupgradeSettings").unwrap_or(&Value::Null);
            let mut tr = Map::new();
            tr.insert("type".into(), json!("httpupgrade"));
            if let Some(path) = json_str_at(s, &["path"]) {
                tr.insert("path".into(), json!(path));
            }
            if let Some(host) = json_str_at(s, &["host"]) {
                tr.insert("host".into(), json!(host));
            }
            Some(Value::Object(tr))
        }
        n if n.eq_ignore_ascii_case("xhttp") || n.eq_ignore_ascii_case("splithttp") => {
            let s = stream
                .get("xhttpSettings")
                .or_else(|| stream.get("splithttpSettings"))
                .unwrap_or(&Value::Null);
            let empty = Map::new();
            let primary = s.as_object().unwrap_or(&empty);
            Some(build_xhttp_transport(primary, primary.get("extra"), None))
        }
        _ => None,
    }
}

fn convert_xray_outbound_to_singbox(outbound: &Value, tag: &str) -> Option<Value> {
    let proto = json_str_at(outbound, &["protocol"])?;
    let settings = outbound.get("settings").unwrap_or(&Value::Null);
    let stream = outbound.get("streamSettings").unwrap_or(&Value::Null);
    let network = json_str_at(stream, &["network"]).unwrap_or("");

    let mut obj = Map::new();
    obj.insert("tag".into(), json!(tag));

    match proto {
        p if p.eq_ignore_ascii_case("vless") => {
            let vnext = settings
                .get("vnext")
                .and_then(Value::as_array)
                .and_then(|a| a.first())
                .unwrap_or(&Value::Null);
            let user = vnext
                .get("users")
                .and_then(Value::as_array)
                .and_then(|a| a.first())
                .unwrap_or(&Value::Null);
            let server = json_str_at(vnext, &["address"])
                .or_else(|| json_str_at(outbound, &["server", "address"]))
                .or_else(|| json_str_at(settings, &["address"]))?;
            let port = json_port_at(&[
                vnext.get("port"),
                outbound.get("server_port"),
                outbound.get("port"),
                settings.get("port"),
            ])?;
            let uuid = json_str_at(user, &["id"])
                .or_else(|| json_str_at(outbound, &["uuid", "id"]))
                .or_else(|| json_str_at(settings, &["id"]))?;
            obj.insert("type".into(), json!("vless"));
            obj.insert("server".into(), json!(server));
            obj.insert("server_port".into(), json!(port));
            obj.insert("uuid".into(), json!(uuid));
            if let Some(flow) = json_str_at(user, &["flow"])
                .or_else(|| json_str_at(outbound, &["flow"]))
                .or_else(|| json_str_at(settings, &["flow"]))
            {
                obj.insert("flow".into(), json!(flow));
            }
            if let Some(tls) = xray_tls_from_stream(stream, &network) {
                obj.insert("tls".into(), tls);
            }
            if let Some(tr) = xray_transport_from_stream(stream) {
                obj.insert("transport".into(), tr);
            }
        }
        p if p.eq_ignore_ascii_case("vmess") => {
            let vnext = settings
                .get("vnext")
                .and_then(Value::as_array)
                .and_then(|a| a.first())
                .unwrap_or(&Value::Null);
            let user = vnext
                .get("users")
                .and_then(Value::as_array)
                .and_then(|a| a.first())
                .unwrap_or(&Value::Null);
            let server = json_str_at(vnext, &["address"])
                .or_else(|| json_str_at(outbound, &["server", "address"]))
                .or_else(|| json_str_at(settings, &["address"]))?;
            let port = json_port_at(&[
                vnext.get("port"),
                outbound.get("server_port"),
                outbound.get("port"),
                settings.get("port"),
            ])?;
            let uuid = json_str_at(user, &["id"])
                .or_else(|| json_str_at(outbound, &["uuid", "id"]))
                .or_else(|| json_str_at(settings, &["id"]))?;
            let sec = json_str_at(user, &["security"])
                .or_else(|| json_str_at(outbound, &["security"]))
                .unwrap_or("auto");
            obj.insert("type".into(), json!("vmess"));
            obj.insert("server".into(), json!(server));
            obj.insert("server_port".into(), json!(port));
            obj.insert("uuid".into(), json!(uuid));
            obj.insert("security".into(), json!(sec));
            if let Some(aid) = user.get("alterId").and_then(Value::as_u64) {
                obj.insert("alter_id".into(), json!(aid));
            }
            if let Some(tls) = xray_tls_from_stream(stream, &network) {
                obj.insert("tls".into(), tls);
            }
            if let Some(tr) = xray_transport_from_stream(stream) {
                obj.insert("transport".into(), tr);
            }
        }
        p if p.eq_ignore_ascii_case("trojan") => {
            let srv = settings
                .get("servers")
                .and_then(Value::as_array)
                .and_then(|a| a.first())
                .unwrap_or(&Value::Null);
            let server = json_str_at(srv, &["address"])
                .or_else(|| json_str_at(outbound, &["server", "address"]))
                .or_else(|| json_str_at(settings, &["address"]))?;
            let port = json_port_at(&[
                srv.get("port"),
                outbound.get("server_port"),
                outbound.get("port"),
                settings.get("port"),
            ])?;
            let password = json_str_at(srv, &["password"])
                .or_else(|| json_str_at(outbound, &["password"]))
                .or_else(|| json_str_at(settings, &["password"]))?;
            obj.insert("type".into(), json!("trojan"));
            obj.insert("server".into(), json!(server));
            obj.insert("server_port".into(), json!(port));
            obj.insert("password".into(), json!(password));
            if let Some(tls) = xray_tls_from_stream(stream, &network) {
                obj.insert("tls".into(), tls);
            }
            if let Some(tr) = xray_transport_from_stream(stream) {
                obj.insert("transport".into(), tr);
            }
        }
        p if p.eq_ignore_ascii_case("shadowsocks") || p.eq_ignore_ascii_case("ss") => {
            let srv = settings
                .get("servers")
                .and_then(Value::as_array)
                .and_then(|a| a.first())
                .unwrap_or(&Value::Null);
            let server = json_str_at(srv, &["address"])
                .or_else(|| json_str_at(outbound, &["server", "address"]))
                .or_else(|| json_str_at(settings, &["address"]))?;
            let port = json_port_at(&[
                srv.get("port"),
                outbound.get("server_port"),
                outbound.get("port"),
                settings.get("port"),
            ])?;
            let method = json_str_at(srv, &["method", "cipher"])
                .or_else(|| json_str_at(outbound, &["method", "cipher"]))
                .or_else(|| json_str_at(settings, &["method", "cipher"]))?;
            let password = json_str_at(srv, &["password"])
                .or_else(|| json_str_at(outbound, &["password"]))
                .or_else(|| json_str_at(settings, &["password"]))?;
            obj.insert("type".into(), json!("shadowsocks"));
            obj.insert("server".into(), json!(server));
            obj.insert("server_port".into(), json!(port));
            obj.insert("method".into(), json!(method));
            obj.insert("password".into(), json!(password));
        }
        p if p.eq_ignore_ascii_case("socks")
            || p.eq_ignore_ascii_case("socks5")
            || p.eq_ignore_ascii_case("http") =>
        {
            let srv = settings
                .get("servers")
                .and_then(Value::as_array)
                .and_then(|a| a.first())
                .unwrap_or(&Value::Null);
            let user = srv
                .get("users")
                .and_then(Value::as_array)
                .and_then(|a| a.first())
                .unwrap_or(&Value::Null);
            let server = json_str_at(srv, &["address"])
                .or_else(|| json_str_at(outbound, &["server", "address"]))?;
            let port = json_port_at(&[
                srv.get("port"),
                outbound.get("server_port"),
                outbound.get("port"),
            ])?;
            let mapped_proto = if proto.eq_ignore_ascii_case("http") {
                "http"
            } else {
                "socks"
            };
            obj.insert("type".into(), json!(mapped_proto));
            obj.insert("server".into(), json!(server));
            obj.insert("server_port".into(), json!(port));
            if let Some(u) = json_str_at(user, &["user", "username"]) {
                obj.insert("username".into(), json!(u));
            }
            if let Some(pw) = json_str_at(user, &["pass", "password"]) {
                obj.insert("password".into(), json!(pw));
            }
            if proto.eq_ignore_ascii_case("http")
                && let Some(tls) = xray_tls_from_stream(stream, &network)
            {
                obj.insert("tls".into(), tls);
            }
        }
        p if p.eq_ignore_ascii_case("hysteria")
            || p.eq_ignore_ascii_case("hysteria2")
            || p.eq_ignore_ascii_case("hy2") =>
        {
            let hy_set = stream.get("hysteriaSettings").unwrap_or(&Value::Null);
            let version = settings
                .get("version")
                .and_then(Value::as_u64)
                .or_else(|| hy_set.get("version").and_then(Value::as_u64))
                .unwrap_or(if proto.eq_ignore_ascii_case("hysteria2")
                    || proto.eq_ignore_ascii_case("hy2")
                {
                    2
                } else {
                    0
                });
            if version != 2 {
                return None;
            }
            let server = json_str_at(settings, &["address", "server"])
                .or_else(|| json_str_at(outbound, &["server", "address"]))?;
            let port = json_port_at(&[
                settings.get("port"),
                outbound.get("server_port"),
                outbound.get("port"),
            ])?;
            let password = json_str_at(hy_set, &["auth"])
                .or_else(|| json_str_at(settings, &["auth", "password"]))
                .or_else(|| json_str_at(outbound, &["password"]))?;
            obj.insert("type".into(), json!("hysteria2"));
            obj.insert("server".into(), json!(server));
            obj.insert("server_port".into(), json!(port));
            obj.insert("password".into(), json!(password));

            let tls_s = stream.get("tlsSettings").unwrap_or(&Value::Null);
            let mut tls = Map::new();
            tls.insert("enabled".into(), json!(true));
            if let Some(sni) = json_str_at(tls_s, &["serverName", "server_name", "sni"]) {
                tls.insert("server_name".into(), json!(sni));
            }
            if json_bool_at(tls_s, &["allowInsecure", "insecure"]) {
                tls.insert("insecure".into(), json!(true));
            }
            if let Some(Value::Array(arr)) = tls_s.get("alpn")
                && !arr.is_empty()
            {
                tls.insert("alpn".into(), Value::Array(arr.clone()));
            }
            obj.insert("tls".into(), Value::Object(tls));

            let finalmask = stream.get("finalmask").unwrap_or(&Value::Null);
            let mask_entries: Vec<&Value> = match finalmask.get("udp") {
                Some(Value::Array(arr)) => arr.iter().collect(),
                Some(v @ Value::Object(_)) => vec![v],
                _ => Vec::new(),
            };
            let mut obfs_pw = String::new();
            let mut is_gecko = false;
            let mut min_ps = 0u64;
            let mut max_ps = 0u64;
            for entry in mask_entries {
                let utype = json_str_at(entry, &["type"]).unwrap_or("salamander");
                let u_set = entry.get("settings").unwrap_or(&Value::Null);
                if utype.eq_ignore_ascii_case("salamander")
                    || utype.eq_ignore_ascii_case("gecko")
                {
                    if utype.eq_ignore_ascii_case("gecko")
                        || json_str_at(u_set, &["mode"])
                            .or_else(|| json_str_at(entry, &["mode"]))
                            .is_some_and(|m| m.eq_ignore_ascii_case("gecko"))
                    {
                        is_gecko = true;
                    }
                    if let Some(pw) = json_str_at(u_set, &["password"])
                        .or_else(|| json_str_at(entry, &["password"]))
                    {
                        obfs_pw = pw.to_string();
                    }
                    if let Some((lo, hi)) = u_set
                        .get("packetSize")
                        .or_else(|| u_set.get("packet_size"))
                        .or_else(|| entry.get("packetSize"))
                        .and_then(parse_packet_size_range)
                    {
                        min_ps = lo;
                        max_ps = hi;
                    }
                    if let Some(lo) = u_set
                        .get("minPacketSize")
                        .or_else(|| u_set.get("min_packet_size"))
                        .and_then(Value::as_u64)
                    {
                        min_ps = lo;
                    }
                    if let Some(hi) = u_set
                        .get("maxPacketSize")
                        .or_else(|| u_set.get("max_packet_size"))
                        .and_then(Value::as_u64)
                    {
                        max_ps = hi;
                    }
                }
            }
            if !obfs_pw.is_empty() {
                let mut obfs = Map::new();
                obfs.insert(
                    "type".into(),
                    json!(if is_gecko { "gecko" } else { "salamander" }),
                );
                obfs.insert("password".into(), json!(obfs_pw));
                if is_gecko && min_ps > 0 {
                    obfs.insert("min_packet_size".into(), json!(min_ps));
                }
                if is_gecko && max_ps > 0 {
                    obfs.insert("max_packet_size".into(), json!(max_ps));
                }
                obj.insert("obfs".into(), Value::Object(obfs));
            }
        }
        "wireguard" => {
            let peer = settings
                .get("peers")
                .and_then(Value::as_array)
                .and_then(|a| a.first())
                .unwrap_or(&Value::Null);
            let ep = json_str_at(peer, &["endpoint"]).unwrap_or("");
            let (server, port) = split_host_port(ep, 51820)?;
            let priv_key = json_str_at(settings, &["secretKey", "privateKey", "private_key"])?;
            let pub_key = json_str_at(peer, &["publicKey", "public_key"])?;
            let addrs: Vec<String> = settings
                .get("address")
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(Value::as_str)
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .map(String::from)
                        .collect()
                })
                .filter(|v: &Vec<String>| !v.is_empty())
                .unwrap_or_else(|| vec!["10.0.0.2/32".to_string()]);
            obj.insert("type".into(), json!("wireguard"));
            obj.insert("server".into(), json!(server));
            obj.insert("server_port".into(), json!(port));
            obj.insert("private_key".into(), json!(priv_key));
            obj.insert("peer_public_key".into(), json!(pub_key));
            obj.insert("local_address".into(), json!(addrs));
            if let Some(mtu) = settings
                .get("mtu")
                .and_then(Value::as_u64)
                .filter(|&m| m >= 576)
            {
                obj.insert("mtu".into(), json!(mtu));
            }
            if let Some(psk) = json_str_at(peer, &["preSharedKey", "pre_shared_key"]) {
                obj.insert("pre_shared_key".into(), json!(psk));
            }
            if let Some(res) = settings.get("reserved") {
                obj.insert("reserved".into(), res.clone());
            }
        }
        _ => return None,
    }
    Some(Value::Object(obj))
}

pub(super) fn normalize_xray_json_configs(configs: &[Value]) -> Vec<ParsedProxyNode> {
    struct PlannedXray<'a> {
        outbound: &'a Value,
        orig_tag: String,
        unique_tag: String,
        detour_orig: Option<String>,
    }

    let mut taken: HashSet<String> = HashSet::new();
    let mut nodes: Vec<ParsedProxyNode> = Vec::new();

    for cfg in configs {
        let Some(raw_obs) = cfg.get("outbounds").and_then(Value::as_array) else {
            continue;
        };
        let display_name = json_str_at(cfg, &["remarks", "remark", "name", "ps"])
            .unwrap_or("")
            .to_string();

        let mut planned: Vec<PlannedXray<'_>> = Vec::new();
        let mut tag_map: HashMap<String, String> = HashMap::new();
        for (i, ob) in raw_obs.iter().enumerate() {
            let Some(proto) = json_str_at(ob, &["protocol"]) else {
                continue;
            };
            if ![
                "vless",
                "vmess",
                "trojan",
                "shadowsocks",
                "ss",
                "socks",
                "socks5",
                "http",
                "hysteria",
                "hysteria2",
                "hy2",
                "wireguard",
            ]
            .iter()
            .any(|supported| proto.eq_ignore_ascii_case(supported))
            {
                continue;
            }
            let orig_tag = json_str_at(ob, &["tag"])
                .map(String::from)
                .unwrap_or_else(|| format!("{}-{}", proto.to_ascii_lowercase(), i + 1));
            let unique_tag = make_unique_tag(&orig_tag, &mut taken);
            tag_map.insert(orig_tag.clone(), unique_tag.clone());
            let detour_orig = ob
                .get("proxySettings")
                .and_then(|p| json_str_at(p, &["tag"]))
                .or_else(|| {
                    ob.get("streamSettings")
                        .and_then(|s| s.get("sockopt"))
                        .and_then(|so| json_str_at(so, &["dialerProxy"]))
                })
                .map(String::from);
            planned.push(PlannedXray {
                outbound: ob,
                orig_tag,
                unique_tag,
                detour_orig,
            });
        }
        if planned.is_empty() {
            continue;
        }

        let balancers = cfg
            .get("routing")
            .and_then(|r| r.get("balancers"))
            .and_then(Value::as_array)
            .map(Vec::as_slice)
            .unwrap_or(&[]);

        struct BalPlan {
            tag: String,
            member_orig_tags: Vec<String>,
        }
        let mut bal_plans: Vec<BalPlan> = Vec::new();
        let mut in_balancer_orig: HashSet<String> = HashSet::new();
        for bal in balancers {
            let sels: Vec<String> = bal
                .get("selector")
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(Value::as_str)
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .map(String::from)
                        .collect()
                })
                .unwrap_or_default();
            let mut matched = Vec::new();
            for item in &planned {
                if sels
                    .iter()
                    .any(|sel| item.orig_tag.starts_with(sel.as_str()))
                    && !matched.contains(&item.orig_tag)
                {
                    in_balancer_orig.insert(item.orig_tag.clone());
                    matched.push(item.orig_tag.clone());
                }
            }
            if !matched.is_empty() {
                bal_plans.push(BalPlan {
                    tag: json_str_at(bal, &["tag"]).unwrap_or("").to_string(),
                    member_orig_tags: matched,
                });
            }
        }

        let mut detour_deps: HashSet<String> = HashSet::new();
        for item in &planned {
            if let Some(d) = &item.detour_orig
                && tag_map.contains_key(d)
            {
                detour_deps.insert(d.clone());
            }
        }

        if !bal_plans.is_empty() {
            let obs = cfg.get("observatory");
            let burst = cfg
                .get("burstObservatory")
                .or_else(|| cfg.get("burst_observatory"));
            let ping_cfg = burst.and_then(|b| b.get("pingConfig").or_else(|| b.get("ping_config")));
            let xray_ut_url = [
                ping_cfg.and_then(|p| json_str_at(p, &["destination"])),
                burst.and_then(|b| json_str_at(b, &["probeUrl", "probe_url"])),
                obs.and_then(|o| json_str_at(o, &["probeUrl", "probe_url"])),
            ]
            .into_iter()
            .flatten()
            .find(|s| !s.is_empty())
            .map(String::from);
            let xray_ut_interval = [
                ping_cfg.and_then(|p| json_str_at(p, &["interval"])),
                burst.and_then(|b| json_str_at(b, &["probeInterval", "probe_interval"])),
                obs.and_then(|o| json_str_at(o, &["probeInterval", "probe_interval"])),
            ]
            .into_iter()
            .flatten()
            .find(|s| !s.is_empty())
            .map(xray_clamp_probe_interval)
            .filter(|s| !s.is_empty());

            let mut member_group_label: HashMap<String, String> = HashMap::new();
            for (plan_idx, plan) in bal_plans.iter().enumerate() {
                let group_base = if !display_name.is_empty() {
                    if bal_plans.len() == 1 || plan_idx == 0 {
                        display_name.clone()
                    } else if !plan.tag.is_empty() {
                        format!("{display_name} ({})", plan.tag)
                    } else {
                        format!("{display_name}-{}", plan_idx + 1)
                    }
                } else if !plan.tag.is_empty() {
                    plan.tag.clone()
                } else {
                    "urltest".to_string()
                };
                let group_tag = make_unique_tag(&group_base, &mut taken);
                let mut ut_members = Vec::new();
                for orig in &plan.member_orig_tags {
                    if let Some(utag) = tag_map.get(orig) {
                        member_group_label.insert(orig.clone(), group_base.clone());
                        ut_members.push(utag.clone());
                    }
                }
                if !ut_members.is_empty() {
                    let mut ut_obj = json!({
                        "type": "urltest",
                        "tag": group_tag,
                        "outbounds": ut_members,
                    });
                    if let Some(m) = ut_obj.as_object_mut() {
                        if let Some(ref url) = xray_ut_url {
                            m.insert("url".into(), json!(url));
                        }
                        if let Some(ref interval) = xray_ut_interval {
                            m.insert("interval".into(), json!(interval));
                        }
                    }
                    nodes.push(ParsedProxyNode {
                        tag: group_tag.clone(),
                        protocol: "urltest".to_string(),
                        server: String::new(),
                        server_port: 0,
                        country: detect_country_code(&group_base),
                        raw_uri: format!("json:urltest|{group_base}"),
                        outbound_json: ut_obj,
                    });
                }
            }
            for item in &planned {
                if !in_balancer_orig.contains(&item.orig_tag)
                    && !detour_deps.contains(&item.orig_tag)
                {
                    continue;
                }
                if let Some(mut ob_val) =
                    convert_xray_outbound_to_singbox(item.outbound, &item.unique_tag)
                {
                    if let Some(d) = item.detour_orig.as_deref().and_then(|k| tag_map.get(k))
                        && let Some(m) = ob_val.as_object_mut()
                    {
                        m.insert("detour".into(), json!(d));
                    }
                    let otype = ob_val
                        .get("type")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string();
                    let server = ob_val
                        .get("server")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string();
                    let server_port = ob_val
                        .get("server_port")
                        .and_then(Value::as_u64)
                        .unwrap_or(0) as u16;
                    let group_lbl = member_group_label
                        .get(&item.orig_tag)
                        .map(String::as_str)
                        .unwrap_or(&display_name);
                    let mut cc = detect_country_code(&item.unique_tag);
                    if cc.is_empty() && !group_lbl.is_empty() {
                        cc = detect_country_code(group_lbl);
                    }
                    nodes.push(ParsedProxyNode {
                        tag: item.unique_tag.clone(),
                        protocol: otype,
                        server,
                        server_port,
                        country: cc,
                        raw_uri: format!("json:hidden|{group_lbl}"),
                        outbound_json: ob_val,
                    });
                }
            }
        } else {
            let primary_idx = planned
                .iter()
                .position(|p| p.orig_tag == "proxy")
                .unwrap_or(0);
            let non_detour_count = planned
                .iter()
                .enumerate()
                .filter(|(idx, p)| *idx == primary_idx || !detour_deps.contains(&p.orig_tag))
                .count();
            if !display_name.is_empty() && non_detour_count == 1 {
                let old_unique = planned[primary_idx].unique_tag.clone();
                taken.remove(&old_unique);
                let new_unique = make_unique_tag(&display_name, &mut taken);
                let orig = planned[primary_idx].orig_tag.clone();
                planned[primary_idx].unique_tag = new_unique.clone();
                tag_map.insert(orig, new_unique);
            }
            for (idx, item) in planned.iter().enumerate() {
                let is_detour_only = idx != primary_idx && detour_deps.contains(&item.orig_tag);
                if let Some(mut ob_val) =
                    convert_xray_outbound_to_singbox(&item.outbound, &item.unique_tag)
                {
                    if let Some(d) = item.detour_orig.as_deref().and_then(|k| tag_map.get(k))
                        && let Some(m) = ob_val.as_object_mut()
                    {
                        m.insert("detour".into(), json!(d));
                    }
                    let otype = ob_val
                        .get("type")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string();
                    let server = ob_val
                        .get("server")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string();
                    let server_port = ob_val
                        .get("server_port")
                        .and_then(Value::as_u64)
                        .unwrap_or(0) as u16;
                    let cc = detect_country_code(&item.unique_tag);
                    nodes.push(ParsedProxyNode {
                        tag: item.unique_tag.clone(),
                        protocol: otype,
                        server,
                        server_port,
                        country: cc,
                        raw_uri: if is_detour_only {
                            "json:hidden|detour".to_string()
                        } else {
                            "json:standalone".to_string()
                        },
                        outbound_json: ob_val,
                    });
                }
            }
        }
    }
    nodes
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_boolean_parsers_preserve_values_without_casefold_allocations() {
        let value = serde_json::json!({
            "true": " TrUe ",
            "yes": " YES ",
            "false": " FaLsE ",
            "no": " nO ",
            "one": "1",
            "zero": " 0 ",
            "integer_one": 1,
            "integer_two": 2
        });

        assert!(json_bool_at(&value, &["true"]));
        assert!(json_bool_at(&value, &["one"]));
        assert!(json_bool_at(&value, &["integer_one"]));
        assert!(!json_bool_at(&value, &["yes"]));
        assert!(!json_bool_at(&value, &["integer_two"]));

        assert_eq!(json_opt_bool_at(&value, &["yes"]), Some(true));
        assert_eq!(json_opt_bool_at(&value, &["false"]), Some(false));
        assert_eq!(json_opt_bool_at(&value, &["no"]), Some(false));
        assert_eq!(json_opt_bool_at(&value, &["zero"]), Some(false));
        assert_eq!(json_opt_bool_at(&value, &["missing"]), None);
    }

    #[test]
    fn xray_security_and_network_matching_remains_ascii_case_insensitive() {
        let stream = serde_json::json!({
            "security": "ReAlItY",
            "realitySettings": {
                "publicKey": "test-public-key",
                "shortId": "test-short-id"
            },
            "network": "Ws",
            "wsSettings": {
                "path": "/ws"
            }
        });

        let tls = xray_tls_from_stream(&stream, "Ws").expect("Reality TLS should be built");
        assert_eq!(
            tls.get("reality")
                .and_then(|value| value.get("enabled"))
                .and_then(Value::as_bool),
            Some(true)
        );
        assert_eq!(
            tls.get("alpn")
                .and_then(Value::as_array)
                .and_then(|values| values.first())
                .and_then(Value::as_str),
            Some("http/1.1")
        );

        let transport = xray_transport_from_stream(&stream).expect("WebSocket transport");
        assert_eq!(
            transport.get("type").and_then(Value::as_str),
            Some("ws")
        );
    }

    #[test]
    fn xray_protocol_matching_preserves_case_insensitive_imports() {
        let config = serde_json::json!({
            "outbounds": [{
                "protocol": "VLESS",
                "settings": {
                    "vnext": [{
                        "address": "example.org",
                        "port": 443,
                        "users": [{
                            "id": "00000000-0000-0000-0000-000000000000"
                        }]
                    }]
                },
                "streamSettings": {
                    "network": "TCP",
                    "security": "TLS",
                    "tlsSettings": {}
                }
            }]
        });

        let nodes = normalize_xray_json_configs(std::slice::from_ref(&config));
        assert_eq!(nodes.len(), 1);
        assert_eq!(nodes[0].tag, "vless-1");
        assert_eq!(nodes[0].protocol, "vless");
    }
}
