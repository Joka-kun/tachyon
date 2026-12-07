#[cfg(feature = "server-inbounds")]
use crate::store::InboundServer;
use crate::store::{OutboundSource, RoutingSection};
use serde_json::{Map, Value, json};

pub(super) fn safe_tailscale_id(value: &str) -> String {
    value
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-') {
                c
            } else {
                '_'
            }
        })
        .collect()
}

#[derive(Clone, Debug)]
pub(super) struct TailscaleEndpointDnsMeta {
    pub(super) ep_tag: String,
    pub(super) is_server: bool,
    pub(super) accept_dns: bool,
    pub(super) accept_default_resolvers: bool,
    pub(super) advertise_exit_node: bool,
}

pub(super) struct TailscaleEndpointParams<'a> {
    auth_key: &'a str,
    control_url: &'a str,
    hostname: &'a str,
    ephemeral: bool,
    accept_routes: bool,
    exit_node: &'a str,
    exit_node_allow_lan_access: bool,
    advertise_routes: &'a [String],
    advertise_exit_node: bool,
    relay_server_port: &'a str,
    relay_server_static_endpoints: &'a [String],
    system_interface: bool,
    system_interface_name: &'a str,
    system_interface_mtu: &'a str,
    udp_timeout: &'a str,
    detour: &'a str,
    bind_interface: &'a str,
}

impl<'a> TailscaleEndpointParams<'a> {
    pub(super) fn from_source(src: &'a OutboundSource) -> Self {
        let detour =
            if src.outbound_detour_enabled && !src.outbound_detour_section.trim().is_empty() {
                src.outbound_detour_section.trim()
            } else {
                ""
            };
        let bind_interface = if !src.bind_interface.trim().is_empty() {
            src.bind_interface.trim()
        } else {
            src.interface_name.trim()
        };
        Self {
            auth_key: &src.tailscale_auth_key,
            control_url: &src.tailscale_control_url,
            hostname: &src.tailscale_hostname,
            ephemeral: src.tailscale_ephemeral,
            accept_routes: src.tailscale_accept_routes,
            exit_node: &src.tailscale_use_exit_node,
            exit_node_allow_lan_access: src.tailscale_exit_node_allow_lan_access,
            advertise_routes: &src.tailscale_advertise_routes,
            advertise_exit_node: src.tailscale_advertise_exit_node,
            relay_server_port: &src.tailscale_relay_server_port,
            relay_server_static_endpoints: &src.tailscale_relay_server_static_endpoints,
            system_interface: src.tailscale_system_interface,
            system_interface_name: &src.tailscale_system_interface_name,
            system_interface_mtu: &src.tailscale_system_interface_mtu,
            udp_timeout: &src.tailscale_udp_timeout,
            detour,
            bind_interface,
        }
    }

    pub(super) fn from_section(sec: &'a RoutingSection) -> Self {
        let detour =
            if sec.outbound_detour_enabled && !sec.outbound_detour_section.trim().is_empty() {
                sec.outbound_detour_section.trim()
            } else {
                ""
            };
        Self {
            auth_key: &sec.tailscale_auth_key,
            control_url: &sec.tailscale_control_url,
            hostname: &sec.tailscale_hostname,
            ephemeral: sec.tailscale_ephemeral,
            accept_routes: sec.tailscale_accept_routes,
            exit_node: &sec.tailscale_use_exit_node,
            exit_node_allow_lan_access: sec.tailscale_exit_node_allow_lan_access,
            advertise_routes: &sec.tailscale_advertise_routes,
            advertise_exit_node: sec.tailscale_advertise_exit_node,
            relay_server_port: &sec.tailscale_relay_server_port,
            relay_server_static_endpoints: &sec.tailscale_relay_server_static_endpoints,
            system_interface: sec.tailscale_system_interface,
            system_interface_name: &sec.tailscale_system_interface_name,
            system_interface_mtu: &sec.tailscale_system_interface_mtu,
            udp_timeout: &sec.tailscale_udp_timeout,
            detour,
            bind_interface: sec.bind_interface.trim(),
        }
    }

    #[cfg(feature = "server-inbounds")]
    pub(super) fn from_server(srv: &'a InboundServer) -> Self {
        Self {
            auth_key: &srv.tailscale_auth_key,
            control_url: &srv.tailscale_control_url,
            hostname: &srv.tailscale_hostname,
            ephemeral: srv.tailscale_ephemeral,
            accept_routes: srv.tailscale_accept_routes,
            exit_node: &srv.tailscale_use_exit_node,
            exit_node_allow_lan_access: srv.tailscale_exit_node_allow_lan_access,
            advertise_routes: &srv.tailscale_advertise_routes,
            advertise_exit_node: srv.tailscale_advertise_exit_node,
            relay_server_port: &srv.tailscale_relay_server_port,
            relay_server_static_endpoints: &srv.tailscale_relay_server_static_endpoints,
            system_interface: srv.tailscale_system_interface,
            system_interface_name: &srv.tailscale_system_interface_name,
            system_interface_mtu: &srv.tailscale_system_interface_mtu,
            udp_timeout: &srv.tailscale_udp_timeout,
            detour: "",
            bind_interface: "",
        }
    }
}

fn split_csv_list(items: &[String]) -> Vec<String> {
    items
        .iter()
        .flat_map(|item| item.split(','))
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(String::from)
        .collect()
}

fn resolve_tailscale_state_dir(ephemeral: bool, safe_id: &str) -> String {
    if crate::platform::is_entware() {
        let p = crate::platform::paths();
        let base = if ephemeral {
            &p.runtime_tmpfs_dir
        } else {
            &p.data_dir
        };
        format!(
            "{}/tailscale/{safe_id}",
            base.to_string_lossy()
                .replace('\\', "/")
                .trim_end_matches('/')
        )
    } else if ephemeral {
        format!("/var/run/tachyon/tailscale/{safe_id}")
    } else {
        format!("/etc/tachyon/tailscale/{safe_id}")
    }
}

