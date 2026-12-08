//! Server-side inbound endpoint generation for the original Tachyon Core schema.
//!
//! Keep this module as a behavior-preserving boundary: protocol serialization and
//! server TLS/AWG compatibility stay here; shared config compiler helpers remain in
//! the parent module.

use super::*;

use crate::store::InboundClient;

#[cfg(feature = "server-inbounds")]
fn active_inbound_clients(srv: &InboundServer) -> Vec<&InboundClient> {
    let now_secs = unix_now_secs();
    let now_ms = now_secs.saturating_mul(1000);
    srv.clients
        .iter()
        .filter(|c| {
            if !c.enabled {
                return false;
            }
            if c.expiry_time > 0 {
                let expired = if c.expiry_time > 100_000_000_000 {
                    now_ms >= c.expiry_time
                } else {
                    now_secs >= c.expiry_time
                };
                if expired {
                    return false;
                }
            }
            !(c.total_limit_bytes > 0 && c.up.saturating_add(c.down) >= c.total_limit_bytes)
        })
        .collect()
}

#[cfg(feature = "server-inbounds")]
fn build_password_inbound_users(
    srv: &InboundServer,
    active_clients: &[&InboundClient],
    user_field: &str,
) -> Vec<Value> {
    let default_name = [
        srv.server_username.as_str(),
        srv.label.as_str(),
        srv.id.as_str(),
    ]
    .into_iter()
    .map(str::trim)
    .find(|s| !s.is_empty())
    .unwrap_or("user");

    if !active_clients.is_empty() {
        return active_clients
            .iter()
            .filter_map(|c| {
                let pass = if c.password.trim().is_empty() {
                    srv.password.trim()
                } else {
                    c.password.trim()
                };
                if pass.is_empty() {
                    return None;
                }
                let name = [c.name.as_str(), c.id.as_str()]
                    .into_iter()
                    .map(str::trim)
                    .find(|s| !s.is_empty())
                    .unwrap_or(default_name);
                Some(json!({
                    user_field: name,
                    "password": pass,
                }))
            })
            .collect();
    }

    let pass = srv.password.trim();
    if pass.is_empty() {
        return Vec::new();
    }
    vec![json!({
        user_field: default_name,
        "password": pass,
    })]
}

#[cfg(feature = "server-inbounds")]
fn build_inbound_transport(srv: &InboundServer) -> Option<Value> {
    let net = srv.transport.trim();
    if net.is_empty() || net == "tcp" {
        return None;
    }
    let mut t = Map::new();
    t.insert("type".into(), json!(net));
    if !srv.transport_path.is_empty() {
        t.insert("path".into(), json!(srv.transport_path));
    }
    if !srv.transport_service_name.is_empty() {
        t.insert("service_name".into(), json!(srv.transport_service_name));
    }
    if !srv.transport_host.is_empty() {
        if net == "ws" || net == "httpupgrade" {
            t.insert("headers".into(), json!({ "Host": srv.transport_host }));
        } else {
            t.insert("host".into(), json!([srv.transport_host]));
        }
    } else if !srv.transport_hosts.is_empty() {
        t.insert("host".into(), json!(srv.transport_hosts));
    }
    if net == "xhttp" && !srv.transport_xhttp_mode.is_empty() {
        t.insert("mode".into(), json!(srv.transport_xhttp_mode));
    }
    Some(Value::Object(t))
}

