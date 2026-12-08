//! JSON and Clash YAML subscription payload parsing.

use std::collections::{HashMap, HashSet};

use serde_json::{Map, Value, json};

use super::xray::normalize_xray_json_configs;
use super::{
    append_mieru_port_specs, assign_unique_node_tag, build_mieru_parsed_node,
    build_xhttp_transport, detect_country_code, extract_amnezia_vpn_nodes_inner,
    normalize_awg_tag_chain, normalize_singbox_json_outbounds,
    normalize_singbox_json_outbounds_from_iter, normalize_utls_fingerprint, parse_awg_h_value,
    parse_fptn_token_nodes, parse_json_u16, parse_proxy_uri,
};
use crate::store::ParsedProxyNode;

fn parse_sip008_server_object(obj: &Map<String, Value>, idx: usize) -> Option<ParsedProxyNode> {
    let server = obj
        .get("server")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    let port = parse_json_u16(obj.get("server_port").unwrap_or(&Value::Null))
        .or_else(|| parse_json_u16(obj.get("port").unwrap_or(&Value::Null)))
        .unwrap_or(0);
    let method = obj
        .get("method")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    let password = obj
        .get("password")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    if server.is_empty() || port == 0 || method.is_empty() {
        return None;
    }
    let raw_tag = obj
        .get("remarks")
        .or_else(|| obj.get("tag"))
        .or_else(|| obj.get("name"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    let tag = if raw_tag.is_empty() {
        format!("ss-{server}:{port}-{idx}")
    } else {
        raw_tag.to_string()
    };
    let mut out = Map::new();
    out.insert("type".into(), json!("shadowsocks"));
    out.insert("tag".into(), json!(tag));
    out.insert("server".into(), json!(server));
    out.insert("server_port".into(), json!(port));
    out.insert("method".into(), json!(method));
    out.insert("password".into(), json!(password));
    if let Some(plugin) = obj
        .get("plugin")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        out.insert("plugin".into(), json!(plugin));
    }
    if let Some(plugin_opts) = obj
        .get("plugin_opts")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        out.insert("plugin_opts".into(), json!(plugin_opts));
    }
    Some(ParsedProxyNode {
        country: detect_country_code(&tag),
        tag,
        protocol: "ss".to_string(),
        server,
        server_port: port,
        raw_uri: String::new(),
        outbound_json: Value::Object(out),
    })
}

fn parse_json_subscription_value(val: &Value, depth: usize) -> Option<Vec<ParsedProxyNode>> {
    if depth > 4 {
        return None;
    }
    let is_xray = |v: &Value| {
        v.get("outbounds")
            .and_then(Value::as_array)
            .is_some_and(|arr| {
                arr.iter()
                    .any(|o| o.get("protocol").and_then(Value::as_str).is_some())
            })
    };
    let nodes = match val {
        Value::Array(arr) if arr.iter().any(is_xray) => normalize_xray_json_configs(arr),
        Value::Object(_) if is_xray(val) => normalize_xray_json_configs(std::slice::from_ref(val)),
        Value::Array(arr) if arr.iter().all(Value::is_string) => {
            let mut str_nodes = Vec::new();
            for (idx, item) in arr.iter().enumerate() {
                if let Some(s) = item.as_str() {
                    let fptn_nodes = parse_fptn_token_nodes(s);
                    if !fptn_nodes.is_empty() {
                        str_nodes.extend(fptn_nodes);
                    } else if let Some(n) = parse_proxy_uri(s, idx) {
                        str_nodes.push(n);
                    }
                }
            }
            str_nodes
        }
        Value::Object(m) => {
            let obs = m.get("outbounds").and_then(Value::as_array);
            let eps = m.get("endpoints").and_then(Value::as_array);
            if obs.is_some() || eps.is_some() {
                let sb_nodes = normalize_singbox_json_outbounds_from_iter(
                    obs.into_iter().flatten().chain(eps.into_iter().flatten()),
                );
                if !sb_nodes.is_empty() {
                    return Some(sb_nodes);
                }
            }
            if let Some(servers) = m.get("servers").and_then(Value::as_array) {
                let mut sip_nodes = Vec::new();
                let mut taken_tags = HashSet::new();
                for (idx, srv) in servers.iter().enumerate() {
                    if let Some(obj) = srv.as_object()
                        && let Some(mut node) = parse_sip008_server_object(obj, idx)
                    {
                        assign_unique_node_tag(&mut node, &mut taken_tags);
                        sip_nodes.push(node);
                    }
                }
                if !sip_nodes.is_empty() {
                    return Some(sip_nodes);
                }
            }
            // Single Outline / Shadowsocks server JSON object
            if !m.contains_key("type")
                && !m.contains_key("protocol")
                && m.contains_key("server")
                && m.contains_key("method")
                && let Some(node) = parse_sip008_server_object(m, 0)
            {
                return Some(vec![node]);
            }
            if (m.contains_key("containers")
                || m.contains_key("awg_config")
                || m.contains_key("wg_config"))
                && let Ok(raw_json) = serde_json::to_string(val)
                && let Ok(amz_nodes) = extract_amnezia_vpn_nodes_inner(&raw_json, 0, "amnezia", 0)
                && !amz_nodes.is_empty()
            {
                return Some(amz_nodes);
            }
            // Single sing-box outbound or Xray outbound object
            if let Some(proto) = m.get("protocol").and_then(Value::as_str)
                && !proto.trim().is_empty()
            {
                let wrapped = json!({ "outbounds": [val] });
                let xray_nodes = normalize_xray_json_configs(std::slice::from_ref(&wrapped));
                if !xray_nodes.is_empty() {
                    return Some(xray_nodes);
                }
            }
            if let Some(ty) = m.get("type").and_then(Value::as_str)
                && !ty.is_empty()
                && !["direct", "block", "dns", "selector"]
                    .iter()
                    .any(|known| ty.eq_ignore_ascii_case(known))
            {
                let sb_nodes = normalize_singbox_json_outbounds(std::slice::from_ref(val));
                if !sb_nodes.is_empty() {
                    return Some(sb_nodes);
                }
            }
            // Panel JSON envelope wrappers (`data`, `result`, `response`, `payload`, `subscription`, `proxies`, `links`, `nodes`, `configs`)
            for env_key in [
                "data",
                "result",
                "response",
                "payload",
                "configs",
                "nodes",
                "proxies",
                "items",
                "subscription",
                "links",
            ] {
                if let Some(inner_val) = m.get(env_key) {
                    match inner_val {
                        Value::Array(_) | Value::Object(_) => {
                            if let Some(sub_nodes) =
                                parse_json_subscription_value(inner_val, depth + 1)
                                && !sub_nodes.is_empty()
                            {
                                return Some(sub_nodes);
                            }
                        }
                        Value::String(s) => {
                            let decoded_nodes =
                                crate::core_mgr::CoreManager::parse_subscription_payload(s);
                            if !decoded_nodes.is_empty() {
                                return Some(decoded_nodes);
                            }
                        }
                        _ => {}
                    }
                }
            }
            return None;
        }
        Value::Array(arr) => normalize_singbox_json_outbounds(arr),
        _ => return None,
    };
    if nodes.is_empty() { None } else { Some(nodes) }
}

