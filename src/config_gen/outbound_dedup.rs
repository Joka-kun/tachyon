use std::fmt::Write as _;

use serde_json::Value;

use crate::store::ParsedProxyNode;

fn push_field(output: &mut String, value: &str) {
    output.push('|');
    output.push_str(value);
}

fn push_ascii_lowercase(output: &mut String, value: &str) {
    for ch in value.chars() {
        output.push(if ch.is_ascii() {
            ch.to_ascii_lowercase()
        } else {
            ch
        });
    }
}

fn push_ascii_lowercase_field(output: &mut String, value: &str) {
    output.push('|');
    push_ascii_lowercase(output, value);
}

fn push_bool_field(output: &mut String, value: bool) {
    output.push('|');
    output.push_str(if value { "true" } else { "false" });
}

fn push_compact_value(output: &mut String, value: Option<&Value>) {
    match value {
        None | Some(Value::Null) => {}
        Some(Value::String(value)) => output.push_str(value.trim()),
        Some(Value::Bool(value)) => output.push_str(if *value { "true" } else { "false" }),
        Some(Value::Number(value)) => {
            write!(output, "{value}").expect("writing to String cannot fail");
        }
        Some(value) => output.push_str(&value.to_string()),
    }
}

fn push_compact_value_field(output: &mut String, value: Option<&Value>) {
    output.push('|');
    push_compact_value(output, value);
}

pub(super) fn outbound_dedup_key(node: &ParsedProxyNode) -> String {
    let host = node.server.trim();
    if host.is_empty() {
        return String::new();
    }

    let ob = &node.outbound_json;
    let tls = ob.get("tls");
    let tls_enabled = tls
        .and_then(|value| value.get("enabled"))
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let sni = tls
        .and_then(|value| value.get("server_name"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    let pbk = tls
        .and_then(|value| value.get("reality"))
        .and_then(|value| value.get("public_key"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    let sid = tls
        .and_then(|value| value.get("reality"))
        .and_then(|value| value.get("short_id"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    let pq_reality = tls
        .and_then(|value| value.get("reality"))
        .and_then(|value| value.get("support_x25519mlkem768"))
        .and_then(Value::as_bool)
        .unwrap_or(false);

    let utls_fp = tls
        .and_then(|value| value.get("utls"))
        .and_then(|value| value.get("fingerprint"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    let tls_insecure = tls
        .and_then(|value| value.get("insecure"))
        .and_then(Value::as_bool)
        .unwrap_or(false);

    let tr = ob.get("transport");
    let tr_type = tr
        .and_then(|value| value.get("type"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    let tr_path = tr
        .and_then(|value| value.get("path"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    let tr_host = tr
        .and_then(|value| {
            value.get("host").and_then(|host| {
                host.as_str().or_else(|| {
                    host.as_array()
                        .and_then(|array| array.iter().find_map(Value::as_str))
                })
            })
        })
        .or_else(|| {
            tr.and_then(|value| value.get("headers"))
                .and_then(|headers| headers.get("Host").or_else(|| headers.get("host")))
                .and_then(Value::as_str)
        })
        .unwrap_or("")
        .trim();
    let tr_mode = tr
        .and_then(|value| value.get("mode"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    let tr_svc = tr
        .and_then(|value| value.get("service_name"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();

    let flow = ob.get("flow").and_then(Value::as_str).unwrap_or("").trim();
    let enc = ob
        .get("encryption")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    let detour = ob
        .get("detour")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    let cred = ob
        .get("uuid")
        .or_else(|| ob.get("password"))
        .or_else(|| ob.get("secret"))
        .or_else(|| ob.get("psk"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    let user = ob
        .get("username")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    let method = ob
        .get("method")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    let plugin = ob
        .get("plugin")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    let sec = ob
        .get("security")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    let cc = ob
        .get("congestion_control")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    let urm = ob
        .get("udp_relay_mode")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();

    let wg_priv = ob
        .get("private_key")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    let wg_pub = ob
        .get("peer_public_key")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    let wg_psk = ob
        .get("pre_shared_key")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();

    let mut key = String::with_capacity(512);
    push_ascii_lowercase(&mut key, &node.protocol);
    push_ascii_lowercase_field(&mut key, host);
    key.push('|');
    write!(&mut key, "{}", node.server_port).expect("writing to String cannot fail");

    push_field(&mut key, detour);
    push_field(&mut key, enc);
    push_bool_field(&mut key, tls_enabled);
    push_ascii_lowercase_field(&mut key, sni);
    push_field(&mut key, pbk);
    push_field(&mut key, sid);
    push_bool_field(&mut key, pq_reality);
    push_compact_value_field(&mut key, tls.and_then(|value| value.get("alpn")));
    push_ascii_lowercase_field(&mut key, utls_fp);
    push_bool_field(&mut key, tls_insecure);
    push_compact_value_field(
        &mut key,
        tls.and_then(|value| value.get("certificate_sha256")),
    );
    push_compact_value_field(&mut key, tls.and_then(|value| value.get("fragment")));
    push_ascii_lowercase_field(&mut key, tr_type);
    push_field(&mut key, tr_path);
    push_ascii_lowercase_field(&mut key, tr_host);
    push_ascii_lowercase_field(&mut key, tr_mode);
    push_field(&mut key, tr_svc);
    push_compact_value_field(&mut key, tr.and_then(|value| value.get("x_padding_bytes")));
    push_compact_value_field(
        &mut key,
        tr.and_then(|value| value.get("session_placement")),
    );
    push_compact_value_field(
        &mut key,
        tr.and_then(|value| value.get("uplink_http_method")),
    );
    push_compact_value_field(
        &mut key,
        tr.and_then(|value| value.get("sc_max_each_post_bytes")),
    );
    push_compact_value_field(&mut key, tr.and_then(|value| value.get("extra")));
    push_ascii_lowercase_field(&mut key, flow);
    push_field(&mut key, user);
    push_field(&mut key, cred);
    push_ascii_lowercase_field(&mut key, method);
    push_field(&mut key, plugin);
    push_compact_value_field(&mut key, ob.get("plugin_opts"));
    push_ascii_lowercase_field(&mut key, sec);
    push_compact_value_field(&mut key, ob.get("alter_id"));
    push_ascii_lowercase_field(&mut key, cc);
    push_ascii_lowercase_field(&mut key, urm);
    push_compact_value_field(&mut key, ob.get("version"));
    push_compact_value_field(&mut key, ob.get("server_ports"));
    push_compact_value_field(&mut key, ob.get("obfs"));
    push_compact_value_field(&mut key, ob.get("finalmask"));
    push_compact_value_field(&mut key, ob.get("fragment"));
    push_field(&mut key, wg_priv);
    push_field(&mut key, wg_pub);
    push_field(&mut key, wg_psk);
    push_compact_value_field(
        &mut key,
        ob.get("local_address").or_else(|| ob.get("address")),
    );
    push_compact_value_field(&mut key, ob.get("peers"));

    key.push('|');
    for (index, field) in [
        "jc", "jmin", "jmax", "s1", "s2", "s3", "s4", "h1", "h2", "h3", "h4",
    ]
    .iter()
    .enumerate()
    {
        if index > 0 {
            key.push(',');
        }
        push_compact_value(&mut key, ob.get(*field));
    }

    key
}

pub(crate) fn outbound_dedup_key_pub(node: &ParsedProxyNode) -> String {
    outbound_dedup_key(node)
}