#[cfg(feature = "server-inbounds")]
pub(super) fn build_endpoint_server(srv: &InboundServer) -> Option<Value> {
    let tag = format!("srv-{}", srv.id);
    match srv.protocol.as_str() {
        "awg" | "wireguard" => {
            if srv.awg_private_key.is_empty() {
                return None;
            }
            let active_clients = active_inbound_clients(srv);
            let mut peers = Vec::new();
            for c in &active_clients {
                if !c.wg_public_key.trim().is_empty() {
                    peers.push(json!({
                        "public_key": c.wg_public_key.trim(),
                        "allowed_ips": [if c.wg_client_ip.trim().is_empty() { "10.8.0.2/32" } else { c.wg_client_ip.trim() }],
                        "pre_shared_key": srv.awg_preshared_key,
                        "persistent_keepalive_interval": srv.awg_keepalive.max(25)
                    }));
                }
            }
            if peers.is_empty() {
                if srv.awg_peer_public_key.is_empty() {
                    return None;
                }
                peers.push(json!({
                    "public_key": srv.awg_peer_public_key,
                    "allowed_ips": [if srv.awg_client_address.is_empty() { "10.8.0.2/32" } else { &srv.awg_client_address }],
                    "pre_shared_key": srv.awg_preshared_key,
                    "persistent_keepalive_interval": srv.awg_keepalive.max(25)
                }));
            }
            let ver = srv.awg_version.trim();
            let allow_v3 = ver == "3.0" || ver == "3.1" || ver.is_empty();
            let allow_v31 = ver == "3.1" || ver.is_empty();
            let hpk = srv.awg_header_protection_key.trim();
            let has_hpk = allow_v3 && is_valid_non_zero_awg_hpk(hpk);
            let (eff_jmin, eff_jmax) = normalize_awg_jmin_jmax(srv.awg_jmin, srv.awg_jmax);
            let bump_s = |val: u16| if has_hpk && val < 12 { 20 } else { val };

            let mut ep = json!({
                "type": "wireguard",
                "tag": tag,
                "listen_port": srv.listen_port,
                "address": [if srv.awg_local_address.is_empty() { "10.8.0.1/24" } else { &srv.awg_local_address }],
                "private_key": srv.awg_private_key,
                "mtu": srv.awg_mtu.max(1280),
                "peers": peers,
                "jc": srv.awg_jc,
                "jmin": eff_jmin,
                "jmax": eff_jmax,
                "s1": bump_s(srv.awg_s1),
                "s2": bump_s(srv.awg_s2),
                "s3": bump_s(srv.awg_s3),
                "s4": bump_s(srv.awg_s4),
                "h1": srv.awg_h1,
                "h2": srv.awg_h2,
                "h3": srv.awg_h3,
                "h4": srv.awg_h4
            });
            for (k, v) in [
                ("i1", &srv.awg_i1),
                ("i2", &srv.awg_i2),
                ("i3", &srv.awg_i3),
                ("i4", &srv.awg_i4),
                ("i5", &srv.awg_i5),
                ("j1", &srv.awg_j1),
                ("j2", &srv.awg_j2),
                ("j3", &srv.awg_j3),
            ] {
                if !v.trim().is_empty() {
                    ep[k] = json!(v.trim());
                }
            }
            if srv.awg_itime > 0 {
                ep["itime"] = json!(srv.awg_itime);
            }
            if allow_v3 {
                if has_hpk {
                    ep["header_protection_key"] = json!(hpk);
                }
                let cpa = srv.awg_content_padding_addition.trim();
                if !cpa.is_empty()
                    && cpa != "0"
                    && let Some(val) = parse_awg_int_or_range(cpa)
                {
                    ep["content_padding_addition"] = val;
                }
            }
            if allow_v31 {
                if srv.awg_random_trailers {
                    ep["random_trailers"] = json!(true);
                }
                if srv.awg_disable_cookies {
                    ep["disable_cookies"] = json!(true);
                }
                for (r_key, r_raw) in [
                    ("rekey_after_time", &srv.awg_rekey_after_time),
                    ("rekey_timeout", &srv.awg_rekey_timeout),
                    ("reject_after_time", &srv.awg_reject_after_time),
                    ("keepalive_timeout", &srv.awg_keepalive_timeout),
                    ("max_handshake_attempts", &srv.awg_max_handshake_attempts),
                ] {
                    let trimmed = r_raw.trim();
                    if !trimmed.is_empty()
                        && trimmed != "0"
                        && let Some(val) = parse_awg_int_or_range(trimmed)
                    {
                        ep[r_key] = val;
                    }
                }
            }
            Some(ep)
        }
        "tailscale" => {
            if srv.is_native_tailscale() {
                return None;
            }
            Some(build_tailscale_endpoint_json(
                &tag,
                &srv.id,
                true,
                &TailscaleEndpointParams::from_server(srv),
            ))
        }
        _ => None,
    }
}

#[cfg(feature = "server-inbounds")]
fn server_protocol_requires_cert_tls(protocol: &str) -> bool {
    matches!(
        protocol,
        "tewfai"
            | "naive"
            | "hysteria2"
            | "tuic"
            | "anytls"
            | "fptn"
            | "trusttunnel"
            | "masque"
            | "openconnect"
    )
}

#[cfg(feature = "server-inbounds")]
fn server_protocol_supports_reality(protocol: &str) -> bool {
    matches!(protocol, "vless" | "trojan")
}