/// Parse an Xray JSON or sing-box/tachyon-core JSON subscription payload into `ParsedProxyNode` items.
pub fn parse_json_subscription_payload(decoded: &str) -> Option<Vec<ParsedProxyNode>> {
    let trimmed = decoded.trim_start_matches('\u{feff}').trim();
    if !trimmed.starts_with('{') && !trimmed.starts_with('[') {
        return None;
    }
    let val: Value = serde_json::from_str(trimmed).ok()?;
    parse_json_subscription_value(&val, 0)
}

fn strip_yaml_trailing_comment(raw: &str) -> &str {
    let trimmed = raw.trim();
    let mut in_single = false;
    let mut in_double = false;
    let mut escape = false;
    let mut prev_ws = false;
    for (idx, ch) in trimmed.char_indices() {
        if escape {
            escape = false;
            prev_ws = false;
            continue;
        }
        if in_double && ch == '\\' {
            escape = true;
            prev_ws = false;
            continue;
        }
        if ch == '"' && !in_single {
            in_double = !in_double;
            prev_ws = false;
            continue;
        }
        if ch == '\'' && !in_double {
            in_single = !in_single;
            prev_ws = false;
            continue;
        }
        if !in_single && !in_double && ch == '#' && prev_ws {
            return trimmed[..idx].trim();
        }
        prev_ws = ch.is_whitespace();
    }
    trimmed
}

fn strip_yaml_scalar(raw: &str) -> String {
    let s = raw.trim();
    if s.len() >= 2 && s.starts_with('"') && s.ends_with('"') {
        let inner = &s[1..s.len() - 1];
        let mut out = String::with_capacity(inner.len());
        let mut chars = inner.chars();
        while let Some(c) = chars.next() {
            if c == '\\' {
                match chars.next() {
                    Some('"') => out.push('"'),
                    Some('\\') => out.push('\\'),
                    Some('n') => out.push('\n'),
                    Some('t') => out.push('\t'),
                    Some('r') => out.push('\r'),
                    Some(other) => {
                        out.push('\\');
                        out.push(other);
                    }
                    None => out.push('\\'),
                }
            } else {
                out.push(c);
            }
        }
        return out;
    }
    if s.len() >= 2 && s.starts_with('\'') && s.ends_with('\'') {
        return s[1..s.len() - 1].replace("''", "'");
    }
    let mut prev_ws = false;
    for (idx, ch) in s.char_indices() {
        if ch == '#' && prev_ws {
            return s[..idx].trim().to_string();
        }
        prev_ws = ch.is_whitespace();
    }
    s.to_string()
}

fn split_yaml_top_level(input: &str, sep: char) -> Vec<String> {
    let mut parts = Vec::new();
    let mut cur = String::new();
    let mut in_single = false;
    let mut in_double = false;
    let mut escape = false;
    let mut depth_bracket = 0usize;
    let mut depth_brace = 0usize;

    for ch in input.chars() {
        if escape {
            cur.push(ch);
            escape = false;
            continue;
        }
        if in_double && ch == '\\' {
            cur.push(ch);
            escape = true;
            continue;
        }
        if ch == '"' && !in_single {
            in_double = !in_double;
            cur.push(ch);
            continue;
        }
        if ch == '\'' && !in_double {
            in_single = !in_single;
            cur.push(ch);
            continue;
        }
        if !in_single && !in_double {
            match ch {
                '[' => depth_bracket += 1,
                ']' => depth_bracket = depth_bracket.saturating_sub(1),
                '{' => depth_brace += 1,
                '}' => depth_brace = depth_brace.saturating_sub(1),
                c if c == sep && depth_bracket == 0 && depth_brace == 0 => {
                    parts.push(std::mem::take(&mut cur));
                    continue;
                }
                _ => {}
            }
        }
        cur.push(ch);
    }
    if !cur.trim().is_empty() {
        parts.push(cur);
    }
    parts
}

fn parse_yaml_value_items(raw: &str) -> Vec<String> {
    let s = strip_yaml_scalar(raw);
    let trimmed = s.trim();
    if trimmed.len() >= 2 && trimmed.starts_with('[') && trimmed.ends_with(']') {
        let inner = &trimmed[1..trimmed.len() - 1];
        return split_yaml_top_level(inner, ',')
            .into_iter()
            .map(|item| strip_yaml_scalar(&item))
            .filter(|item| !item.is_empty())
            .collect();
    }
    if trimmed.is_empty() {
        Vec::new()
    } else {
        vec![trimmed.to_string()]
    }
}

fn clash_first_scalar_ref<'a>(fields: &'a HashMap<String, Vec<String>>, keys: &[&str]) -> &'a str {
    for k in keys {
        if let Some(vals) = fields.get(*k)
            && let Some(first) = vals.iter().find(|v| !v.trim().is_empty())
        {
            return first.trim();
        }
    }
    ""
}

fn clash_first_scalar(fields: &HashMap<String, Vec<String>>, keys: &[&str]) -> String {
    clash_first_scalar_ref(fields, keys).to_string()
}

fn normalize_clash_mieru_proxy(fields: &HashMap<String, Vec<String>>) -> Option<ParsedProxyNode> {
    let ptype = clash_first_scalar_ref(fields, &["type"]);
    if !ptype.eq_ignore_ascii_case("mieru") {
        return None;
    }
    let host = clash_first_scalar(fields, &["server", "host"]);
    let username = clash_first_scalar(fields, &["username", "user"]);
    let password = clash_first_scalar(fields, &["password", "pass"]);
    if host.is_empty() || username.is_empty() || password.is_empty() {
        return None;
    }

    let auth_port = clash_first_scalar_ref(fields, &["port", "server_port"])
        .parse::<u16>()
        .ok()
        .filter(|&p| p >= 1);

    let mut query_specs: Vec<String> = Vec::new();
    let mut seen_specs: HashSet<String> = HashSet::new();
    let mut has_explicit_range = false;
    for key in ["port-range", "ports", "server_ports", "server-ports"] {
        if let Some(vals) = fields.get(key) {
            for raw_val in vals {
                if !append_mieru_port_specs(
                    raw_val,
                    &mut query_specs,
                    &mut seen_specs,
                    &mut has_explicit_range,
                    true,
                ) {
                    return None;
                }
            }
        }
    }
    if query_specs.is_empty() && auth_port.is_none() {
        return None;
    }

    let transport = clash_first_scalar_ref(fields, &["protocol", "transport", "network"]);
    let multiplexing = clash_first_scalar_ref(fields, &["multiplexing", "mux"]);
    let traffic_pattern = clash_first_scalar_ref(fields, &["traffic-pattern", "traffic_pattern"]);
    let handshake_mode = clash_first_scalar_ref(fields, &["handshake-mode", "handshake_mode"]);
    let tag_override = clash_first_scalar_ref(fields, &["name", "tag"]);

    build_mieru_parsed_node(
        "",
        "mierus",
        host,
        auth_port,
        query_specs,
        has_explicit_range,
        username,
        password,
        (!transport.is_empty()).then_some(transport),
        (!multiplexing.is_empty()).then_some(multiplexing),
        (!traffic_pattern.is_empty()).then_some(traffic_pattern),
        (!handshake_mode.is_empty()).then_some(handshake_mode),
        tag_override,
        None,
    )
}