pub(super) fn build_tailscale_endpoint_json(
    tag: &str,
    state_id: &str,
    is_server: bool,
    p: &TailscaleEndpointParams<'_>,
) -> Value {
    let safe_id = safe_tailscale_id(state_id);
    let state_dir = resolve_tailscale_state_dir(p.ephemeral, &safe_id);
    let ctrl = if p.control_url.trim().is_empty() {
        "https://controlplane.tailscale.com"
    } else {
        p.control_url.trim()
    };
    let hostname = if p.hostname.trim().is_empty() {
        format!("tachyon-{safe_id}")
    } else {
        p.hostname.trim().to_string()
    };
    let mut ep = Map::new();
    ep.insert("type".into(), json!("tailscale"));
    ep.insert("tag".into(), json!(tag));
    ep.insert("state_directory".into(), json!(state_dir));
    ep.insert("control_url".into(), json!(ctrl));
    ep.insert("hostname".into(), json!(hostname));
    if !p.auth_key.trim().is_empty() {
        ep.insert("auth_key".into(), json!(p.auth_key.trim()));
    }
    if !is_server || p.ephemeral {
        ep.insert("ephemeral".into(), json!(p.ephemeral));
    }
    if !is_server || p.accept_routes {
        ep.insert("accept_routes".into(), json!(p.accept_routes));
    }
    if !p.exit_node.trim().is_empty() {
        ep.insert("exit_node".into(), json!(p.exit_node.trim()));
    }
    if p.exit_node_allow_lan_access {
        ep.insert("exit_node_allow_lan_access".into(), json!(true));
    }
    let advertise_routes = split_csv_list(p.advertise_routes);
    if !advertise_routes.is_empty() {
        ep.insert("advertise_routes".into(), json!(advertise_routes));
    }
    if p.advertise_exit_node {
        ep.insert("advertise_exit_node".into(), json!(true));
    }
    if let Ok(port) = p.relay_server_port.trim().parse::<u16>()
        && port > 0
    {
        ep.insert("relay_server_port".into(), json!(port));
    }
    let relay_endpoints = split_csv_list(p.relay_server_static_endpoints);
    if !relay_endpoints.is_empty() {
        ep.insert(
            "relay_server_static_endpoints".into(),
            json!(relay_endpoints),
        );
    }
    if p.system_interface {
        ep.insert("system_interface".into(), json!(true));
        if !p.system_interface_name.trim().is_empty() {
            ep.insert(
                "system_interface_name".into(),
                json!(p.system_interface_name.trim()),
            );
        }
        if let Ok(mtu) = p.system_interface_mtu.trim().parse::<u32>()
            && mtu > 0
        {
            ep.insert("system_interface_mtu".into(), json!(mtu));
        }
    }
    if !p.udp_timeout.trim().is_empty() {
        ep.insert("udp_timeout".into(), json!(p.udp_timeout.trim()));
    }
    if !is_server {
        if !p.detour.trim().is_empty() {
            ep.insert("detour".into(), json!(p.detour.trim()));
        } else if !p.bind_interface.trim().is_empty() {
            ep.insert("bind_interface".into(), json!(p.bind_interface.trim()));
        }
    }
    Value::Object(ep)
}

pub(super) fn normalize_imported_tailscale_endpoint(
    mut val: Value,
    default_tag: &str,
    dns_overrides: Option<(bool, bool)>,
) -> (Value, TailscaleEndpointDnsMeta) {
    let mut ep_tag = default_tag.to_string();
    let mut accept_dns = true;
    let mut accept_default_resolvers = true;
    let mut advertise_exit_node = false;
    if let Some(obj) = val.as_object_mut() {
        if let Some(t) = obj
            .get("tag")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            ep_tag = t.to_string();
        } else {
            obj.insert("tag".into(), json!(ep_tag));
        }
        let json_accept_dns = obj
            .remove("accept_dns")
            .and_then(|v| v.as_bool())
            .unwrap_or(true);
        let json_accept_default_resolvers = obj
            .remove("accept_default_resolvers")
            .and_then(|v| v.as_bool())
            .unwrap_or(true);
        if let Some((ovr_dns, ovr_res)) = dns_overrides {
            accept_dns = ovr_dns;
            accept_default_resolvers = ovr_res;
        } else {
            accept_dns = json_accept_dns;
            accept_default_resolvers = json_accept_default_resolvers;
        }
        advertise_exit_node = obj
            .get("advertise_exit_node")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        if obj
            .get("auth_key")
            .and_then(Value::as_str)
            .is_some_and(|s| s.trim().is_empty())
        {
            obj.remove("auth_key");
        }
        if let Some(legacy_exit) = obj.remove("use_exit_node")
            && !obj.contains_key("exit_node")
            && let Some(s) = legacy_exit
                .as_str()
                .map(str::trim)
                .filter(|s| !s.is_empty())
        {
            obj.insert("exit_node".into(), json!(s));
        }
        let missing_state = obj
            .get("state_directory")
            .and_then(Value::as_str)
            .is_none_or(|s| s.trim().is_empty());
        if missing_state {
            let ephemeral = obj
                .get("ephemeral")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            obj.insert(
                "state_directory".into(),
                json!(resolve_tailscale_state_dir(
                    ephemeral,
                    &safe_tailscale_id(&ep_tag)
                )),
            );
        }
    }
    (
        val,
        TailscaleEndpointDnsMeta {
            ep_tag,
            is_server: false,
            accept_dns,
            accept_default_resolvers,
            advertise_exit_node,
        },
    )
}