#[cfg(feature = "server-inbounds")]
pub(crate) fn server_requires_tls(srv: &InboundServer) -> bool {
    if matches!(
        srv.protocol.as_str(),
        "json_inbound" | "awg" | "wireguard" | "tailscale"
    ) {
        return false;
    }
    if server_protocol_requires_cert_tls(&srv.protocol) {
        return true;
    }
    if srv.security == "reality" && server_protocol_supports_reality(&srv.protocol) {
        return false;
    }
    srv.security == "tls" || srv.protocol == "trojan"
}

#[cfg(feature = "server-inbounds")]
pub(crate) fn server_tls_cert_key_paths(srv: &InboundServer) -> (String, String) {
    let safe_id = server_safe_cert_name(&srv.id);
    let cert_base = if crate::platform::is_entware() {
        format!(
            "{}/server-certs",
            crate::platform::paths()
                .data_dir
                .to_string_lossy()
                .replace('\\', "/")
                .trim_end_matches('/')
        )
    } else {
        "/etc/tachyon/server-certs".to_string()
    };
    let default_cert = format!("{cert_base}/{safe_id}.crt");
    let default_key = format!("{cert_base}/{safe_id}.key");
    let cert_path = if srv.tls_certificate_path.trim().is_empty() {
        default_cert
    } else {
        srv.tls_certificate_path.trim().to_string()
    };
    let key_path = if srv.tls_key_path.trim().is_empty() {
        default_key
    } else {
        srv.tls_key_path.trim().to_string()
    };
    (cert_path, key_path)
}