fn split_yaml_kv(line: &str) -> Option<(String, String)> {
    let (raw_k, raw_v) = line.split_once(':')?;
    let key = strip_yaml_scalar(raw_k).trim().to_ascii_lowercase();
    if key.is_empty() {
        return None;
    }
    Some((key, raw_v.trim().to_string()))
}

fn clash_bool(fields: &HashMap<String, Vec<String>>, keys: &[&str]) -> Option<bool> {
    let val = clash_first_scalar_ref(fields, keys);
    if val.is_empty() {
        return None;
    }
    if ["true", "1", "yes", "on"]
        .iter()
        .any(|known| val.eq_ignore_ascii_case(known))
    {
        Some(true)
    } else if ["false", "0", "no", "off"]
        .iter()
        .any(|known| val.eq_ignore_ascii_case(known))
    {
        Some(false)
    } else {
        None
    }
}

fn build_clash_tls(
    fields: &HashMap<String, Vec<String>>,
    default_host: &str,
    default_tls: bool,
) -> Option<Value> {
    let tls_on = clash_bool(fields, &["tls"]).unwrap_or(default_tls);
    let pbk = clash_first_scalar(
        fields,
        &["reality-opts.public-key", "reality-opts.pbk", "public-key"],
    );
    let sid = clash_first_scalar(
        fields,
        &["reality-opts.short-id", "reality-opts.sid", "short-id"],
    );
    if !tls_on && pbk.is_empty() {
        return None;
    }
    let explicit_sni = clash_first_scalar(fields, &["servername", "sni", "peer"]);
    let sni = if !explicit_sni.is_empty() {
        Some(explicit_sni)
    } else if pbk.is_empty() && !default_host.trim().is_empty() {
        Some(default_host.trim().to_string())
    } else {
        None
    };
    let fp = {
        let v = normalize_utls_fingerprint(&clash_first_scalar(
            fields,
            &["client-fingerprint", "fingerprint", "fp"],
        ));
        if v.is_empty() {
            "chrome".to_string()
        } else {
            v
        }
    };
    let mut tls = Map::new();
    tls.insert("enabled".into(), json!(true));
    if let Some(sni_val) = sni {
        tls.insert("server_name".into(), json!(sni_val));
    }
    tls.insert("utls".into(), json!({ "enabled": true, "fingerprint": fp }));
    if clash_bool(fields, &["skip-cert-verify", "insecure"]).unwrap_or(false) {
        tls.insert("insecure".into(), json!(true));
    }
    if let Some(alpn) = fields.get("alpn").filter(|v| !v.is_empty()) {
        tls.insert("alpn".into(), json!(alpn));
    }
    if !pbk.is_empty() {
        let mut r_obj = Map::new();
        r_obj.insert("enabled".into(), json!(true));
        r_obj.insert("public_key".into(), json!(pbk));
        r_obj.insert("short_id".into(), json!(sid));
        if let Some(mlkem) = clash_bool(
            fields,
            &[
                "reality-opts.support-x25519mlkem768",
                "reality-opts.support_x25519mlkem768",
                "reality-opts.supportx25519mlkem768",
                "support-x25519mlkem768",
                "support_x25519mlkem768",
            ],
        ) {
            r_obj.insert("support_x25519mlkem768".into(), json!(mlkem));
        } else if !clash_first_scalar(
            fields,
            &[
                "reality-opts.mldsa65verify",
                "reality-opts.mldsa65-verify",
                "reality-opts.pqv",
                "pqv",
            ],
        )
        .is_empty()
        {
            r_obj.insert("support_x25519mlkem768".into(), json!(true));
        }
        tls.insert("reality".into(), Value::Object(r_obj));
    }
    Some(Value::Object(tls))
}

fn build_clash_transport(fields: &HashMap<String, Vec<String>>) -> Option<Value> {
    let net = clash_first_scalar(fields, &["network", "transport"]);
    match net.as_str() {
        n if n.eq_ignore_ascii_case("ws") => {
            let path = {
                let p = clash_first_scalar(fields, &["ws-opts.path", "path"]);
                if p.is_empty() { "/".to_string() } else { p }
            };
            let host =
                clash_first_scalar(fields, &["ws-opts.headers.host", "ws-opts.host", "host"]);
            let mut tr = Map::new();
            tr.insert("type".into(), json!("ws"));
            tr.insert("path".into(), json!(path));
            if !host.is_empty() {
                tr.insert("headers".into(), json!({ "Host": host }));
            }
            Some(Value::Object(tr))
        }
        n if n.eq_ignore_ascii_case("grpc") => {
            let svc = clash_first_scalar(
                fields,
                &[
                    "grpc-opts.grpc-service-name",
                    "grpc-opts.service-name",
                    "grpc-service-name",
                    "servicename",
                ],
            );
            Some(json!({
                "type": "grpc",
                "service_name": svc
            }))
        }
        n if n.eq_ignore_ascii_case("h2") || n.eq_ignore_ascii_case("http") => {
            let path = {
                let p = clash_first_scalar(fields, &["h2-opts.path", "http-opts.path", "path"]);
                if p.is_empty() { "/".to_string() } else { p }
            };
            let mut tr = Map::new();
            tr.insert("type".into(), json!("http"));
            tr.insert("path".into(), json!(path));
            if let Some(hosts) = fields
                .get("h2-opts.host")
                .or_else(|| fields.get("http-opts.headers.host"))
                .filter(|v| !v.is_empty())
            {
                tr.insert("host".into(), json!(hosts));
            }
            Some(Value::Object(tr))
        }
        n if n.eq_ignore_ascii_case("httpupgrade") => {
            let path = {
                let p =
                    clash_first_scalar(fields, &["httpupgrade-opts.path", "ws-opts.path", "path"]);
                if p.is_empty() { "/".to_string() } else { p }
            };
            let host = clash_first_scalar(
                fields,
                &[
                    "httpupgrade-opts.host",
                    "httpupgrade-opts.headers.host",
                    "ws-opts.headers.host",
                    "host",
                ],
            );
            let mut tr = Map::new();
            tr.insert("type".into(), json!("httpupgrade"));
            tr.insert("path".into(), json!(path));
            if !host.is_empty() {
                tr.insert("host".into(), json!(host));
            }
            Some(Value::Object(tr))
        }
        n if n.eq_ignore_ascii_case("xhttp") || n.eq_ignore_ascii_case("splithttp") => {
            let mut primary = Map::new();
            let path = clash_first_scalar(fields, &["xhttp-opts.path", "path"]);
            primary.insert(
                "path".into(),
                json!(if path.is_empty() { "/" } else { path.as_str() }),
            );
            let mode = clash_first_scalar(fields, &["xhttp-opts.mode", "mode"]);
            if !mode.is_empty() {
                primary.insert("mode".into(), json!(mode));
            }
            let host = clash_first_scalar(fields, &["xhttp-opts.host", "host"]);
            if !host.is_empty() {
                primary.insert("host".into(), json!(host));
            }
            let pad = clash_first_scalar(
                fields,
                &[
                    "xhttp-opts.x-padding-bytes",
                    "xhttp-opts.xpaddingbytes",
                    "x-padding-bytes",
                    "xpaddingbytes",
                    "x_padding_bytes",
                ],
            );
            if !pad.is_empty() {
                primary.insert("xPaddingBytes".into(), json!(pad));
            }
            let no_grpc = clash_first_scalar(
                fields,
                &[
                    "xhttp-opts.no-grpc-header",
                    "xhttp-opts.nogrpcheader",
                    "nogrpcheader",
                    "no_grpc_header",
                ],
            );
            if !no_grpc.is_empty() {
                primary.insert("noGRPCHeader".into(), json!(no_grpc));
            }
            let extra_str = clash_first_scalar(fields, &["xhttp-opts.extra", "extra"]);
            let extra_raw = (!extra_str.is_empty()).then_some(Value::String(extra_str));
            Some(build_xhttp_transport(&primary, extra_raw.as_ref(), None))
        }
        _ => None,
    }
}