#[cfg(feature = "server-inbounds")]
pub(crate) fn build_inbound_servers(srv: &InboundServer) -> Vec<Value> {
    if srv.protocol == "json_inbound" && !srv.inbound_json.trim().is_empty() {
        return match serde_json::from_str::<Value>(&srv.inbound_json) {
            Ok(Value::Array(arr)) => arr.into_iter().filter(|v| v.is_object()).collect(),
            Ok(obj) if obj.is_object() => vec![obj],
            _ => Vec::new(),
        };
    }
    let tag = format!("srv-{}", srv.id);
    let (cert_path, key_path) = server_tls_cert_key_paths(srv);
    let tls_obj = if srv.security == "reality" && server_protocol_supports_reality(&srv.protocol) {
        Some(json!({
            "enabled": true,
            "server_name": if srv.tls_server_name.is_empty() { "www.microsoft.com" } else { &srv.tls_server_name },
            "reality": {
                "enabled": true,
                "handshake": {
                    "server": if srv.reality_handshake_server.is_empty() { "www.microsoft.com" } else { &srv.reality_handshake_server },
                    "server_port": srv.reality_handshake_server_port.max(443)
                },
                "private_key": srv.reality_private_key,
                "short_id": [srv.reality_short_id],
                "max_time_difference": "1m"
            }
        }))
    } else if server_requires_tls(srv) {
        Some(json!({
            "enabled": true,
            "server_name": if !srv.tls_server_name.is_empty() {
                &srv.tls_server_name
            } else if !srv.public_host.is_empty() {
                &srv.public_host
            } else {
                "localhost"
            },
            "certificate_path": cert_path,
            "key_path": key_path,
            "alpn": if srv.tls_alpn.is_empty() { vec!["h3".to_string()] } else { srv.tls_alpn.clone() }
        }))
    } else {
        None
    };

    let active_clients = active_inbound_clients(srv);
    if !srv.clients.is_empty() && active_clients.is_empty() {
        return Vec::new();
    }
    let transport_obj = build_inbound_transport(srv);

    match srv.protocol.as_str() {
        "vless" => {
            let users: Vec<Value> = if active_clients.is_empty() {
                let mut u = json!({
                    "name": srv.label,
                    "uuid": srv.server_uuid
                });
                if !srv.vless_flow.is_empty() && srv.vless_flow != "none" {
                    u["flow"] = json!(srv.vless_flow);
                }
                vec![u]
            } else {
                active_clients
                    .iter()
                    .map(|c| {
                        let flow = if !c.flow.is_empty() {
                            &c.flow
                        } else {
                            &srv.vless_flow
                        };
                        let mut u = json!({
                            "name": if c.name.is_empty() { &c.id } else { &c.name },
                            "uuid": if c.uuid.is_empty() { &srv.server_uuid } else { &c.uuid }
                        });
                        if !flow.is_empty() && flow != "none" {
                            u["flow"] = json!(flow);
                        }
                        u
                    })
                    .collect()
            };
            let mut obj = json!({
                "type": "vless",
                "tag": tag,
                "listen": srv.listen,
                "listen_port": srv.listen_port,
                "users": users,
            });
            if let Some(tls) = tls_obj {
                obj["tls"] = tls;
            }
            if let Some(tr) = transport_obj {
                obj["transport"] = tr;
            }
            vec![obj]
        }
        "vmess" => {
            let users: Vec<Value> = if active_clients.is_empty() {
                vec![json!({
                    "name": srv.label,
                    "uuid": srv.server_uuid,
                    "alterId": srv.vmess_alter_id
                })]
            } else {
                active_clients
                    .iter()
                    .map(|c| {
                        json!({
                            "name": if c.name.is_empty() { &c.id } else { &c.name },
                            "uuid": if c.uuid.is_empty() { &srv.server_uuid } else { &c.uuid },
                            "alterId": srv.vmess_alter_id
                        })
                    })
                    .collect()
            };
            let mut obj = json!({
                "type": "vmess",
                "tag": tag,
                "listen": srv.listen,
                "listen_port": srv.listen_port,
                "users": users,
            });
            if let Some(tls) = tls_obj {
                obj["tls"] = tls;
            }
            if let Some(tr) = transport_obj {
                obj["transport"] = tr;
            }
            vec![obj]
        }
        "trojan" => {
            let users: Vec<Value> = if active_clients.is_empty() {
                vec![json!({
                    "name": srv.label,
                    "password": srv.password
                })]
            } else {
                active_clients
                    .iter()
                    .map(|c| {
                        json!({
                            "name": if c.name.is_empty() { &c.id } else { &c.name },
                            "password": if c.password.is_empty() { &srv.password } else { &c.password }
                        })
                    })
                    .collect()
            };
            let mut obj = json!({
                "type": "trojan",
                "tag": tag,
                "listen": srv.listen,
                "listen_port": srv.listen_port,
                "users": users,
            });
            if let Some(tls) = tls_obj {
                obj["tls"] = tls;
            }
            if let Some(tr) = transport_obj {
                obj["transport"] = tr;
            }
            vec![obj]
        }
        "shadowsocks" | "ss" => {
            let mut obj = json!({
                "type": "shadowsocks",
                "tag": tag,
                "listen": srv.listen,
                "listen_port": srv.listen_port,
                "method": if srv.method.is_empty() { "aes-128-gcm" } else { &srv.method },
                "password": srv.password
            });
            if !active_clients.is_empty() {
                obj["users"] = json!(
                    active_clients
                        .iter()
                        .map(|c| json!({
                            "name": if c.name.is_empty() { &c.id } else { &c.name },
                            "password": if c.password.is_empty() { &srv.password } else { &c.password }
                        }))
                        .collect::<Vec<Value>>()
                );
            }
            vec![obj]
        }
        "hysteria2" => {
            let users: Vec<Value> = if active_clients.is_empty() {
                vec![json!({
                    "name": srv.label,
                    "password": srv.password
                })]
            } else {
                active_clients
                    .iter()
                    .map(|c| {
                        json!({
                            "name": if c.name.is_empty() { &c.id } else { &c.name },
                            "password": if c.password.is_empty() { &srv.password } else { &c.password }
                        })
                    })
                    .collect()
            };
            let mut obj = json!({
                "type": "hysteria2",
                "tag": tag,
                "listen": srv.listen,
                "listen_port": srv.listen_port,
                "users": users,
            });
            if srv.hysteria2_up_mbps > 0 {
                obj["up_mbps"] = json!(srv.hysteria2_up_mbps);
            }
            if srv.hysteria2_down_mbps > 0 {
                obj["down_mbps"] = json!(srv.hysteria2_down_mbps);
            }
            if !srv.hysteria2_obfs_type.is_empty() && !srv.hysteria2_obfs_password.is_empty() {
                obj["obfs"] = json!({
                    "type": srv.hysteria2_obfs_type,
                    "password": srv.hysteria2_obfs_password
                });
            }
            if let Some(tls) = tls_obj {
                obj["tls"] = tls;
            }
            vec![obj]
        }
        "tuic" => {
            let users: Vec<Value> = if active_clients.is_empty() {
                vec![json!({
                    "name": srv.label,
                    "uuid": srv.server_uuid,
                    "password": srv.password
                })]
            } else {
                active_clients
                    .iter()
                    .map(|c| {
                        json!({
                            "name": if c.name.is_empty() { &c.id } else { &c.name },
                            "uuid": if c.uuid.is_empty() { &srv.server_uuid } else { &c.uuid },
                            "password": if c.password.is_empty() { &srv.password } else { &c.password }
                        })
                    })
                    .collect()
            };
            let mut obj = json!({
                "type": "tuic",
                "tag": tag,
                "listen": srv.listen,
                "listen_port": srv.listen_port,
                "congestion_control": if srv.tuic_congestion_control.is_empty() { "bbr" } else { &srv.tuic_congestion_control },
                "users": users,
            });
            if let Some(tls) = tls_obj {
                obj["tls"] = tls;
            }
            vec![obj]
        }
        "anytls" => {
            let mut obj = json!({
                "type": "anytls",
                "tag": tag,
                "listen": srv.listen,
                "listen_port": srv.listen_port,
                "password": srv.password,
            });
            if !srv.anytls_padding_scheme.trim().is_empty() {
                obj["padding_scheme"] = json!(
                    srv.anytls_padding_scheme
                        .lines()
                        .map(str::trim)
                        .filter(|l| !l.is_empty())
                        .collect::<Vec<&str>>()
                );
            }
            if !active_clients.is_empty() {
                obj["users"] = json!(
                    active_clients
                        .iter()
                        .map(|c| json!({
                            "name": if c.name.is_empty() { &c.id } else { &c.name },
                            "password": if c.password.is_empty() { &srv.password } else { &c.password }
                        }))
                        .collect::<Vec<Value>>()
                );
            }
            if let Some(tls) = tls_obj {
                obj["tls"] = tls;
            }
            vec![obj]
        }
        "shadowtls" => {
            let inner_tag = format!("{tag}-inner");
            let inner_port = srv.listen_port.saturating_add(15000);
            vec![
                json!({
                    "type": "shadowsocks",
                    "tag": inner_tag,
                    "listen": "127.0.0.1",
                    "listen_port": inner_port,
                    "method": "aes-128-gcm",
                    "password": srv.password
                }),
                json!({
                    "type": "shadowtls",
                    "tag": tag,
                    "listen": srv.listen,
                    "listen_port": srv.listen_port,
                    "password": srv.password,
                    "version": srv.shadowtls_version.max(3),
                    "users": [{
                        "name": srv.label,
                        "password": srv.password
                    }],
                    "handshake": {
                        "server": if srv.shadowtls_handshake_server.is_empty() { "www.microsoft.com" } else { &srv.shadowtls_handshake_server },
                        "server_port": srv.shadowtls_handshake_server_port.max(443)
                    },
                    "detour": inner_tag
                }),
            ]
        }
        "naive" => {
            let mut obj = json!({
                "type": "naive",
                "tag": tag,
                "listen": srv.listen,
                "listen_port": srv.listen_port,
                "users": [{
                    "username": if srv.server_username.is_empty() { &srv.label } else { &srv.server_username },
                    "password": srv.password
                }],
            });
            if let Some(tls) = tls_obj {
                obj["tls"] = tls;
            }
            vec![obj]
        }
        "tewfai" => {
            let mut obj = json!({
                "type": "tewfai",
                "tag": tag,
                "listen": srv.listen,
                "listen_port": srv.listen_port,
                "uuid": if srv.tewfai_uuid.is_empty() { &srv.server_uuid } else { &srv.tewfai_uuid },
                "password": if srv.tewfai_password.is_empty() { &srv.password } else { &srv.tewfai_password },
                "quic": {
                    "enabled": true
                },
                "inner_cipher": if srv.tewfai_inner_cipher.is_empty() { "aes-256-gcm" } else { &srv.tewfai_inner_cipher },
            });
            if let Some(tls) = tls_obj {
                obj["tls"] = tls;
            }
            vec![obj]
        }
        "wdtt" => {
            let mode_lc = srv.wdtt_mode.trim().to_ascii_lowercase();
            let mode = match mode_lc.as_str() {
                "all" | "wg" | "raw" | "csqtt" | "csqtt_v1" => mode_lc.as_str(),
                _ => "csqtt",
            };
            let mut obj = json!({
                "type": "wdtt",
                "tag": tag,
                "listen": srv.listen,
                "listen_port": srv.listen_port,
                "mode": mode,
            });
            let obfs = srv.wdtt_obfs.trim().to_ascii_lowercase();
            if matches!(obfs.as_str(), "audio" | "video" | "unified") {
                obj["obfs"] = json!(obfs);
            } else if srv.wdtt_obfs.trim().is_empty() {
                obj["obfs"] = json!("audio");
            }
            if !srv.password.is_empty() {
                obj["password"] = json!(srv.password);
            }
            let default_user_name = if srv.server_username.is_empty() {
                &srv.label
            } else {
                &srv.server_username
            };
            let wdtt_users: Vec<Value> = if !active_clients.is_empty() {
                active_clients
                    .iter()
                    .filter(|c| !c.password.is_empty())
                    .map(|c| {
                        json!({
                            "name": if c.name.is_empty() { &c.id } else { &c.name },
                            "password": c.password,
                        })
                    })
                    .collect()
            } else if !srv.password.is_empty() {
                vec![json!({
                    "name": default_user_name,
                    "password": srv.password,
                })]
            } else {
                Vec::new()
            };
            if !wdtt_users.is_empty() {
                obj["users"] = Value::Array(wdtt_users);
            } else if srv.password.is_empty() {
                return Vec::new();
            }
            if srv.wdtt_raw_port > 0 {
                obj["raw_port"] = json!(srv.wdtt_raw_port);
            }
            let network = if srv.wdtt_network.trim().is_empty() {
                "10.66.0.1/16"
            } else {
                srv.wdtt_network.trim()
            };
            obj["network"] = json!(network);
            if !srv.wdtt_ipv4_pool.trim().is_empty() {
                obj["ipv4_pool"] = json!(srv.wdtt_ipv4_pool.trim());
            }
            if !srv.wdtt_raw_ipv4_pool.trim().is_empty() {
                obj["raw_ipv4_pool"] = json!(srv.wdtt_raw_ipv4_pool.trim());
            }
            if !srv.wdtt_client_dns.trim().is_empty() {
                obj["client_dns"] = json!(srv.wdtt_client_dns.trim());
            }
            if (576..=1500).contains(&srv.wdtt_mtu) {
                obj["mtu"] = json!(srv.wdtt_mtu);
            }
            vec![obj]
        }
        "mieru" => {
            let users = build_password_inbound_users(srv, &active_clients, "name");
            if users.is_empty() {
                return Vec::new();
            }
            vec![json!({
                "type": "mieru",
                "tag": tag,
                "listen": srv.listen,
                "listen_port": srv.listen_port,
                "users": users,
                "transport": if srv.mieru_transport.is_empty() { "TCP" } else { &srv.mieru_transport },
                "listen_ports": [if srv.listen_port_range.is_empty() {
                    format!("{}-{}", srv.listen_port, srv.listen_port.saturating_add(10))
                } else {
                    srv.listen_port_range.clone()
                }]
            })]
        }
        "fptn" | "trusttunnel" | "snell" => {
            let users = build_password_inbound_users(srv, &active_clients, "username");
            if users.is_empty() {
                return Vec::new();
            }
            let mut obj = json!({
                "type": srv.protocol,
                "tag": tag,
                "listen": srv.listen,
                "listen_port": srv.listen_port,
                "users": users,
            });
            if srv.protocol == "trusttunnel" && srv.trusttunnel_quic {
                obj["quic"] = json!(true);
            }
            if let Some(tls) = tls_obj {
                obj["tls"] = tls;
            }
            vec![obj]
        }
        "masque" => {
            let users = build_password_inbound_users(srv, &active_clients, "username");
            if users.is_empty() {
                return Vec::new();
            }
            let mut obj = json!({
                "type": "masque",
                "tag": tag,
                "listen": srv.listen,
                "listen_port": srv.listen_port,
                "users": users,
                "ipv4_pool": [if srv.masque_ipv4_pool.is_empty() { "172.16.0.0/24" } else { &srv.masque_ipv4_pool }],
                "mtu": srv.masque_mtu.max(1400),
            });
            if !srv.masque_ipv6_pool.is_empty() {
                obj["ipv6_pool"] = json!([srv.masque_ipv6_pool]);
            }
            if let Some(tls) = tls_obj {
                obj["tls"] = tls;
            }
            vec![obj]
        }
        "openconnect" => {
            let mut obj = json!({
                "type": "openconnect",
                "tag": tag,
                "listen": srv.listen,
                "listen_port": srv.listen_port,
                "flavor": if srv.openconnect_flavor.is_empty() { "anyconnect" } else { &srv.openconnect_flavor },
                "cookie": if srv.openconnect_cookie.is_empty() { &srv.password } else { &srv.openconnect_cookie },
                "address": if srv.openconnect_address.is_empty() { "172.16.1.2/24" } else { &srv.openconnect_address },
                "mtu": srv.openconnect_mtu.max(1400),
            });
            if let Some(tls) = tls_obj {
                obj["tls"] = tls;
            }
            vec![obj]
        }
        "mtproto" => {
            let raw_secret = srv.mtproto_secret.trim().to_ascii_lowercase();
            let secret = if raw_secret.is_empty() {
                "daa0dc1ef3940ec586aa54e73b045fd1".to_string()
            } else {
                raw_secret
            };
            let mut obj = json!({
                "type": "mtproto",
                "tag": tag,
                "listen": srv.listen,
                "listen_port": srv.listen_port,
                "mode": "tgproxy",
                "tolerate_time_skewness": srv.mtproto_tolerate_time_skewness,
                "allow_fallback_on_unknown_dc": srv.mtproto_allow_fallback_on_unknown_dc,
                "users": [{
                    "name": srv.label,
                    "secret": secret
                }]
            });
            let domain = srv.mtproto_faketls.trim();
            if !domain.is_empty() {
                obj["domain"] = json!(domain);
            }
            let prefer_ip = srv.mtproto_prefer_ip.trim();
            if !prefer_ip.is_empty() {
                obj["prefer_ip"] = json!(prefer_ip);
            }
            vec![obj]
        }
        "mixed" | "socks" | "http" => {
            let mut obj = json!({
                "type": srv.protocol,
                "tag": tag,
                "listen": srv.listen,
                "listen_port": srv.listen_port
            });
            if srv.socks_auth_enabled
                && (!srv.server_username.is_empty() || !srv.password.is_empty())
            {
                obj["users"] = json!([{
                    "username": srv.server_username,
                    "password": srv.password
                }]);
            }
            vec![obj]
        }
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::build_inbound_servers;
    use crate::store::{InboundClient, InboundServer};
    use serde_json::json;

    #[test]
    fn mieru_inbound_uses_active_clients_and_rejects_empty_passwords() {
        let empty = InboundServer {
            id: "mieru_empty".to_string(),
            enabled: true,
            protocol: "mieru".to_string(),
            listen: "127.0.0.1".to_string(),
            listen_port: 2012,
            listen_port_range: "2012-2022".to_string(),
            ..Default::default()
        };
        assert!(build_inbound_servers(&empty).is_empty());

        let single = InboundServer {
            id: "mieru_single".to_string(),
            enabled: true,
            protocol: "mieru".to_string(),
            label: "Mieru Single".to_string(),
            listen: "127.0.0.1".to_string(),
            listen_port: 2012,
            password: "secret-password".to_string(),
            ..Default::default()
        };
        let single_out = build_inbound_servers(&single);
        assert_eq!(
            single_out[0]["users"],
            json!([{ "name": "Mieru Single", "password": "secret-password" }])
        );

        let multi = InboundServer {
            id: "mieru_clients".to_string(),
            enabled: true,
            protocol: "mieru".to_string(),
            label: "Mieru Multi".to_string(),
            listen: "127.0.0.1".to_string(),
            listen_port: 2024,
            server_username: "fallback-user".to_string(),
            password: "fallback-password".to_string(),
            clients: vec![
                InboundClient {
                    id: "c1".to_string(),
                    name: "alice".to_string(),
                    enabled: true,
                    password: "alice-password".to_string(),
                    ..Default::default()
                },
                InboundClient {
                    id: "c2".to_string(),
                    name: "bob".to_string(),
                    enabled: true,
                    password: String::new(),
                    ..Default::default()
                },
                InboundClient {
                    id: "c3".to_string(),
                    name: "disabled".to_string(),
                    enabled: false,
                    password: "disabled-password".to_string(),
                    ..Default::default()
                },
            ],
            ..Default::default()
        };
        let multi_out = build_inbound_servers(&multi);
        assert_eq!(
            multi_out[0]["users"],
            json!([
                { "name": "alice", "password": "alice-password" },
                { "name": "bob", "password": "fallback-password" }
            ])
        );
    }
}