fn normalize_clash_proxy(
    fields: &HashMap<String, Vec<String>>,
    idx: usize,
) -> Option<ParsedProxyNode> {
    let ptype = clash_first_scalar(fields, &["type"]).to_ascii_lowercase();
    if ptype == "mieru" {
        return normalize_clash_mieru_proxy(fields);
    }
    let host = clash_first_scalar(fields, &["server", "host"]);
    let port = clash_first_scalar(fields, &["port", "server_port"])
        .parse::<u16>()
        .ok()
        .filter(|&p| p >= 1)?;
    if host.is_empty() {
        return None;
    }
    let raw_tag = clash_first_scalar(fields, &["name", "tag"]);
    let tag = if raw_tag.is_empty() {
        format!("{ptype}-{host}:{port}-{idx}")
    } else {
        raw_tag
    };
    let country = detect_country_code(&tag);

    let (protocol, outbound_json) = match ptype.as_str() {
        "vless" => {
            let uuid = clash_first_scalar(fields, &["uuid"]);
            if uuid.is_empty() {
                return None;
            }
            let mut obj = Map::new();
            obj.insert("type".into(), json!("vless"));
            obj.insert("tag".into(), json!(tag));
            obj.insert("server".into(), json!(host));
            obj.insert("server_port".into(), json!(port));
            obj.insert("uuid".into(), json!(uuid));
            let flow = clash_first_scalar(fields, &["flow"]);
            if !flow.is_empty() {
                obj.insert("flow".into(), json!(flow));
            }
            let enc = clash_first_scalar(fields, &["encryption"]);
            if !enc.is_empty() && enc != "none" {
                obj.insert("encryption".into(), json!(enc));
            }
            if let Some(tls) = build_clash_tls(fields, &host, false) {
                obj.insert("tls".into(), tls);
            }
            if let Some(tr) = build_clash_transport(fields) {
                obj.insert("transport".into(), tr);
            }
            ("vless".to_string(), Value::Object(obj))
        }
        "vmess" => {
            let uuid = clash_first_scalar(fields, &["uuid"]);
            if uuid.is_empty() {
                return None;
            }
            let mut obj = Map::new();
            obj.insert("type".into(), json!("vmess"));
            obj.insert("tag".into(), json!(tag));
            obj.insert("server".into(), json!(host));
            obj.insert("server_port".into(), json!(port));
            obj.insert("uuid".into(), json!(uuid));
            let cipher = clash_first_scalar(fields, &["cipher", "security"]);
            obj.insert(
                "security".into(),
                json!(if cipher.is_empty() { "auto" } else { &cipher }),
            );
            if let Some(aid) = clash_first_scalar(fields, &["alterid", "alter_id"])
                .parse::<u64>()
                .ok()
                .filter(|&a| a > 0)
            {
                obj.insert("alter_id".into(), json!(aid));
            }
            if let Some(tls) = build_clash_tls(fields, &host, false) {
                obj.insert("tls".into(), tls);
            }
            if let Some(tr) = build_clash_transport(fields) {
                obj.insert("transport".into(), tr);
            }
            ("vmess".to_string(), Value::Object(obj))
        }
        "trojan" => {
            let password = clash_first_scalar(fields, &["password"]);
            if password.is_empty() {
                return None;
            }
            let mut obj = Map::new();
            obj.insert("type".into(), json!("trojan"));
            obj.insert("tag".into(), json!(tag));
            obj.insert("server".into(), json!(host));
            obj.insert("server_port".into(), json!(port));
            obj.insert("password".into(), json!(password));
            if let Some(tls) = build_clash_tls(fields, &host, true) {
                obj.insert("tls".into(), tls);
            }
            if let Some(tr) = build_clash_transport(fields) {
                obj.insert("transport".into(), tr);
            }
            ("trojan".to_string(), Value::Object(obj))
        }
        "ss" | "shadowsocks" => {
            let method = clash_first_scalar(fields, &["cipher", "method"]);
            let password = clash_first_scalar(fields, &["password"]);
            if method.is_empty() {
                return None;
            }
            let mut obj = Map::new();
            obj.insert("type".into(), json!("shadowsocks"));
            obj.insert("tag".into(), json!(tag));
            obj.insert("server".into(), json!(host));
            obj.insert("server_port".into(), json!(port));
            obj.insert("method".into(), json!(method));
            obj.insert("password".into(), json!(password));
            let plugin = clash_first_scalar(fields, &["plugin"]);
            if !plugin.is_empty() {
                obj.insert("plugin".into(), json!(plugin));
            }
            ("ss".to_string(), Value::Object(obj))
        }
        "hysteria2" | "hy2" => {
            let password = clash_first_scalar(fields, &["password", "auth"]);
            let mut obj = Map::new();
            obj.insert("type".into(), json!("hysteria2"));
            obj.insert("tag".into(), json!(tag));
            obj.insert("server".into(), json!(host));
            obj.insert("server_port".into(), json!(port));
            obj.insert("password".into(), json!(password));
            let mut tls = build_clash_tls(fields, &host, true)
                .and_then(|v| v.as_object().cloned())
                .unwrap_or_default();
            tls.remove("utls");
            if !tls.contains_key("alpn") {
                tls.insert("alpn".into(), json!(["h3"]));
            }
            obj.insert("tls".into(), Value::Object(tls));
            let obfs = clash_first_scalar(fields, &["obfs"]);
            if !obfs.is_empty() && obfs != "none" {
                obj.insert(
                    "obfs".into(),
                    json!({
                        "type": obfs,
                        "password": clash_first_scalar(fields, &["obfs-password"])
                    }),
                );
            }
            ("hysteria2".to_string(), Value::Object(obj))
        }
        "tuic" => {
            let uuid = clash_first_scalar(fields, &["uuid"]);
            let password = clash_first_scalar(fields, &["password"]);
            let mut obj = Map::new();
            obj.insert("type".into(), json!("tuic"));
            obj.insert("tag".into(), json!(tag));
            obj.insert("server".into(), json!(host));
            obj.insert("server_port".into(), json!(port));
            obj.insert("uuid".into(), json!(uuid));
            obj.insert("password".into(), json!(password));
            let cc = clash_first_scalar(fields, &["congestion-controller", "congestion_control"]);
            obj.insert(
                "congestion_control".into(),
                json!(if cc.is_empty() { "bbr" } else { &cc }),
            );
            let udp_mode = clash_first_scalar(fields, &["udp-relay-mode", "udp_relay_mode"]);
            if !udp_mode.is_empty() {
                obj.insert("udp_relay_mode".into(), json!(udp_mode));
            }
            let mut tls = build_clash_tls(fields, &host, true)
                .and_then(|v| v.as_object().cloned())
                .unwrap_or_default();
            tls.remove("utls");
            if !tls.contains_key("alpn") {
                tls.insert("alpn".into(), json!(["h3"]));
            }
            obj.insert("tls".into(), Value::Object(tls));
            ("tuic".to_string(), Value::Object(obj))
        }
        "wireguard" | "wg" | "awg" | "amneziawg" => {
            let priv_key = clash_first_scalar(fields, &["private-key", "private_key"]);
            let pub_key = clash_first_scalar(fields, &["public-key", "public_key"]);
            if priv_key.is_empty() || pub_key.is_empty() {
                return None;
            }
            let mut obj = Map::new();
            obj.insert("type".into(), json!("wireguard"));
            obj.insert("tag".into(), json!(tag));
            obj.insert("server".into(), json!(host));
            obj.insert("server_port".into(), json!(port));
            obj.insert("private_key".into(), json!(priv_key));
            obj.insert("peer_public_key".into(), json!(pub_key));
            let psk = clash_first_scalar(fields, &["pre-shared-key", "preshared-key", "psk"]);
            if !psk.is_empty() {
                obj.insert("pre_shared_key".into(), json!(psk));
            }
            let mut addrs = Vec::new();
            let ip4 = clash_first_scalar(fields, &["ip"]);
            if !ip4.is_empty() {
                addrs.push(if ip4.contains('/') {
                    ip4
                } else {
                    format!("{ip4}/32")
                });
            }
            let ip6 = clash_first_scalar(fields, &["ipv6"]);
            if !ip6.is_empty() {
                addrs.push(if ip6.contains('/') {
                    ip6
                } else {
                    format!("{ip6}/128")
                });
            }
            if addrs.is_empty() {
                addrs.push("10.0.0.2/32".to_string());
            }
            obj.insert("local_address".into(), json!(addrs));
            if let Some(mtu) = clash_first_scalar(fields, &["mtu"])
                .parse::<u16>()
                .ok()
                .filter(|&m| m >= 576)
            {
                obj.insert("mtu".into(), json!(mtu));
            }
            if let Some(res_vals) = fields.get("reserved") {
                let bytes: Vec<u8> = res_vals
                    .iter()
                    .filter_map(|v| v.trim().parse::<u8>().ok())
                    .collect();
                if !bytes.is_empty() {
                    obj.insert("reserved".into(), json!(bytes));
                }
            }
            for awg_num_key in ["jc", "jmin", "jmax", "s1", "s2", "s3", "s4"] {
                let raw = clash_first_scalar(
                    fields,
                    &[awg_num_key, &format!("amnezia-wg-option.{awg_num_key}")],
                );
                if let Ok(v) = raw.parse::<i64>()
                    && v > 0
                {
                    obj.insert(awg_num_key.into(), json!(v));
                }
            }
            for h_key in ["h1", "h2", "h3", "h4"] {
                let raw =
                    clash_first_scalar(fields, &[h_key, &format!("amnezia-wg-option.{h_key}")]);
                if !raw.is_empty()
                    && raw != "0"
                    && let Some(v) = parse_awg_h_value(&raw)
                {
                    obj.insert(h_key.into(), v);
                }
            }
            for cps_key in ["i1", "i2", "i3", "i4", "i5", "j1", "j2", "j3"] {
                let raw =
                    clash_first_scalar(fields, &[cps_key, &format!("amnezia-wg-option.{cps_key}")]);
                if let Some(norm) = normalize_awg_tag_chain(&raw) {
                    obj.insert(cps_key.into(), json!(norm));
                }
            }
            ("wireguard".to_string(), Value::Object(obj))
        }
        "anytls" => {
            let password = clash_first_scalar(fields, &["password"]);
            let mut obj = Map::new();
            obj.insert("type".into(), json!("anytls"));
            obj.insert("tag".into(), json!(tag));
            obj.insert("server".into(), json!(host));
            obj.insert("server_port".into(), json!(port));
            obj.insert("password".into(), json!(password));
            if let Some(tls) = build_clash_tls(fields, &host, true) {
                obj.insert("tls".into(), tls);
            }
            ("anytls".to_string(), Value::Object(obj))
        }
        "hysteria" | "hy" => {
            let auth = clash_first_scalar(fields, &["auth-str", "auth_str", "auth", "password"]);
            let mut obj = Map::new();
            obj.insert("type".into(), json!("hysteria"));
            obj.insert("tag".into(), json!(tag));
            obj.insert("server".into(), json!(host));
            obj.insert("server_port".into(), json!(port));
            if !auth.is_empty() {
                obj.insert("auth_str".into(), json!(auth));
            }
            let obfs = clash_first_scalar(fields, &["obfs", "obfs-str"]);
            if !obfs.is_empty() && obfs != "none" {
                obj.insert("obfs".into(), json!(obfs));
            }
            let up = clash_first_scalar(fields, &["up", "up-mbps", "up_mbps"])
                .trim_end_matches(|c: char| !c.is_ascii_digit())
                .parse::<u64>()
                .ok()
                .filter(|&n| n > 0)
                .unwrap_or(100);
            let down = clash_first_scalar(fields, &["down", "down-mbps", "down_mbps"])
                .trim_end_matches(|c: char| !c.is_ascii_digit())
                .parse::<u64>()
                .ok()
                .filter(|&n| n > 0)
                .unwrap_or(100);
            obj.insert("up_mbps".into(), json!(up));
            obj.insert("down_mbps".into(), json!(down));
            if let Some(tls) = build_clash_tls(fields, &host, true) {
                obj.insert("tls".into(), tls);
            }
            ("hysteria".to_string(), Value::Object(obj))
        }
        "snell" => {
            let psk = clash_first_scalar(fields, &["psk", "password"]);
            if psk.is_empty() {
                return None;
            }
            let raw_version = clash_first_scalar(fields, &["version"]);
            let version = if raw_version.is_empty() {
                5
            } else {
                raw_version
                    .parse::<u64>()
                    .ok()
                    .filter(|v| (4..=6).contains(v))?
            };
            let mut obj = Map::new();
            obj.insert("type".into(), json!("snell"));
            obj.insert("tag".into(), json!(tag));
            obj.insert("server".into(), json!(host));
            obj.insert("server_port".into(), json!(port));
            obj.insert("psk".into(), json!(psk));
            obj.insert("version".into(), json!(version));
            let obfs_mode = clash_first_scalar(fields, &["obfs-opts.mode", "obfs"]);
            if version != 6 {
                let normalized_mode = if obfs_mode.eq_ignore_ascii_case("http") {
                    Some("http")
                } else if obfs_mode.eq_ignore_ascii_case("tls") {
                    Some("tls")
                } else {
                    None
                };
                if let Some(mode) = normalized_mode {
                    let mut om = Map::new();
                    om.insert("mode".into(), json!(mode));
                    let oh = clash_first_scalar(fields, &["obfs-opts.host", "host"]);
                    if !oh.is_empty() {
                        om.insert("host".into(), json!(oh));
                    }
                    obj.insert("obfs".into(), Value::Object(om));
                }
            }
            ("snell".to_string(), Value::Object(obj))
        }
        "ssh" => {
            let mut obj = Map::new();
            obj.insert("type".into(), json!("ssh"));
            obj.insert("tag".into(), json!(tag));
            obj.insert("server".into(), json!(host));
            obj.insert("server_port".into(), json!(port));
            let u = clash_first_scalar(fields, &["username", "user"]);
            let p = clash_first_scalar(fields, &["password", "pass"]);
            if !u.is_empty() {
                obj.insert("user".into(), json!(u));
            }
            if !p.is_empty() {
                obj.insert("password".into(), json!(p));
            }
            let pk = clash_first_scalar(fields, &["private-key", "private_key"]);
            if !pk.is_empty() {
                obj.insert("private_key".into(), json!(pk));
            }
            ("ssh".to_string(), Value::Object(obj))
        }
        "naive" => {
            let mut obj = Map::new();
            obj.insert("type".into(), json!("naive"));
            obj.insert("tag".into(), json!(tag));
            obj.insert("server".into(), json!(host));
            obj.insert("server_port".into(), json!(port));
            let u = clash_first_scalar(fields, &["username", "user"]);
            let p = clash_first_scalar(fields, &["password", "pass"]);
            if !u.is_empty() {
                obj.insert("username".into(), json!(u));
            }
            if !p.is_empty() {
                obj.insert("password".into(), json!(p));
            }
            if let Some(tls) = build_clash_tls(fields, &host, true) {
                obj.insert("tls".into(), tls);
            }
            ("naive".to_string(), Value::Object(obj))
        }
        "socks5" | "socks" | "http" | "https" | "trusttunnel" | "openconnect" | "anyconnect" => {
            let mut obj = Map::new();
            let mapped = match ptype.as_str() {
                "http" | "https" => "http",
                "trusttunnel" => "trusttunnel",
                "openconnect" | "anyconnect" => "openconnect",
                _ => "socks",
            };
            obj.insert("type".into(), json!(mapped));
            obj.insert("tag".into(), json!(tag));
            obj.insert("server".into(), json!(host));
            obj.insert("server_port".into(), json!(port));
            let u = clash_first_scalar(fields, &["username", "user"]);
            let p = clash_first_scalar(fields, &["password", "pass"]);
            if !u.is_empty() {
                obj.insert("username".into(), json!(u));
                if !p.is_empty() {
                    obj.insert("password".into(), json!(p));
                }
            } else if !p.is_empty() {
                obj.insert("password".into(), json!(p));
            }
            if mapped == "openconnect" {
                let flavor = clash_first_scalar(fields, &["flavor"]);
                obj.insert(
                    "flavor".into(),
                    json!(if flavor.is_empty() {
                        "anyconnect"
                    } else {
                        flavor.as_str()
                    }),
                );
                let cookie = clash_first_scalar(fields, &["cookie"]);
                if !cookie.is_empty() {
                    obj.insert("cookie".into(), json!(cookie));
                }
            }
            let force_tls = matches!(
                ptype.as_str(),
                "https" | "trusttunnel" | "openconnect" | "anyconnect"
            );
            if let Some(tls) = build_clash_tls(fields, &host, force_tls) {
                obj.insert("tls".into(), tls);
            }
            (mapped.to_string(), Value::Object(obj))
        }
        "shadow-tls" | "shadowtls" => {
            let pw = clash_first_scalar(fields, &["password"]);
            if pw.is_empty() {
                return None;
            }
            let ver = clash_first_scalar(fields, &["version"])
                .parse::<u64>()
                .ok()
                .unwrap_or(3);
            let mut obj = Map::new();
            obj.insert("type".into(), json!("shadowtls"));
            obj.insert("tag".into(), json!(tag));
            obj.insert("server".into(), json!(host));
            obj.insert("server_port".into(), json!(port));
            obj.insert("version".into(), json!(ver));
            obj.insert("password".into(), json!(pw));
            if let Some(tls) = build_clash_tls(fields, &host, true) {
                obj.insert("tls".into(), tls);
            }
            ("shadowtls".to_string(), Value::Object(obj))
        }
        "mieru" => {
            let username = clash_first_scalar(fields, &["username", "user"]);
            let password = clash_first_scalar(fields, &["password", "pass"]);
            if username.is_empty() || password.is_empty() {
                return None;
            }
            let tr = clash_first_scalar(fields, &["transport"]);
            let mut obj = Map::new();
            obj.insert("type".into(), json!("mieru"));
            obj.insert("tag".into(), json!(tag));
            obj.insert("server".into(), json!(host));
            obj.insert("server_port".into(), json!(port));
            obj.insert("username".into(), json!(username));
            obj.insert("password".into(), json!(password));
            obj.insert(
                "transport".into(),
                json!(if tr.is_empty() { "TCP" } else { tr.as_str() }),
            );
            let mux = clash_first_scalar(fields, &["multiplexing"]);
            if !mux.is_empty() {
                obj.insert("multiplexing".into(), json!(mux));
            }
            ("mieru".to_string(), Value::Object(obj))
        }
        "tg" | "mtproto" | "telegram" => {
            let secret = clash_first_scalar(fields, &["secret"]);
            if secret.is_empty() {
                return None;
            }
            let mut obj = Map::new();
            obj.insert("type".into(), json!("mtproto"));
            obj.insert("tag".into(), json!(tag));
            obj.insert("server".into(), json!(host));
            obj.insert("server_port".into(), json!(port));
            obj.insert("secret".into(), json!(secret));
            ("mtproto".to_string(), Value::Object(obj))
        }
        "tewfai" => {
            let uuid = clash_first_scalar(fields, &["uuid"]);
            if uuid.is_empty() {
                return None;
            }
            let mut obj = Map::new();
            obj.insert("type".into(), json!("tewfai"));
            obj.insert("tag".into(), json!(tag));
            obj.insert("server".into(), json!(host));
            obj.insert("server_port".into(), json!(port));
            obj.insert("uuid".into(), json!(uuid));
            let pw = clash_first_scalar(fields, &["password", "pass"]);
            if !pw.is_empty() {
                obj.insert("password".into(), json!(pw));
            }
            if let Some(tls) = build_clash_tls(fields, &host, true) {
                obj.insert("tls".into(), tls);
            }
            ("tewfai".to_string(), Value::Object(obj))
        }
        "masque" => {
            let mut obj = Map::new();
            obj.insert("type".into(), json!("masque"));
            obj.insert("tag".into(), json!(tag));
            obj.insert("server".into(), json!(host));
            obj.insert("server_port".into(), json!(port));
            for (k_src, k_dst) in [
                ("profile", "profile"),
                ("vhttp", "vhttp"),
                ("private-key", "private_key"),
                ("private_key", "private_key"),
                ("public-key", "public_key"),
                ("public_key", "public_key"),
                ("ip", "ip"),
                ("ipv6", "ipv6"),
            ] {
                let v = clash_first_scalar(fields, &[k_src]);
                if !v.is_empty() {
                    obj.insert(k_dst.into(), json!(v));
                }
            }
            if let Some(tls) = build_clash_tls(fields, &host, true) {
                obj.insert("tls".into(), tls);
            }
            ("masque".to_string(), Value::Object(obj))
        }
        "sudoku" => {
            let key = clash_first_scalar(fields, &["key", "uuid", "password"]);
            if key.is_empty() {
                return None;
            }
            let mut obj = Map::new();
            obj.insert("type".into(), json!("sudoku"));
            obj.insert("tag".into(), json!(tag));
            obj.insert("server".into(), json!(host));
            obj.insert("server_port".into(), json!(port));
            obj.insert("key".into(), json!(key));
            let tt = clash_first_scalar(fields, &["table-type", "table_type"]);
            if !tt.is_empty() {
                obj.insert("table_type".into(), json!(tt));
            }
            ("sudoku".to_string(), Value::Object(obj))
        }
        _ => return None,
    };

    Some(ParsedProxyNode {
        tag,
        protocol,
        server: host,
        server_port: port,
        country,
        raw_uri: String::new(),
        outbound_json,
    })
}

fn insert_clash_yaml_kv(
    fields: &mut HashMap<String, Vec<String>>,
    prefix: &str,
    key: &str,
    raw_val: &str,
) -> Option<String> {
    let full_key = if prefix.is_empty() {
        key.to_string()
    } else {
        format!("{prefix}.{key}")
    };
    let val_trim = raw_val.trim();
    if val_trim.starts_with('{') && val_trim.ends_with('}') {
        let inner = &val_trim[1..val_trim.len() - 1];
        for pair in split_yaml_top_level(inner, ',') {
            if let Some((ik, iv)) = split_yaml_kv(&pair) {
                insert_clash_yaml_kv(fields, &full_key, &ik, &iv);
            }
        }
        return None;
    }
    let items = parse_yaml_value_items(raw_val);
    if items.is_empty() {
        Some(full_key)
    } else {
        fields.insert(full_key, items);
        None
    }
}

fn is_clash_proxy_header(line: &str) -> bool {
    let Some((key, rest)) = line.split_once(':') else {
        return false;
    };
    ["proxies", "proxy"].iter().any(|known| {
        key.eq_ignore_ascii_case(known)
            && (rest.is_empty() || rest.starts_with(' ') || rest.starts_with('#'))
    })
}

pub(crate) fn parse_clash_yaml_subscription_payload(decoded: &str) -> Option<Vec<ParsedProxyNode>> {
    let text = decoded.trim_start_matches('\u{feff}');
    let mut in_proxies = false;
    let mut item_indent: Option<usize> = None;
    let mut base_key_indent: Option<usize> = None;
    let mut sub_map_stack: Vec<(usize, String)> = Vec::new();
    let mut pending_parent: Option<(usize, String)> = None;
    let mut current: Option<HashMap<String, Vec<String>>> = None;
    let mut current_list_key: Option<String> = None;
    let mut nodes: Vec<ParsedProxyNode> = Vec::new();
    let mut taken_tags: HashSet<String> = HashSet::new();

    for raw_line in text.lines() {
        let trimmed = raw_line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') || trimmed == "---" {
            continue;
        }
        let indent = raw_line
            .chars()
            .take_while(|c| *c == ' ' || *c == '\t')
            .count();

        if !in_proxies {
            if indent == 0 && is_clash_proxy_header(trimmed) {
                in_proxies = true;
            }
            continue;
        }

        if indent == 0 && !trimmed.starts_with('-') {
            break;
        }

        let is_dash = trimmed == "-" || trimmed.starts_with("- ");
        if is_dash && item_indent.is_none_or(|expected| indent == expected) {
            if let Some(fields) = current.take()
                && let Some(mut node) = normalize_clash_proxy(&fields, nodes.len())
            {
                assign_unique_node_tag(&mut node, &mut taken_tags);
                nodes.push(node);
            }
            item_indent = Some(indent);
            base_key_indent = None;
            sub_map_stack.clear();
            pending_parent = None;
            current_list_key = None;
            let mut fields: HashMap<String, Vec<String>> = HashMap::new();
            let dash_rest = trimmed.strip_prefix('-').unwrap_or("");
            let dash_ws = dash_rest.len() - dash_rest.trim_start().len();
            let key_indent = indent + 1 + dash_ws;
            let after_dash = strip_yaml_trailing_comment(dash_rest);
            if after_dash.starts_with('{') && after_dash.ends_with('}') {
                let inner = &after_dash[1..after_dash.len() - 1];
                for pair in split_yaml_top_level(inner, ',') {
                    if let Some((k, v)) = split_yaml_kv(&pair) {
                        insert_clash_yaml_kv(&mut fields, "", &k, &v);
                    }
                }
            } else if !after_dash.is_empty()
                && let Some((k, v)) = split_yaml_kv(after_dash)
                && let Some(list_k) = insert_clash_yaml_kv(&mut fields, "", &k, &v)
            {
                current_list_key = Some(list_k.clone());
                pending_parent = Some((key_indent, list_k));
            }
            current = Some(fields);
            continue;
        }

        let Some(fields) = current.as_mut() else {
            continue;
        };

        if is_dash {
            if let Some(list_key) = current_list_key.as_ref() {
                let val_str = trimmed.strip_prefix('-').unwrap_or("").trim();
                let item = strip_yaml_scalar(val_str);
                if !item.is_empty() {
                    fields.entry(list_key.clone()).or_default().push(item);
                }
            }
            continue;
        }

        let base_k = *base_key_indent.get_or_insert(indent);
        while sub_map_stack
            .last()
            .is_some_and(|(parent_ind, _)| indent <= *parent_ind)
        {
            sub_map_stack.pop();
        }
        if let Some((pend_ind, pend_name)) = pending_parent.take()
            && indent > pend_ind
        {
            sub_map_stack.push((pend_ind, pend_name));
        }
        if sub_map_stack.is_empty() && indent > base_k {
            continue;
        }

        let prefix = sub_map_stack.last().map(|(_, p)| p.as_str()).unwrap_or("");
        current_list_key = None;
        if let Some((k, v)) = split_yaml_kv(trimmed)
            && let Some(sub_k) = insert_clash_yaml_kv(fields, prefix, &k, &v)
        {
            current_list_key = Some(sub_k.clone());
            pending_parent = Some((indent, sub_k));
        }
    }

    if let Some(fields) = current.take()
        && let Some(mut node) = normalize_clash_proxy(&fields, nodes.len())
    {
        assign_unique_node_tag(&mut node, &mut taken_tags);
        nodes.push(node);
    }

    if nodes.is_empty() { None } else { Some(nodes) }
}

#[cfg(test)]
mod tests {
    #[test]
    fn singbox_outbounds_and_endpoints_keep_global_order_and_urltest_labels() {
        let payload = serde_json::json!({
            "outbounds": [
                {
                    "type": "urltest",
                    "tag": "🇳🇱 Netherlands",
                    "outbounds": ["wireguard-3"]
                },
                {
                    "type": "vless",
                    "server": "first.example",
                    "server_port": 443
                }
            ],
            "endpoints": [
                {
                    "type": "wireguard",
                    "peers": [{"address": "second.example", "port": 51820}]
                }
            ]
        })
        .to_string();

        let nodes = super::parse_json_subscription_payload(&payload)
            .expect("sing-box outbounds and endpoints");
        assert_eq!(nodes.len(), 3);
        assert_eq!(nodes[0].tag, "🇳🇱 Netherlands");
        assert_eq!(nodes[1].tag, "vless-2");
        assert_eq!(nodes[2].tag, "wireguard-3");
        assert_eq!(nodes[2].country, "NL");
        assert_eq!(nodes[2].server, "second.example");
        assert_eq!(nodes[2].server_port, 51820);
    }

    #[test]
    fn clash_yaml_parser_handles_bom_crlf_and_case_insensitive_headers() {
        let yaml = "\u{feff}Proxies:\n  - name: Example\n    type: VLESS\n    server: example.org\n    port: 443\n    uuid: 00000000-0000-0000-0000-000000000000\n    network: Ws\n    ws-opts:\n      path: /ws\n";
        let lf_nodes =
            super::parse_clash_yaml_subscription_payload(yaml).expect("LF Clash YAML should parse");
        let crlf = yaml.replace('\n', "\r\n");
        let crlf_nodes = super::parse_clash_yaml_subscription_payload(&crlf)
            .expect("CRLF Clash YAML should parse");

        assert_eq!(lf_nodes.len(), 1);
        assert_eq!(crlf_nodes.len(), 1);
        assert_eq!(lf_nodes[0].tag, "Example");
        assert_eq!(crlf_nodes[0].tag, "Example");
        assert_eq!(lf_nodes[0].protocol, "vless");
        assert_eq!(crlf_nodes[0].protocol, "vless");
        assert_eq!(crlf_nodes[0].outbound_json["transport"]["type"], "ws");
        assert_eq!(crlf_nodes[0].outbound_json["transport"]["path"], "/ws");
    }

    #[test]
    fn clash_first_scalar_ref_returns_first_nonempty_trimmed_alias() {
        let fields = std::collections::HashMap::from([
            (
                "primary".to_string(),
                vec!["  ".to_string(), " value ".to_string()],
            ),
            ("fallback".to_string(), vec!["other".to_string()]),
        ]);
        assert_eq!(
            super::clash_first_scalar_ref(&fields, &["primary", "fallback"]),
            "value"
        );
        assert_eq!(super::clash_first_scalar_ref(&fields, &["missing"]), "");
    }

    #[test]
    fn clash_boolean_and_snell_obfuscation_parsing_ignore_ascii_case() {
        let true_fields =
            std::collections::HashMap::from([("tls".to_string(), vec!["TrUe".to_string()])]);
        let false_fields =
            std::collections::HashMap::from([("tls".to_string(), vec!["OfF".to_string()])]);
        assert_eq!(super::clash_bool(&true_fields, &["tls"]), Some(true));
        assert_eq!(super::clash_bool(&false_fields, &["tls"]), Some(false));

        let snell_fields = std::collections::HashMap::from([
            ("type".to_string(), vec!["snell".to_string()]),
            ("server".to_string(), vec!["example.org".to_string()]),
            ("port".to_string(), vec!["443".to_string()]),
            ("psk".to_string(), vec!["test-secret".to_string()]),
            ("obfs".to_string(), vec!["HTTP".to_string()]),
        ]);
        let node = super::normalize_clash_proxy(&snell_fields, 0)
            .expect("Snell proxy with HTTP obfuscation");
        assert_eq!(node.outbound_json["obfs"]["mode"], "http");
    }

    #[test]
    fn singbox_reserved_types_are_skipped_case_insensitively() {
        let payload =
            r#"{"type":"DIRECT","tag":"direct","server":"example.org","server_port":443}"#;
        assert!(super::parse_json_subscription_payload(payload).is_none());
    }
}
