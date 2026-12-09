//! Interactive Telegram Bot menus and CRUD handlers for Tachyon Router.

use std::collections::{HashMap, HashSet};
use std::future::Future;
use std::net::IpAddr;
use std::pin::Pin;
use std::sync::Arc;

use serde_json::Value;

use crate::config_gen::{
    build_router_subscription_payload_from_snapshot, build_server_share_uri, build_server_wg_conf,
    compile_core_config, count_fptn_token_servers, decode_fptn_token_json_with_core_bin,
    expand_fptn_token_outbounds, normalize_fptn_token_input, parse_proxy_uri,
};
use crate::core_mgr::CoreManager;
use crate::crypto_gen::auto_configure_server;
use crate::store::{
    AppState, InboundClient, InboundServer, LiveTelemetry, OutboundSource, ParentalProfile,
    ParsedProxyNode, RouterStoreData, RoutingSection, ScheduleRule, unix_now_secs,
};
use crate::sys_info::{
    LanDevice, collect_dnsmasq_status, collect_host_info, count_open_fds, daemon_uptime_secs,
    detect_router_ips, discover_lan_devices, process_rss_bytes, sample_cpu_load_percent,
};

use super::{
    BotReply, PendingPromptKind, cb_btn, clear_chat_prompt, escape_html, inline_kb, is_ru,
    set_chat_prompt, tr,
};

const PER_PAGE: usize = 6;
const LISTS_PER_PAGE: usize = 8;

struct InboundServerListEntry {
    id: String,
    enabled: bool,
    label: String,
    protocol: String,
    listen_port: u16,
    client_count: usize,
}

impl From<&InboundServer> for InboundServerListEntry {
    fn from(server: &InboundServer) -> Self {
        Self {
            id: server.id.clone(),
            enabled: server.enabled,
            label: server.label.trim().to_owned(),
            protocol: server.protocol.clone(),
            listen_port: server.listen_port,
            client_count: server.clients.len(),
        }
    }
}

impl InboundServerListEntry {
    fn display_name(&self) -> &str {
        if self.label.is_empty() {
            &self.id
        } else {
            &self.label
        }
    }
}

struct OutboundSourceListEntry {
    id: String,
    enabled: bool,
    name: String,
    source_type: String,
    node_count: usize,
    used_bytes: u64,
    total_bytes: u64,
}

impl From<&OutboundSource> for OutboundSourceListEntry {
    fn from(source: &OutboundSource) -> Self {
        Self {
            id: source.id.clone(),
            enabled: source.enabled,
            name: source.name.trim().to_owned(),
            source_type: source.source_type.clone(),
            node_count: if !source.cached_nodes.is_empty() {
                source.cached_nodes.len()
            } else {
                source.proxy_links.len()
            },
            used_bytes: source
                .sub_upload_bytes
                .saturating_add(source.sub_download_bytes),
            total_bytes: source.sub_total_bytes,
        }
    }
}

impl OutboundSourceListEntry {
    fn display_name(&self) -> &str {
        if self.name.is_empty() {
            &self.id
        } else {
            &self.name
        }
    }

    fn quota_label(&self) -> String {
        if self.total_bytes > 0 {
            format!(
                " | {}/{}",
                fmt_bytes(self.used_bytes),
                fmt_bytes(self.total_bytes)
            )
        } else {
            String::new()
        }
    }
}

struct RoutingSectionListEntry {
    id: String,
    enabled: bool,
    label: String,
    connection_type: String,
    active_selected_tag: String,
    desync_preset: String,
    list_count: usize,
    domain_count: usize,
}

struct ParentalProfileListEntry {
    id: String,
    enabled: bool,
    label: String,
    device_ip_count: usize,
    safe_search: bool,
    block_doh: bool,
    daily_quota_minutes: u32,
    used_minutes_today: u32,
}

impl From<&ParentalProfile> for ParentalProfileListEntry {
    fn from(profile: &ParentalProfile) -> Self {
        Self {
            id: profile.id.clone(),
            enabled: profile.enabled,
            label: profile.label.trim().to_owned(),
            device_ip_count: profile.device_ips.len(),
            safe_search: profile.safe_search,
            block_doh: profile.block_doh,
            daily_quota_minutes: profile.daily_quota_minutes,
            used_minutes_today: profile.used_minutes_today,
        }
    }
}

impl ParentalProfileListEntry {
    fn display_name(&self) -> &str {
        if self.label.is_empty() {
            &self.id
        } else {
            &self.label
        }
    }

    fn quota_label(&self) -> String {
        if self.daily_quota_minutes > 0 {
            format!("{}/{}m", self.used_minutes_today, self.daily_quota_minutes)
        } else {
            "-".to_owned()
        }
    }
}
struct ScheduleListEntry {
    id: String,
    enabled: bool,
    label: String,
    action: String,
    start_time: String,
    end_time: String,
    days: String,
}

impl From<&ScheduleRule> for ScheduleListEntry {
    fn from(schedule: &ScheduleRule) -> Self {
        Self {
            id: schedule.id.clone(),
            enabled: schedule.enabled,
            label: schedule.label.trim().to_owned(),
            action: schedule.action.clone(),
            start_time: schedule.start_time.clone(),
            end_time: schedule.end_time.clone(),
            days: schedule.days.join(","),
        }
    }
}

impl ScheduleListEntry {
    fn display_name(&self) -> &str {
        if self.label.is_empty() {
            &self.id
        } else {
            &self.label
        }
    }

    fn action_label(&self) -> &str {
        if self.action.is_empty() {
            "block"
        } else {
            &self.action
        }
    }

    fn window_label(&self) -> String {
        format!(
            "{}-{}",
            if self.start_time.is_empty() {
                "00:00"
            } else {
                &self.start_time
            },
            if self.end_time.is_empty() {
                "23:59"
            } else {
                &self.end_time
            }
        )
    }
}

struct ServerClientListEntry {
    index: usize,
    enabled: bool,
    display_name: String,
    up: u64,
    down: u64,
}

impl ServerClientListEntry {
    fn from_client(index: usize, client: &InboundClient) -> Self {
        let display_name = if !client.name.trim().is_empty() {
            client.name.trim().to_owned()
        } else if !client.id.trim().is_empty() {
            client.id.trim().to_owned()
        } else {
            "client".to_owned()
        };

        Self {
            index,
            enabled: client.enabled,
            display_name,
            up: client.up,
            down: client.down,
        }
    }
}

struct ServerClientsViewSnapshot {
    ru: bool,
    server_id: String,
    server_label: String,
    client_count: usize,
    safe_page: usize,
    total_pages: usize,
    clients: Vec<ServerClientListEntry>,
}

impl ServerClientsViewSnapshot {
    fn from_server(server: &InboundServer, page: usize, ru: bool) -> Self {
        let (safe_page, total_pages, start, end) = paginate(server.clients.len(), page, PER_PAGE);
        let clients = server.clients[start..end]
            .iter()
            .enumerate()
            .map(|(offset, client)| ServerClientListEntry::from_client(start + offset, client))
            .collect();

        Self {
            ru,
            server_id: server.id.clone(),
            server_label: server.label.clone(),
            client_count: server.clients.len(),
            safe_page,
            total_pages,
            clients,
        }
    }
}

struct ServerDetailViewSnapshot {
    id: String,
    enabled: bool,
    label: String,
    protocol: String,
    listen_port: u16,
    security: String,
    public_host: String,
    routing_mode: String,
    client_count: usize,
}

impl From<&InboundServer> for ServerDetailViewSnapshot {
    fn from(server: &InboundServer) -> Self {
        Self {
            id: server.id.clone(),
            enabled: server.enabled,
            label: server.label.clone(),
            protocol: server.protocol.clone(),
            listen_port: server.listen_port,
            security: server.security.clone(),
            public_host: server.public_host.clone(),
            routing_mode: server.routing_mode.clone(),
            client_count: server.clients.len(),
        }
    }
}

impl ServerDetailViewSnapshot {
    fn display_name(&self) -> &str {
        if self.label.trim().is_empty() {
            &self.id
        } else {
            self.label.trim()
        }
    }

    fn security_label(&self) -> &str {
        if self.security.is_empty() {
            "none"
        } else {
            &self.security
        }
    }

    fn routing_mode_label(&self) -> &str {
        if self.routing_mode.is_empty() {
            "rules"
        } else {
            &self.routing_mode
        }
    }
}

struct GuestModeViewSnapshot {
    ru: bool,
    enabled: bool,
    mode: String,
    isolate_lan: bool,
    block_router_admin: bool,
    guest_device_count: usize,
    trusted_device_count: usize,
    bandwidth_limit_mbps: u32,
    daily_time_limit: u32,
}

const COMMUNITY_LIST_CATALOG: &[&str] = &[
    "youtube",
    "discord",
    "telegram",
    "openai",
    "anthropic",
    "google_ai",
    "github",
    "instagram",
    "facebook",
    "twitter",
    "twitch",
    "spotify",
    "netflix",
    "tiktok",
    "steam",
    "russia_outside",
    "ru_blocked_all",
    "geoblock",
    "ads_hagezi_pro",
];

const SECTION_MODES: &[&str] = &[
    "proxy",
    "desync",
    "wdtt",
    "fptn",
    "tailscale",
    "direct",
    "block",
];

const DESYNC_PRESETS: &[(&str, &str, &str)] = &[
    ("adaptive", "Adaptive Auto", "Adaptive Auto"),
    ("russia_youtube_tlsrec", "YouTube TLSRec", "YouTube TLSRec"),
    ("russia_discord", "Discord Preset", "Discord Preset"),
    ("aggressive", "Aggressive", "Aggressive"),
    ("soft", "Soft", "Soft"),
];

const SERVER_PROTOCOLS: &[&str] = &[
    "vless",
    "hysteria2",
    "tuic",
    "shadowsocks",
    "awg",
    "wireguard",
    "trojan",
    "mtproto",
    "anytls",
    "tewfai",
];

type BoxBotFuture<'a> = Pin<Box<dyn Future<Output = BotReply> + Send + 'a>>;

pub(crate) async fn try_handle_menu(
    cmd: &str,
    arg: &str,
    chat_id: i64,
    state: &Arc<AppState>,
    core: &Arc<CoreManager>,
) -> Option<BotReply> {
    let fut = dispatch_menu_system(cmd, chat_id, state, core)
        .or_else(|| dispatch_menu_fleet(cmd, arg, chat_id, state))
        .or_else(|| dispatch_menu_sections(cmd, arg, chat_id, state, core))
        .or_else(|| dispatch_menu_sources(cmd, arg, chat_id, state, core))
        .or_else(|| dispatch_menu_servers(cmd, arg, state, core))
        .or_else(|| dispatch_menu_lan(cmd, arg, state, core))?;
    Some(fut.await)
}

fn dispatch_menu_fleet<'a>(
    cmd: &'a str,
    arg: &'a str,
    chat_id: i64,
    state: &'a Arc<AppState>,
) -> Option<BoxBotFuture<'a>> {
    match cmd {
        "/routers" => Some(Box::pin(super::fleet::handle_routers_command(
            arg, chat_id, state,
        ))),
        "flt_list" => {
            clear_chat_prompt(chat_id);
            let page = parse_usize_or(arg, 0);
            Some(Box::pin(super::fleet::render_fleet_overview(
                state, page, None,
            )))
        }
        "flt_view" => {
            clear_chat_prompt(chat_id);
            Some(Box::pin(super::fleet::render_router_detail(
                state,
                arg.trim(),
                None,
            )))
        }
        "flt_add" => Some(Box::pin(super::fleet::start_add_router_prompt(
            chat_id, state,
        ))),
        "flt_tog" => {
            clear_chat_prompt(chat_id);
            Some(Box::pin(super::fleet::toggle_router_enabled(
                state,
                arg.trim(),
            )))
        }
        "flt_del_ask" => {
            clear_chat_prompt(chat_id);
            Some(Box::pin(super::fleet::render_router_action_confirm(
                state,
                arg.trim(),
                super::fleet::FleetConfirmAction::RemoveRouter,
            )))
        }
        "flt_del_ok" => {
            clear_chat_prompt(chat_id);
            Some(Box::pin(super::fleet::execute_router_action_confirmed(
                state,
                arg.trim(),
                super::fleet::FleetConfirmAction::RemoveRouter,
            )))
        }
        _ => None,
    }
}

fn dispatch_menu_system<'a>(
    cmd: &'a str,
    chat_id: i64,
    state: &'a Arc<AppState>,
    core: &'a Arc<CoreManager>,
) -> Option<BoxBotFuture<'a>> {
    match cmd {
        "/start" | "/menu" | "/help" | "menu" => {
            clear_chat_prompt(chat_id);
            Some(Box::pin(render_main_menu(state)))
        }
        "/status" | "/sysinfo" | "/core" => Some(Box::pin(render_system_status(state, None))),
        "/start_core" | "sys_start" => Some(Box::pin(handle_sys_action("start", state, core))),
        "/stop_core" | "sys_stop" => Some(Box::pin(handle_sys_action("stop", state, core))),
        "/restart" | "/reload" | "sys_reload" => {
            Some(Box::pin(handle_sys_action("reload", state, core)))
        }
        "/trim_ram" | "sys_trim" => Some(Box::pin(handle_sys_action("trim", state, core))),
        "/close_conns" | "sys_close_conns" => {
            Some(Box::pin(handle_sys_action("close_conns", state, core)))
        }
        "/watchdog" | "sys_toggle_wd" => Some(Box::pin(handle_sys_toggle("wd", state, core))),
        "sys_toggle_sqm" => Some(Box::pin(handle_sys_toggle("sqm", state, core))),
        "sys_toggle_fakeip" => Some(Box::pin(handle_sys_toggle("fakeip", state, core))),
        _ => None,
    }
}

fn dispatch_menu_sections<'a>(
    cmd: &'a str,
    arg: &'a str,
    chat_id: i64,
    state: &'a Arc<AppState>,
    core: &'a Arc<CoreManager>,
) -> Option<BoxBotFuture<'a>> {
    if let Some(rest) = cmd.strip_prefix("srv:select:") {
        let full = if arg.is_empty() {
            rest.to_string()
        } else {
            format!("{rest} {arg}")
        };
        if let Some((sec_id, tag)) = full.split_once(':') {
            let sec_owned = sec_id.trim().to_string();
            let tag_owned = tag.trim().to_string();
            return Some(Box::pin(async move {
                handle_sec_pick(&sec_owned, &tag_owned, state, core).await
            }));
        }
        return None;
    }

    if let Some(sec_id) = cmd.strip_prefix("rule:toggle:") {
        return Some(Box::pin(handle_sec_toggle(sec_id.trim(), state, core)));
    }

    match cmd {
        "/sections" | "/sec" | "/rules" => Some(Box::pin(render_sections_list(state, 0, None))),
        "/fptn" => Some(Box::pin(handle_fptn_shortcut(state))),
        "sec_list" => {
            let page = parse_usize_or(arg, 0);
            Some(Box::pin(render_sections_list(state, page, None)))
        }
        "sec_view" => Some(Box::pin(render_section_view(state, core, arg.trim(), None))),
        "sec_tog" => Some(Box::pin(handle_sec_toggle(arg.trim(), state, core))),
        "sec_up" => Some(Box::pin(handle_sec_move(arg.trim(), -1, state, core))),
        "sec_dn" => Some(Box::pin(handle_sec_move(arg.trim(), 1, state, core))),
        "sec_modes" => Some(Box::pin(render_section_modes(state, arg.trim()))),
        "sec_mode" => {
            let (sec_id, mode) = split_pair(arg);
            Some(Box::pin(handle_sec_mode(sec_id, mode, state, core)))
        }
        "sec_nodes" => {
            let (sec_id, page) = split_id_page(arg);
            Some(Box::pin(render_section_nodes(
                state, core, sec_id, page, None,
            )))
        }
        "sec_pick" => {
            let (sec_id, tag) = split_pair(arg);
            Some(Box::pin(handle_sec_pick(sec_id, tag, state, core)))
        }
        "sec_desyncs" => Some(Box::pin(render_section_desyncs(state, arg.trim()))),
        "sec_desync" => {
            let (sec_id, preset) = split_pair(arg);
            Some(Box::pin(handle_sec_desync(sec_id, preset, state, core)))
        }
        "sec_conds" => {
            let (sec_id, page) = split_id_page(arg);
            Some(Box::pin(render_section_conditions(
                state, sec_id, page, None,
            )))
        }
        "sec_cond_tog" => {
            let (sec_id, cond_id) = split_pair(arg);
            Some(Box::pin(handle_sec_cond_toggle(
                sec_id, cond_id, state, core,
            )))
        }
        "sec_lists" => {
            let (sec_id, page) = split_id_page(arg);
            Some(Box::pin(render_section_lists(state, sec_id, page, None)))
        }
        "sec_list_tog" => {
            let (sec_id, list_id) = split_pair(arg);
            Some(Box::pin(handle_sec_list_toggle(
                sec_id, list_id, state, core,
            )))
        }
        "sec_add_dom" => Some(Box::pin(prompt_section_input(
            chat_id,
            state,
            arg.trim(),
            SectionPromptMode::AddDomain,
        ))),
        "sec_rm_dom" => Some(Box::pin(prompt_section_input(
            chat_id,
            state,
            arg.trim(),
            SectionPromptMode::RemoveDomain,
        ))),
        "sec_add_ip" => Some(Box::pin(prompt_section_input(
            chat_id,
            state,
            arg.trim(),
            SectionPromptMode::AddIp,
        ))),
        "sec_fptn" => Some(Box::pin(prompt_section_input(
            chat_id,
            state,
            arg.trim(),
            SectionPromptMode::UpdateFptn,
        ))),
        _ => None,
    }
}

#[inline(never)]
fn handle_import_subscription_or_uri_boxed<'a>(
    input: &'a str,
    chat_id: i64,
    state: &'a Arc<AppState>,
    core: &'a Arc<CoreManager>,
) -> BoxBotFuture<'a> {
    Box::pin(handle_import_subscription_or_uri(
        input, chat_id, state, core,
    ))
}

#[inline(never)]
fn menu_commit_and_sync_boxed<'a>(
    state: &'a Arc<AppState>,
    candidate: Box<RouterStoreData>,
) -> std::pin::Pin<Box<dyn Future<Output = anyhow::Result<()>> + Send + 'a>> {
    Box::pin(commit_and_sync_tg_tx_boxed(state, candidate))
}

#[inline(never)]
fn menu_refresh_sub_boxed<'a>(
    core: &'a Arc<CoreManager>,
    sid: &'a str,
) -> std::pin::Pin<Box<dyn Future<Output = anyhow::Result<usize>> + Send + 'a>> {
    Box::pin(core.refresh_subscription_source(sid))
}

#[inline(never)]
fn menu_apply_or_reload_boxed<'a>(
    core: &'a Arc<CoreManager>,
) -> std::pin::Pin<Box<dyn Future<Output = anyhow::Result<()>> + Send + 'a>> {
    Box::pin(core.apply_or_reload())
}

#[inline(never)]
fn menu_render_source_view_boxed<'a>(
    state: &'a Arc<AppState>,
    src_id: &'a str,
    page: usize,
    notice: Option<String>,
) -> BoxBotFuture<'a> {
    Box::pin(render_source_view(state, src_id, page, notice))
}

#[inline(never)]
fn menu_render_sources_list_boxed<'a>(
    state: &'a Arc<AppState>,
    page: usize,
    notice: Option<String>,
) -> BoxBotFuture<'a> {
    Box::pin(render_sources_list(state, page, notice))
}

fn dispatch_menu_sources<'a>(
    cmd: &'a str,
    arg: &'a str,
    chat_id: i64,
    state: &'a Arc<AppState>,
    core: &'a Arc<CoreManager>,
) -> Option<BoxBotFuture<'a>> {
    match cmd {
        "/sources" | "/subs" | "/outbounds" => Some(Box::pin(render_sources_list(state, 0, None))),
        "/ping" | "src_ping" => Some(Box::pin(handle_ping_all(state, core))),
        "src_list" => {
            let page = parse_usize_or(arg, 0);
            Some(Box::pin(render_sources_list(state, page, None)))
        }
        "src_view" => {
            let (src_id, page) = split_id_page(arg);
            Some(Box::pin(render_source_view(state, src_id, page, None)))
        }
        "src_refresh" => Some(Box::pin(handle_src_refresh(arg.trim(), state, core))),
        "src_refresh_all" => Some(Box::pin(handle_src_refresh("", state, core))),
        "src_tog" => Some(Box::pin(handle_src_toggle(arg.trim(), state, core))),
        "src_del" => Some(Box::pin(render_source_delete_confirm(state, arg.trim()))),
        "src_del_ok" => Some(Box::pin(handle_src_delete(arg.trim(), state, core))),
        "src_add" => Some(Box::pin(prompt_add_source(chat_id, state))),
        "src_fptn" => Some(Box::pin(prompt_source_fptn_input(
            chat_id,
            state,
            arg.trim(),
        ))),
        "src_warp" => Some(Box::pin(handle_src_warp(state, core))),
        "src_exit" => Some(Box::pin(handle_src_exit(arg.trim(), state, core))),
        "quick_add_uri" => Some(handle_import_subscription_or_uri_boxed(
            arg, chat_id, state, core,
        )),
        _ => None,
    }
}

fn dispatch_menu_servers<'a>(
    cmd: &'a str,
    arg: &'a str,
    state: &'a Arc<AppState>,
    core: &'a Arc<CoreManager>,
) -> Option<BoxBotFuture<'a>> {
    match cmd {
        "/servers" | "/srv" => Some(Box::pin(render_servers_list(state, 0, None))),
        "srv_list" => {
            let page = parse_usize_or(arg, 0);
            Some(Box::pin(render_servers_list(state, page, None)))
        }
        "srv_view" => Some(Box::pin(render_server_view(state, arg.trim(), None))),
        "srv_tog" => Some(Box::pin(handle_srv_toggle(arg.trim(), state, core))),
        "srv_uri" => Some(Box::pin(handle_srv_uri(arg.trim(), state))),
        "srv_wg" => Some(Box::pin(handle_srv_wg(arg.trim(), state))),
        "srv_sub" => Some(Box::pin(handle_srv_sub(state))),
        "srv_new_menu" => Some(Box::pin(render_server_new_menu(state))),
        "srv_create" => Some(Box::pin(handle_srv_create(arg.trim(), state, core))),
        "srv_clients" => {
            let (srv_id, page) = split_id_page(arg);
            Some(Box::pin(render_server_clients(state, srv_id, page, None)))
        }
        "srv_client_tog" => {
            let (srv_id, idx_str) = split_id_last(arg);
            let idx = parse_usize_or(idx_str, usize::MAX);
            Some(Box::pin(handle_srv_client_toggle(srv_id, idx, state, core)))
        }
        _ => None,
    }
}

fn dispatch_menu_lan<'a>(
    cmd: &'a str,
    arg: &'a str,
    state: &'a Arc<AppState>,
    core: &'a Arc<CoreManager>,
) -> Option<BoxBotFuture<'a>> {
    match cmd {
        "/devices" => Some(Box::pin(render_devices_list(state, 0, None))),
        "/wol" => Some(Box::pin(handle_wol_command(arg.trim(), state, core))),
        "dev_list" => {
            let page = parse_usize_or(arg, 0);
            Some(Box::pin(render_devices_list(state, page, None)))
        }
        "dev_view" => Some(Box::pin(render_device_view(state, arg.trim(), None))),
        "dev_sec" => {
            let (ip, sec_arg) = split_pair(arg);
            Some(Box::pin(handle_dev_section(ip, sec_arg, state, core)))
        }
        "dev_block" => Some(Box::pin(handle_dev_block(arg.trim(), state, core))),
        "dev_wol" => Some(Box::pin(handle_dev_wol(arg.trim(), state, core))),
        "/parental" | "par_list" => {
            let page = parse_usize_or(arg, 0);
            Some(Box::pin(render_parental_list(state, page, None)))
        }
        "par_tog" => Some(Box::pin(handle_parental_toggle(arg.trim(), state, core))),
        "/guest" | "guest_view" => Some(Box::pin(render_guest_view(state, None))),
        "guest_tog" => Some(Box::pin(handle_guest_toggle(false, state, core))),
        "guest_iso" => Some(Box::pin(handle_guest_toggle(true, state, core))),
        "/schedules" | "sched_list" => {
            let page = parse_usize_or(arg, 0);
            Some(Box::pin(render_schedules_list(state, page, None)))
        }
        "sched_tog" => Some(Box::pin(handle_schedule_toggle(arg.trim(), state, core))),
        _ => None,
    }
}

pub(crate) async fn handle_menu_prompt(
    kind: PendingPromptKind,
    input: &str,
    chat_id: i64,
    state: &Arc<AppState>,
    core: &Arc<CoreManager>,
) -> Option<BotReply> {
    let fut: BoxBotFuture<'_> =
        match kind {
            PendingPromptKind::AddDomainToSection { sec_id } => Box::pin(async move {
                handle_add_domain_prompt(&sec_id, input, chat_id, state, core).await
            }),
            PendingPromptKind::RemoveDomainFromSection { sec_id } => Box::pin(async move {
                handle_remove_domain_prompt(&sec_id, input, chat_id, state, core).await
            }),
            PendingPromptKind::AddIpToSection { sec_id } => {
                Box::pin(
                    async move { handle_add_ip_prompt(&sec_id, input, chat_id, state, core).await },
                )
            }
            PendingPromptKind::UpdateFptnToken { sec_id } => Box::pin(async move {
                handle_update_fptn_prompt(&sec_id, input, chat_id, state, core).await
            }),
            PendingPromptKind::UpdateSourceFptnToken { src_id } => Box::pin(async move {
                handle_update_source_fptn_prompt(&src_id, input, chat_id, state, core).await
            }),
            PendingPromptKind::AddSubscriptionOrUri => {
                handle_import_subscription_or_uri_boxed(input, chat_id, state, core)
            }
            kind @ (PendingPromptKind::FleetAddName
            | PendingPromptKind::FleetAddUrl { .. }
            | PendingPromptKind::FleetAddToken { .. }) => {
                return Box::pin(super::fleet::handle_fleet_prompt(
                    kind, input, chat_id, state,
                ))
                .await;
            }
            _ => return None,
        };
    Some(fut.await)
}

async fn handle_sys_action(
    action: &str,
    state: &Arc<AppState>,
    core: &Arc<CoreManager>,
) -> BotReply {
    let ru = current_is_ru(state).await;
    let note = match action {
        "start" => match Box::pin(core.start()).await {
            Ok(()) => tr(ru, "[OK] Ядро запущено", "[OK] Core started").to_string(),
            Err(e) => format!("[ERR] {}", escape_html(&e.to_string())),
        },
        "stop" => match Box::pin(core.stop()).await {
            Ok(()) => tr(ru, "[OK] Ядро остановлено", "[OK] Core stopped").to_string(),
            Err(e) => format!("[ERR] {}", escape_html(&e.to_string())),
        },
        "reload" => match Box::pin(core.apply_or_reload()).await {
            Ok(()) => tr(ru, "[OK] Конфигурация применена", "[OK] Core reloaded").to_string(),
            Err(e) => format!("[ERR] {}", escape_html(&e.to_string())),
        },
        "trim" => {
            match Box::pin(core.clash_request("POST", "/tachyon/memory/trim", Some("{}"))).await {
                Ok(_) => tr(
                    ru,
                    "[OK] Запрос очистки памяти отправлен",
                    "[OK] Memory trim requested",
                )
                .to_string(),
                Err(e) => format!("[!] {}", escape_html(&e.to_string())),
            }
        }
        "close_conns" => match Box::pin(core.clash_request("DELETE", "/connections", None)).await {
            Ok(_) => tr(
                ru,
                "[OK] Активные соединения закрыты",
                "[OK] Active connections closed",
            )
            .to_string(),
            Err(e) => format!("[!] {}", escape_html(&e.to_string())),
        },
        _ => String::new(),
    };
    Box::pin(render_system_status(state, Some(note))).await
}

async fn prompt_add_source(chat_id: i64, state: &Arc<AppState>) -> BotReply {
    let ru = current_is_ru(state).await;
    set_chat_prompt(chat_id, PendingPromptKind::AddSubscriptionOrUri);
    let kb = inline_kb(vec![vec![cb_btn(tr(ru, "Отмена", "Cancel"), "src_list 0")]]);
    BotReply::with_kb(
        tr(
            ru,
            "<b>Добавить подписку или URI</b>\n\nОтправьте HTTPS-ссылку подписки, URI (<code>vless://</code>, <code>vmess://</code>, <code>trojan://</code>, <code>ss://</code>, <code>hy2://</code>, <code>awg://</code>, <code>wg://</code>), токен FPTN (<code>fptn://</code>, <code>fptnb://</code>, JSON) или <code>.fptn</code>-файл.\nДля отмены: /cancel",
            "<b>Add Subscription or URI</b>\n\nSend an HTTPS subscription URL, URI lines (<code>vless://</code>, <code>vmess://</code>, <code>trojan://</code>, <code>ss://</code>, <code>hy2://</code>, <code>awg://</code>, <code>wg://</code>), an FPTN token (<code>fptn://</code>, <code>fptnb://</code>, JSON), or a <code>.fptn</code> file.\nSend /cancel to abort.",
        ),
        kb,
    )
}

async fn current_is_ru(state: &Arc<AppState>) -> bool {
    let d = state.data.read().await;
    is_ru(&d)
}

fn format_reload_warn(warn: Option<String>) -> String {
    warn.map(|w| format!("\n[WARN] {}", escape_html(&w)))
        .unwrap_or_default()
}

async fn commit_and_sync_tg_tx_boxed(
    state: &Arc<AppState>,
    candidate: Box<RouterStoreData>,
) -> anyhow::Result<()> {
    super::commit_store_and_publish(state, candidate, "save").await
}

async fn commit_and_sync_tg_tx(
    state: &Arc<AppState>,
    candidate: Box<RouterStoreData>,
) -> anyhow::Result<()> {
    commit_and_sync_tg_tx_boxed(state, candidate).await
}

#[inline(never)]
fn commit_and_reload_with_warning_boxed<'a>(
    state: &'a Arc<AppState>,
    core: &'a Arc<CoreManager>,
    candidate: Box<RouterStoreData>,
) -> std::pin::Pin<Box<dyn std::future::Future<Output = anyhow::Result<Option<String>>> + Send + 'a>>
{
    Box::pin(async move {
        commit_and_sync_tg_tx_boxed(state, candidate).await?;
        match Box::pin(core.apply_or_reload()).await {
            Ok(()) => Ok(None),
            Err(e) => Ok(Some(e.to_string())),
        }
    })
}

async fn commit_and_reload_with_warning(
    state: &Arc<AppState>,
    core: &Arc<CoreManager>,
    candidate: Box<RouterStoreData>,
) -> anyhow::Result<Option<String>> {
    commit_and_reload_with_warning_boxed(state, core, candidate).await
}

#[inline(never)]
fn commit_and_reload<'a>(
    state: &'a Arc<AppState>,
    core: &'a Arc<CoreManager>,
    candidate: Box<RouterStoreData>,
) -> std::pin::Pin<Box<dyn std::future::Future<Output = anyhow::Result<()>> + Send + 'a>> {
    Box::pin(async move {
        commit_and_sync_tg_tx_boxed(state, candidate).await?;
        let _ = Box::pin(core.apply_or_reload()).await;
        Ok(())
    })
}

fn parse_usize_or(raw: &str, default_val: usize) -> usize {
    raw.trim().parse::<usize>().unwrap_or(default_val)
}

fn split_pair(arg: &str) -> (&str, &str) {
    match arg.trim().split_once(char::is_whitespace) {
        Some((a, b)) => (a.trim(), b.trim()),
        None => (arg.trim(), ""),
    }
}

fn split_id_last(arg: &str) -> (&str, &str) {
    match arg.trim().rsplit_once(char::is_whitespace) {
        Some((a, b)) => (a.trim(), b.trim()),
        None => (arg.trim(), ""),
    }
}

fn split_id_page(arg: &str) -> (&str, usize) {
    let trimmed = arg.trim();
    if let Some((head, tail)) = trimmed.rsplit_once(char::is_whitespace)
        && let Ok(page) = tail.trim().parse::<usize>()
    {
        return (head.trim(), page);
    }
    (trimmed, 0)
}

fn paginate(total: usize, page: usize, per_page: usize) -> (usize, usize, usize, usize) {
    let per = per_page.max(1);
    let total_pages = total.div_ceil(per).max(1);
    let safe_page = page.min(total_pages - 1);
    let start = safe_page * per;
    let end = (start + per).min(total);
    (safe_page, total_pages, start, end)
}

fn add_pagination_row(
    rows: &mut Vec<Vec<Value>>,
    cmd_prefix: &str,
    page: usize,
    total_pages: usize,
) {
    if total_pages <= 1 {
        return;
    }
    let mut nav = Vec::new();
    if page > 0 {
        nav.push(cb_btn("<<", &format!("{cmd_prefix} {}", page - 1)));
    }
    nav.push(cb_btn(
        &format!("{}/{}", page + 1, total_pages),
        &format!("{cmd_prefix} {page}"),
    ));
    if page + 1 < total_pages {
        nav.push(cb_btn(">>", &format!("{cmd_prefix} {}", page + 1)));
    }
    rows.push(nav);
}

fn fmt_bytes(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = 1024.0 * 1024.0;
    const GB: f64 = 1024.0 * 1024.0 * 1024.0;
    let b = bytes as f64;
    if b >= GB {
        format!("{:.2} GB", b / GB)
    } else if b >= MB {
        format!("{:.1} MB", b / MB)
    } else if b >= KB {
        format!("{:.1} KB", b / KB)
    } else {
        format!("{bytes} B")
    }
}

fn fmt_bps(bps: u64) -> String {
    format!("{}/s", fmt_bytes(bps))
}

fn fmt_duration(secs: u64) -> String {
    let days = secs / 86400;
    let hrs = (secs % 86400) / 3600;
    let mins = (secs % 3600) / 60;
    let rem = secs % 60;
    if days > 0 {
        format!("{days}d {hrs}h {mins}m")
    } else if hrs > 0 {
        format!("{hrs}h {mins}m")
    } else if mins > 0 {
        format!("{mins}m {rem}s")
    } else {
        format!("{rem}s")
    }
}

fn status_badge(on: bool) -> &'static str {
    if on { "[ON]" } else { "[OFF]" }
}

fn unique_id(prefix: &str, existing: &[String]) -> String {
    let ts = unix_now_secs();
    let base = format!("{prefix}_{ts}");
    if !existing.iter().any(|x| x == &base) {
        return base;
    }
    for i in 1..1000usize {
        let cand = format!("{base}_{i}");
        if !existing.iter().any(|x| x == &cand) {
            return cand;
        }
    }
    format!("{base}_x")
}

fn sanitize_url_host(url: &str) -> String {
    let trimmed = url.trim();
    let no_scheme = trimmed
        .strip_prefix("https://")
        .or_else(|| trimmed.strip_prefix("http://"))
        .unwrap_or(trimmed);
    let host = no_scheme
        .split(['/', '?', '#'])
        .next()
        .unwrap_or("subscription");
    if host.is_empty() {
        "subscription".to_string()
    } else {
        host.to_string()
    }
}

fn count_conntrack_entries() -> usize {
    for p in ["/proc/net/nf_conntrack", "/proc/net/ip_conntrack"] {
        if let Ok(raw) = std::fs::read_to_string(p) {
            return raw.lines().filter(|l| !l.trim().is_empty()).count();
        }
    }
    0
}

// =========================================================================
// 1. Main Menu
// =========================================================================

async fn render_main_menu(state: &Arc<AppState>) -> BotReply {
    state.touch_telemetry_access();
    let (ru, sec_on, sec_total, src_on, src_total, srv_on, srv_total) = {
        let data = state.data.read().await;
        (
            is_ru(&data),
            data.sections
                .iter()
                .filter(|section| section.enabled)
                .count(),
            data.sections.len(),
            data.outbound_sources
                .iter()
                .filter(|source| source.enabled)
                .count(),
            data.outbound_sources.len(),
            data.servers.iter().filter(|server| server.enabled).count(),
            data.servers.len(),
        )
    };
    let (core_running, core_version, core_uptime_secs, active_connections) = {
        let live = state.live.read().await;
        (
            live.core_running,
            live.core_version.clone(),
            live.core_uptime_secs,
            live.active_connections,
        )
    };
    let sys = collect_host_info();
    let cpu = sample_cpu_load_percent();
    let core_ver = if core_version.is_empty() {
        "-"
    } else {
        core_version.as_str()
    };

    let text = format!(
        "<b>{}</b>\n\
         <pre>{}: {} ({})\n\
         {}: {} | CPU: {}%\n\
         RAM: {}/{} MB | {}: {}\n\
         {}: {}/{} | {}: {}/{} | {}: {}/{}</pre>",
        tr(
            ru,
            "Tachyon Router — Панель управления",
            "Tachyon Router — Control Panel"
        ),
        tr(ru, "Ядро", "Core"),
        status_badge(core_running),
        escape_html(core_ver),
        tr(ru, "Аптайм", "Uptime"),
        fmt_duration(if core_running {
            core_uptime_secs
        } else {
            sys.host_uptime_secs
        }),
        cpu,
        if sys.mem_avail_unknown || sys.mem_total_bytes == 0 {
            "n/a".to_string()
        } else {
            sys.memory_used_mb.to_string()
        },
        if sys.mem_total_bytes == 0 {
            "n/a".to_string()
        } else {
            sys.memory_total_mb.to_string()
        },
        tr(ru, "Сессии", "Sessions"),
        active_connections,
        tr(ru, "Секции", "Sections"),
        sec_on,
        sec_total,
        tr(ru, "Источники", "Sources"),
        src_on,
        src_total,
        tr(ru, "Серверы", "Servers"),
        srv_on,
        srv_total,
    );

    let kb = inline_kb(vec![
        vec![
            cb_btn(tr(ru, "Система и ядро", "System & Core"), "/core"),
            cb_btn(tr(ru, "Секции маршрутов", "Routing Sections"), "/sections"),
        ],
        vec![
            cb_btn(tr(ru, "Источники и узлы", "Sources & Nodes"), "/sources"),
            cb_btn(tr(ru, "VPN-серверы", "VPN Servers"), "/servers"),
        ],
        vec![
            cb_btn(tr(ru, "Устройства LAN", "LAN Devices"), "/devices"),
            cb_btn(tr(ru, "Родители", "Parental"), "/parental"),
        ],
        vec![
            cb_btn(tr(ru, "Гостевой Wi-Fi", "Guest Wi-Fi"), "/guest"),
            cb_btn(tr(ru, "Расписание", "Schedules"), "/schedules"),
        ],
        vec![
            cb_btn(tr(ru, "Диагностика", "Doctor"), "/doctor"),
            cb_btn(tr(ru, "Трассировка", "Trace Route"), "/trace"),
        ],
        vec![
            cb_btn(tr(ru, "Подбор Desync", "Desync Fuzzer"), "/fuzzer"),
            cb_btn(tr(ru, "Обновления", "Updates"), "/updates"),
        ],
        vec![
            cb_btn(tr(ru, "Роутеры", "Routers"), "/routers"),
            cb_btn(tr(ru, "Переключатели", "Quick Toggles"), "bot_toggles_menu"),
        ],
        vec![
            cb_btn(tr(ru, "Настройки бота", "Bot Settings"), "/bot_settings"),
            cb_btn(tr(ru, "Ping узлов", "Ping Nodes"), "/ping"),
        ],
        vec![cb_btn(
            tr(ru, "Перезапуск ядра", "Reload Core"),
            "sys_reload",
        )],
    ]);

    BotReply::with_kb(text, kb)
}

// =========================================================================
// 2. System & Core
// =========================================================================

async fn handle_sys_toggle(
    field: &str,
    state: &Arc<AppState>,
    core: &Arc<CoreManager>,
) -> BotReply {
    let mut candidate = Box::new(state.data.read().await.clone());
    let ru = is_ru(&candidate);
    let mut need_reload = false;
    let label = match field {
        "wd" => {
            candidate.settings.enable_watchdog = !candidate.settings.enable_watchdog;
            format!(
                "Watchdog -> {}",
                status_badge(candidate.settings.enable_watchdog)
            )
        }
        "sqm" => {
            candidate.settings.smart_queue = !candidate.settings.smart_queue;
            need_reload = true;
            format!("SQM -> {}", status_badge(candidate.settings.smart_queue))
        }
        "fakeip" => {
            candidate.settings.fakeip_enabled = !candidate.settings.fakeip_enabled;
            need_reload = true;
            format!(
                "FakeIP -> {}",
                status_badge(candidate.settings.fakeip_enabled)
            )
        }
        _ => String::new(),
    };
    let res = if need_reload {
        Box::pin(commit_and_reload(state, core, candidate)).await
    } else {
        commit_and_sync_tg_tx(state, candidate).await
    };
    let note = match res {
        Ok(()) => format!("[OK] {label}"),
        Err(e) => format!(
            "[ERR] {}: {}",
            tr(ru, "Ошибка сохранения", "Save failed"),
            escape_html(&e.to_string())
        ),
    };
    render_system_status(state, Some(note)).await
}

async fn render_system_status(state: &Arc<AppState>, notice: Option<String>) -> BotReply {
    state.touch_telemetry_access();
    let (ru, enable_watchdog, smart_queue, fakeip_enabled) = {
        let data = state.data.read().await;
        (
            is_ru(&data),
            data.settings.enable_watchdog,
            data.settings.smart_queue,
            data.settings.fakeip_enabled,
        )
    };
    let (
        core_running,
        core_pid,
        core_rss_bytes,
        core_version,
        core_uptime_secs,
        active_connections,
        total_up_bytes,
        total_up_bps,
        total_down_bytes,
        total_down_bps,
    ) = {
        let live = state.live.read().await;
        (
            live.core_running,
            live.core_pid,
            live.core_rss_bytes,
            live.core_version.clone(),
            live.core_uptime_secs,
            live.active_connections,
            live.total_up_bytes,
            live.total_up_bps,
            live.total_down_bytes,
            live.total_down_bps,
        )
    };

    let sys = collect_host_info();
    let dnsmasq = collect_dnsmasq_status();
    let cpu = sample_cpu_load_percent();
    let (lan_ip, wan_ip) = detect_router_ips();
    let conntrack_cnt = count_conntrack_entries();

    let self_pid = std::process::id();
    let self_rss = if sys.panel_rss_bytes > 0 {
        sys.panel_rss_bytes
    } else {
        process_rss_bytes(self_pid)
    };
    let self_fds = count_open_fds(None);
    let self_up = daemon_uptime_secs();

    let core_pid = core_pid.unwrap_or(0);
    let core_rss = if core_pid > 0 {
        let r = process_rss_bytes(core_pid);
        if r > 0 { r } else { core_rss_bytes }
    } else {
        core_rss_bytes
    };
    let core_fds = if core_pid > 0 {
        count_open_fds(Some(core_pid))
    } else {
        0
    };
    let core_ver = if core_version.is_empty() {
        "-"
    } else {
        core_version.as_str()
    };

    let zram_used_mb = sys.zram_used_bytes / (1024 * 1024);
    let zram_total_mb = sys.zram_total_bytes / (1024 * 1024);
    let temp_str = if sys.cpu_temp_c > 0.5 {
        format!("{:.1} C", sys.cpu_temp_c)
    } else {
        "-".to_string()
    };

    let mut lines = Vec::new();
    if let Some(n) = notice {
        lines.push(n);
        lines.push(String::new());
    }
    lines.push(format!(
        "<b>{}</b>",
        tr(ru, "Система и процессы", "System & Core Status")
    ));
    lines.push(format!(
        "<pre>tachyon      : [ON] PID {} | RSS {} | FD {} | {}\n\
         tachyon-core : {} PID {} | v{} | RSS {} | FD {} | {}\n\
         dnsmasq      : {} PID {} | RSS {} MB</pre>",
        self_pid,
        fmt_bytes(self_rss),
        self_fds,
        fmt_duration(self_up),
        status_badge(core_running),
        core_pid,
        escape_html(core_ver),
        fmt_bytes(core_rss),
        core_fds,
        fmt_duration(core_uptime_secs),
        status_badge(dnsmasq.running),
        dnsmasq.pid,
        dnsmasq.memory_rss_mb,
    ));
    lines.push(format!(
        "<pre>CPU: {}% | Temp: {} | Load: {}\n\
         RAM: {}/{} MB | ZRAM/Swap: {}/{} MB\n\
         LAN: {} | WAN: {}\n\
         {}: {} | Conntrack: {}\n\
         TX: {} ({}) | RX: {} ({})</pre>",
        cpu,
        temp_str,
        escape_html(&sys.load_avg),
        if sys.mem_avail_unknown || sys.mem_total_bytes == 0 {
            "n/a".to_string()
        } else {
            sys.memory_used_mb.to_string()
        },
        if sys.mem_total_bytes == 0 {
            "n/a".to_string()
        } else {
            sys.memory_total_mb.to_string()
        },
        zram_used_mb,
        zram_total_mb,
        escape_html(&lan_ip),
        escape_html(&wan_ip),
        tr(ru, "Сессии", "Sessions"),
        active_connections,
        conntrack_cnt,
        fmt_bytes(total_up_bytes),
        fmt_bps(total_up_bps),
        fmt_bytes(total_down_bytes),
        fmt_bps(total_down_bps),
    ));

    let kb = inline_kb(vec![
        vec![
            cb_btn(tr(ru, "Запустить", "Start"), "sys_start"),
            cb_btn(tr(ru, "Остановить", "Stop"), "sys_stop"),
            cb_btn(tr(ru, "Перезапуск", "Reload"), "sys_reload"),
        ],
        vec![
            cb_btn(tr(ru, "Сжать RAM", "Trim RAM"), "sys_trim"),
            cb_btn(tr(ru, "Закрыть сессии", "Close Conns"), "sys_close_conns"),
        ],
        vec![
            cb_btn(
                &format!("Watchdog {}", status_badge(enable_watchdog)),
                "sys_toggle_wd",
            ),
            cb_btn(
                &format!("SQM {}", status_badge(smart_queue)),
                "sys_toggle_sqm",
            ),
        ],
        vec![
            cb_btn(
                &format!("FakeIP {}", status_badge(fakeip_enabled)),
                "sys_toggle_fakeip",
            ),
            cb_btn(tr(ru, "Обновить", "Refresh"), "/core"),
        ],
        vec![cb_btn(tr(ru, "<- Меню", "<- Menu"), "menu")],
    ]);

    BotReply::with_kb(lines.join("\n"), kb)
}

// =========================================================================
// 3. Routing Sections & Rules
// =========================================================================

fn section_display_name(sec: &RoutingSection) -> &str {
    if sec.label.trim().is_empty() {
        sec.id.as_str()
    } else {
        sec.label.trim()
    }
}

fn collect_section_lists(d: &RouterStoreData, sec: &RoutingSection) -> Vec<String> {
    let mut lists = Vec::new();
    let mut seen = HashSet::new();
    for item in &sec.community_lists {
        let clean = item.trim().to_string();
        if !clean.is_empty() && seen.insert(clean.clone()) {
            lists.push(clean);
        }
    }
    for cref in &sec.condition_refs {
        if let Some(cond) = d.conditions.iter().find(|c| &c.id == cref) {
            for item in &cond.community_lists {
                let clean = item.trim().to_string();
                if !clean.is_empty() && seen.insert(clean.clone()) {
                    lists.push(clean);
                }
            }
        }
    }
    lists
}

fn count_section_lists(d: &RouterStoreData, sec: &RoutingSection) -> usize {
    let mut unique = HashSet::new();
    for item in &sec.community_lists {
        let clean = item.trim();
        if !clean.is_empty() {
            unique.insert(clean);
        }
    }
    for condition_ref in &sec.condition_refs {
        if let Some(condition) = d
            .conditions
            .iter()
            .find(|condition| &condition.id == condition_ref)
        {
            for item in &condition.community_lists {
                let clean = item.trim();
                if !clean.is_empty() {
                    unique.insert(clean);
                }
            }
        }
    }
    unique.len()
}

fn count_section_domains(d: &RouterStoreData, sec: &RoutingSection) -> usize {
    let mut unique = HashSet::new();
    for item in sec.domains.iter().chain(sec.user_domains.iter()) {
        let clean = item.trim();
        if !clean.is_empty() {
            unique.insert(clean);
        }
    }
    for condition_ref in &sec.condition_refs {
        if let Some(condition) = d
            .conditions
            .iter()
            .find(|condition| &condition.id == condition_ref)
        {
            for item in condition
                .domains
                .iter()
                .chain(condition.user_domains.iter())
            {
                let clean = item.trim();
                if !clean.is_empty() {
                    unique.insert(clean);
                }
            }
        }
    }
    unique.len()
}

fn collect_section_domains(d: &RouterStoreData, sec: &RoutingSection) -> Vec<String> {
    let mut doms = Vec::new();
    let mut seen = HashSet::new();
    for item in sec.domains.iter().chain(sec.user_domains.iter()) {
        let clean = item.trim().to_string();
        if !clean.is_empty() && seen.insert(clean.clone()) {
            doms.push(clean);
        }
    }
    for cref in &sec.condition_refs {
        if let Some(cond) = d.conditions.iter().find(|c| &c.id == cref) {
            for item in cond.domains.iter().chain(cond.user_domains.iter()) {
                let clean = item.trim().to_string();
                if !clean.is_empty() && seen.insert(clean.clone()) {
                    doms.push(clean);
                }
            }
        }
    }
    doms
}

async fn render_sections_list(
    state: &Arc<AppState>,
    page: usize,
    notice: Option<String>,
) -> BotReply {
    let (ru, safe_page, total_pages, start, enabled_count, total_count, entries, tag_snapshot) = {
        let data = state.data.read().await;
        let (safe_page, total_pages, start, end) = paginate(data.sections.len(), page, PER_PAGE);
        let entries = data.sections[start..end]
            .iter()
            .map(|section| RoutingSectionListEntry {
                id: section.id.clone(),
                enabled: section.enabled,
                label: section_display_name(section).to_string(),
                connection_type: section.connection_type.clone(),
                active_selected_tag: section.active_selected_tag.clone(),
                desync_preset: section.desync_preset.clone(),
                list_count: count_section_lists(&data, section),
                domain_count: count_section_domains(&data, section),
            })
            .collect::<Vec<_>>();
        let tag_snapshot = crate::ubus_bridge::telemetry_tag_display_snapshot(&data);
        (
            is_ru(&data),
            safe_page,
            total_pages,
            start,
            data.sections
                .iter()
                .filter(|section| section.enabled)
                .count(),
            data.sections.len(),
            entries,
            tag_snapshot,
        )
    };
    let tag_map = crate::ubus_bridge::build_telemetry_tag_display_map_from_snapshot(&tag_snapshot);
    let mut lines = Vec::new();
    if let Some(n) = notice {
        lines.push(n);
        lines.push(String::new());
    }
    lines.push(format!(
        "<b>{}</b> ({}/{})",
        tr(ru, "Секции маршрутизации", "Routing Sections"),
        enabled_count,
        total_count
    ));

    let mut rows = Vec::new();
    if total_count == 0 {
        lines.push(tr(ru, "Секций пока нет.", "No routing sections configured.").to_string());
    } else {
        for (offset, section) in entries.iter().enumerate() {
            let idx = start + offset + 1;
            let active = if !section.active_selected_tag.is_empty() {
                crate::ubus_bridge::resolve_telemetry_tag_display_name_from_snapshot(
                    &section.active_selected_tag,
                    &tag_map,
                    &tag_snapshot,
                )
            } else if section.connection_type == "desync" && !section.desync_preset.is_empty() {
                section.desync_preset.clone()
            } else {
                "-".to_string()
            };
            lines.push(format!(
                "#{idx} {} <b>{}</b> | <code>{}</code> | {} | L:{} D:{}",
                status_badge(section.enabled),
                escape_html(&section.label),
                escape_html(&section.connection_type),
                escape_html(&active),
                section.list_count,
                section.domain_count
            ));
            let btn_lbl = format!(
                "#{} {} {}",
                idx,
                status_badge(section.enabled),
                truncate_label(&section.label, 20)
            );
            rows.push(vec![
                cb_btn(&btn_lbl, &format!("sec_view {}", section.id)),
                cb_btn(
                    if section.enabled { "OFF" } else { "ON" },
                    &format!("sec_tog {}", section.id),
                ),
            ]);
        }
    }

    add_pagination_row(&mut rows, "sec_list", safe_page, total_pages);
    rows.push(vec![
        cb_btn(
            tr(ru, "Обновить", "Refresh"),
            &format!("sec_list {safe_page}"),
        ),
        cb_btn(tr(ru, "<- Меню", "<- Menu"), "menu"),
    ]);

    BotReply::with_kb(lines.join("\n"), inline_kb(rows))
}

async fn handle_fptn_shortcut(state: &Arc<AppState>) -> BotReply {
    let (ru, section_id, source_id) = {
        let data = state.data.read().await;
        let section_id = data
            .sections
            .iter()
            .find(|section| section.connection_type == "fptn")
            .map(|section| section.id.clone());
        let source_id = if section_id.is_none() {
            data.outbound_sources
                .iter()
                .find(|source| source.source_type == "fptn")
                .map(|source| source.id.clone())
        } else {
            None
        };
        (is_ru(&data), section_id, source_id)
    };

    if let Some(section_id) = section_id {
        return render_section_view_no_core(state, &section_id, None).await;
    }
    if let Some(source_id) = source_id {
        return render_source_view(state, &source_id, 0, None).await;
    }

    let note = tr(
        ru,
        "[!] Секция с режимом fptn не найдена. Откройте нужную секцию и переключите режим на fptn.",
        "[!] No section in fptn mode found. Open a section and switch mode to fptn.",
    )
    .to_string();
    render_sections_list(state, 0, Some(note)).await
}

fn section_active_latency_ms(live: &LiveTelemetry, active_tag: &str) -> Option<u32> {
    live.node_latencies_ms.get(active_tag).copied()
}

fn snapshot_node_latencies(live: &LiveTelemetry, tags: &[String]) -> Vec<Option<u32>> {
    tags.iter()
        .map(|tag| live.node_latencies_ms.get(tag).copied())
        .collect()
}

async fn render_section_view_no_core(
    state: &Arc<AppState>,
    sec_id: &str,
    notice: Option<String>,
) -> BotReply {
    let d = state.data.read().await.core_config_projection();
    render_section_view_inner(&d, state, None, sec_id, notice).await
}

async fn render_section_view(
    state: &Arc<AppState>,
    core: &Arc<CoreManager>,
    sec_id: &str,
    notice: Option<String>,
) -> BotReply {
    let d = state.data.read().await.core_config_projection();
    let core_running = state.live.read().await.core_running;
    let clash_proxies = if core_running {
        Box::pin(core.clash_request("GET", "/proxies", None))
            .await
            .ok()
    } else {
        None
    };
    render_section_view_inner(&d, state, clash_proxies.as_ref(), sec_id, notice).await
}

async fn render_section_view_inner(
    d: &RouterStoreData,
    state: &Arc<AppState>,
    clash_proxies: Option<&Value>,
    sec_id: &str,
    notice: Option<String>,
) -> BotReply {
    let ru = is_ru(d);
    let Some(pos) = d.sections.iter().position(|s| s.id == sec_id) else {
        let kb = inline_kb(vec![vec![cb_btn(
            tr(ru, "<- Секции", "<- Sections"),
            "sec_list 0",
        )]]);
        return BotReply::with_kb(
            tr(ru, "[ERR] Секция не найдена", "[ERR] Section not found"),
            kb,
        );
    };
    let sec = &d.sections[pos];
    let lists = collect_section_lists(d, sec);
    let doms = collect_section_domains(d, sec);
    let outbounds = resolve_section_outbounds(d, sec, clash_proxies);

    let mut active_tag = sec.active_selected_tag.clone();
    if active_tag.is_empty()
        && let Some(px) = clash_proxies
        && let Some(now_tag) = px
            .pointer(&format!("/proxies/sel-{}/now", sec.id))
            .and_then(Value::as_str)
    {
        active_tag = now_tag.to_string();
    }
    if active_tag.is_empty() && outbounds.len() == 1 {
        active_tag = outbounds[0].clone();
    }

    let mut lines = Vec::new();
    if let Some(n) = notice {
        lines.push(n);
        lines.push(String::new());
    }
    lines.push(format!(
        "<b>{} #{} — {}</b>",
        tr(ru, "Секция", "Section"),
        pos + 1,
        escape_html(section_display_name(sec))
    ));
    lines.push(format!(
        "ID: <code>{}</code> | {} | {}: <code>{}</code>",
        escape_html(&sec.id),
        status_badge(sec.enabled),
        tr(ru, "Режим", "Mode"),
        escape_html(&sec.connection_type)
    ));
    if !active_tag.is_empty() {
        let tag_snapshot = crate::ubus_bridge::telemetry_tag_display_snapshot(d);
        let tag_map =
            crate::ubus_bridge::build_telemetry_tag_display_map_from_snapshot(&tag_snapshot);
        let active_display = crate::ubus_bridge::resolve_telemetry_tag_display_name_from_snapshot(
            &active_tag,
            &tag_map,
            &tag_snapshot,
        );
        let rtt_ms = {
            let live = state.live.read().await;
            section_active_latency_ms(&live, &active_tag)
        };
        let rtt = rtt_ms.map(|ms| format!(" ({ms} ms)")).unwrap_or_default();
        lines.push(format!(
            "{}: <code>{}</code>{}",
            tr(ru, "Активный узел", "Active node"),
            escape_html(&active_display),
            rtt
        ));
    }
    if sec.connection_type == "desync" {
        lines.push(format!(
            "Desync: <code>{}</code> | auto_tune: {} | SNI: <code>{}</code>",
            escape_html(if sec.desync_preset.is_empty() {
                "adaptive"
            } else {
                &sec.desync_preset
            }),
            status_badge(sec.desync_auto_tune),
            escape_html(if sec.desync_fake_sni.is_empty() {
                "default"
            } else {
                &sec.desync_fake_sni
            })
        ));
    }
    if sec.connection_type == "fptn" {
        let token_state = if sec.fptn_access_token.trim().is_empty() {
            tr(ru, "[не задан]", "[not set]").to_string()
        } else if let Some(dec) = decode_fptn_token_json_with_core_bin(
            &sec.fptn_access_token,
            Some(&d.settings.core_bin_path),
        ) {
            let srv_cnt = count_fptn_token_servers(&dec);
            format!("[OK] ({srv_cnt} {})", tr(ru, "серв.", "servers"))
        } else {
            "[configured]".to_string()
        };
        lines.push(format!("FPTN Token: {token_state}"));
    }

    lines.push(format!(
        "{} ({}): {}",
        tr(ru, "Списки", "Lists"),
        lists.len(),
        if lists.is_empty() {
            "-".to_string()
        } else {
            escape_html(&preview_list(&lists, 6))
        }
    ));
    lines.push(format!(
        "{} ({}): {}",
        tr(ru, "Домены", "Domains"),
        doms.len(),
        if doms.is_empty() {
            "-".to_string()
        } else {
            escape_html(&preview_list(&doms, 5))
        }
    ));
    lines.push(format!(
        "{}: LAN={} | CIDR={}",
        tr(ru, "IP/Подсети", "IP/CIDR"),
        sec.fully_routed_ips.len(),
        sec.user_subnets.len()
    ));

    let mut rows = vec![
        vec![
            cb_btn(
                if sec.enabled {
                    tr(ru, "Выключить", "Disable")
                } else {
                    tr(ru, "Включить", "Enable")
                },
                &format!("sec_tog {}", sec.id),
            ),
            cb_btn(tr(ru, "Вверх", "Up"), &format!("sec_up {}", sec.id)),
            cb_btn(tr(ru, "Вниз", "Down"), &format!("sec_dn {}", sec.id)),
        ],
        vec![
            cb_btn(
                &format!("{}: {}", tr(ru, "Режим", "Mode"), sec.connection_type),
                &format!("sec_modes {}", sec.id),
            ),
            cb_btn(
                &format!("{} ({})", tr(ru, "Узлы", "Nodes"), outbounds.len()),
                &format!("sec_nodes {} 0", sec.id),
            ),
        ],
    ];

    if sec.connection_type == "desync" {
        rows.push(vec![cb_btn(
            &format!(
                "Desync: {}",
                if sec.desync_preset.is_empty() {
                    "adaptive"
                } else {
                    &sec.desync_preset
                }
            ),
            &format!("sec_desyncs {}", sec.id),
        )]);
    }
    if sec.connection_type == "fptn" {
        rows.push(vec![cb_btn(
            tr(ru, "Обновить FPTN токен", "Update FPTN Token"),
            &format!("sec_fptn {}", sec.id),
        )]);
    }

    rows.push(vec![
        cb_btn(
            &format!(
                "{} ({})",
                tr(ru, "Списки сервисов", "Service Lists"),
                lists.len()
            ),
            &format!("sec_lists {} 0", sec.id),
        ),
        cb_btn(
            &format!(
                "{} ({})",
                tr(ru, "Условия", "Conditions"),
                sec.condition_refs.len()
            ),
            &format!("sec_conds {} 0", sec.id),
        ),
    ]);
    rows.push(vec![
        cb_btn(
            tr(ru, "+ Домен", "+ Domain"),
            &format!("sec_add_dom {}", sec.id),
        ),
        cb_btn(
            tr(ru, "- Домен", "- Domain"),
            &format!("sec_rm_dom {}", sec.id),
        ),
        cb_btn(
            tr(ru, "+ IP/CIDR", "+ IP/CIDR"),
            &format!("sec_add_ip {}", sec.id),
        ),
    ]);
    rows.push(vec![
        cb_btn(tr(ru, "<- Секции", "<- Sections"), "sec_list 0"),
        cb_btn(tr(ru, "Меню", "Menu"), "menu"),
    ]);

    BotReply::with_kb(lines.join("\n"), inline_kb(rows))
}

async fn handle_sec_toggle(
    sec_id: &str,
    state: &Arc<AppState>,
    core: &Arc<CoreManager>,
) -> BotReply {
    let mut candidate = Box::new(state.data.read().await.clone());
    let ru = is_ru(&candidate);
    let Some(sec) = candidate.sections.iter_mut().find(|s| s.id == sec_id) else {
        return render_sections_list(
            state,
            0,
            Some(tr(ru, "[ERR] Секция не найдена", "[ERR] Section not found").to_string()),
        )
        .await;
    };
    sec.enabled = !sec.enabled;
    let enabled_now = sec.enabled;
    let note = match commit_and_reload(state, core, candidate).await {
        Ok(()) => format!(
            "[OK] {} -> {}",
            escape_html(sec_id),
            status_badge(enabled_now)
        ),
        Err(e) => format!("[ERR] {}", escape_html(&e.to_string())),
    };
    render_section_view(state, core, sec_id, Some(note)).await
}

async fn handle_sec_move(
    sec_id: &str,
    delta: isize,
    state: &Arc<AppState>,
    core: &Arc<CoreManager>,
) -> BotReply {
    let mut candidate = Box::new(state.data.read().await.clone());
    let ru = is_ru(&candidate);
    if let Some(idx) = candidate.sections.iter().position(|s| s.id == sec_id) {
        let max_idx = candidate.sections.len().saturating_sub(1) as isize;
        let target = (idx as isize + delta).clamp(0, max_idx) as usize;
        if target != idx {
            let item = candidate.sections.remove(idx);
            candidate.sections.insert(target, item);
            let note = match commit_and_reload(state, core, candidate).await {
                Ok(()) => format!(
                    "[OK] {}: #{} -> #{}",
                    tr(ru, "Приоритет", "Priority"),
                    idx + 1,
                    target + 1
                ),
                Err(e) => format!("[ERR] {}", escape_html(&e.to_string())),
            };
            return render_section_view(state, core, sec_id, Some(note)).await;
        }
        return render_section_view(
            state,
            core,
            sec_id,
            Some(tr(ru, "Уже на краю списка", "Already at boundary").to_string()),
        )
        .await;
    }
    render_sections_list(
        state,
        0,
        Some(tr(ru, "[ERR] Секция не найдена", "[ERR] Section not found").to_string()),
    )
    .await
}

async fn render_section_modes(state: &Arc<AppState>, sec_id: &str) -> BotReply {
    let snapshot = {
        let data = state.data.read().await;
        data.sections
            .iter()
            .find(|section| section.id == sec_id)
            .map(|section| {
                (
                    is_ru(&data),
                    section.id.clone(),
                    section.connection_type.clone(),
                    section_display_name(section).to_string(),
                )
            })
    };
    let Some((ru, section_id, connection_type, section_label)) = snapshot else {
        return render_sections_list(state, 0, None).await;
    };

    let mut rows = Vec::new();
    for chunk in SECTION_MODES.chunks(2) {
        let row = chunk
            .iter()
            .map(|&mode| {
                let mark = if connection_type == mode { "* " } else { "" };
                cb_btn(
                    &format!("{mark}{mode}"),
                    &format!("sec_mode {} {mode}", section_id),
                )
            })
            .collect();
        rows.push(row);
    }
    rows.push(vec![cb_btn(
        tr(ru, "<- Назад", "<- Back"),
        &format!("sec_view {}", section_id),
    )]);

    BotReply::with_kb(
        format!(
            "<b>{}</b>: {}",
            tr(ru, "Режим секции", "Section Mode"),
            escape_html(section_label.as_str())
        ),
        inline_kb(rows),
    )
}

async fn handle_sec_mode(
    sec_id: &str,
    mode: &str,
    state: &Arc<AppState>,
    core: &Arc<CoreManager>,
) -> BotReply {
    let ru_init = current_is_ru(state).await;
    if !SECTION_MODES.contains(&mode) {
        return render_section_view(
            state,
            core,
            sec_id,
            Some(tr(ru_init, "[ERR] Неизвестный режим", "[ERR] Unknown mode").to_string()),
        )
        .await;
    }
    let mut candidate = Box::new(state.data.read().await.clone());
    let Some(sec) = candidate.sections.iter_mut().find(|s| s.id == sec_id) else {
        return render_sections_list(state, 0, None).await;
    };
    sec.connection_type = mode.to_string();
    sec.action = mode.to_string();
    if mode == "desync" && sec.desync_preset.trim().is_empty() {
        sec.desync_preset = "adaptive".to_string();
        sec.desync_auto_tune = true;
    }
    let note = match commit_and_reload_with_warning(state, core, candidate).await {
        Ok(warn) => format!(
            "[OK] {} -> <code>{mode}</code>{}",
            tr(ru_init, "Режим", "Mode"),
            format_reload_warn(warn)
        ),
        Err(e) => format!("[ERR] {}", escape_html(&e.to_string())),
    };
    render_section_view(state, core, sec_id, Some(note)).await
}

fn url_encode_proxy_tag(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for b in raw.as_bytes() {
        match *b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(*b as char);
            }
            _ => {
                use std::fmt::Write as _;
                let _ = write!(out, "%{b:02X}");
            }
        }
    }
    out
}

fn candidate_section_group_tags(
    sec: &RoutingSection,
    clash_proxies: Option<&Value>,
) -> Vec<String> {
    let mut candidates = Vec::new();
    let mut seen = HashSet::new();
    for bal_id in &sec.balancer_refs {
        let tag = format!("bal-{}-{bal_id}", sec.id);
        if seen.insert(tag.clone()) {
            candidates.push(tag);
        }
    }
    if let Some(map) = clash_proxies
        .and_then(|v| v.get("proxies"))
        .and_then(Value::as_object)
    {
        let prefix = format!("bal-{}-", sec.id);
        let mut matched: Vec<String> = map
            .keys()
            .filter(|key| key.starts_with(&prefix))
            .cloned()
            .collect();
        matched.sort();
        for tag in matched {
            if seen.insert(tag.clone()) {
                candidates.push(tag);
            }
        }
    }
    for tag in [
        format!("sel-{}", sec.id),
        format!("{}-out", sec.id),
        sec.id.clone(),
    ] {
        if seen.insert(tag.clone()) {
            candidates.push(tag);
        }
    }
    candidates
}

fn resolve_section_outbounds(
    d: &RouterStoreData,
    sec: &RoutingSection,
    clash_proxies: Option<&Value>,
) -> Vec<String> {
    let mut tags = Vec::new();
    let mut seen = HashSet::new();
    let sel_name = format!("sel-{}", sec.id);
    let group_candidates = candidate_section_group_tags(sec, clash_proxies);

    if let Some(px_map) = clash_proxies
        .and_then(|v| v.get("proxies"))
        .and_then(Value::as_object)
    {
        for group_tag in &group_candidates {
            if let Some(arr) = px_map
                .get(group_tag)
                .and_then(|group| group.get("all"))
                .and_then(Value::as_array)
            {
                for item in arr.iter().filter_map(Value::as_str) {
                    if seen.insert(item.to_owned()) {
                        tags.push(item.to_owned());
                    }
                }
            }
        }
    }

    if let Ok(cfg) = compile_core_config(d)
        && let Some(outbounds) = cfg.get("outbounds").and_then(Value::as_array)
    {
        for outbound in outbounds {
            let tag = outbound.get("tag").and_then(Value::as_str).unwrap_or("");
            if (tag == sel_name
                || tag == format!("{}-out", sec.id)
                || tag == sec.id
                || tag.starts_with(&format!("bal-{}-", sec.id)))
                && let Some(arr) = outbound.get("outbounds").and_then(Value::as_array)
            {
                if tag.starts_with(&format!("bal-{}-", sec.id)) && seen.insert(tag.to_owned()) {
                    tags.push(tag.to_owned());
                }
                for member in arr.iter().filter_map(Value::as_str) {
                    if seen.insert(member.to_owned()) {
                        tags.push(member.to_owned());
                    }
                }
            }
        }
    }

    for source_ref in &sec.outbound_source_refs {
        if let Some(source) = d
            .outbound_sources
            .iter()
            .find(|source| &source.id == source_ref && source.enabled)
        {
            for (tag, outbound, visible) in crate::config_gen::build_source_outbounds(source) {
                if !visible {
                    continue;
                }
                if source.source_type == "subscription" {
                    let is_urltest =
                        outbound.get("type").and_then(Value::as_str) == Some("urltest");
                    let include = if is_urltest {
                        &[][..]
                    } else {
                        sec.subscription_filter_include_keywords.as_slice()
                    };
                    if !crate::config_gen::subscription_keyword_passes(
                        &tag,
                        include,
                        &sec.subscription_filter_exclude_keywords,
                    ) {
                        continue;
                    }
                }
                if seen.insert(tag.clone()) {
                    tags.push(tag);
                }
            }
        }
    }

    for balancer_id in &sec.balancer_refs {
        let balancer_tag = format!("bal-{}-{balancer_id}", sec.id);
        if seen.insert(balancer_tag.clone()) {
            tags.push(balancer_tag);
        }
    }

    tags
}

async fn render_section_nodes(
    state: &Arc<AppState>,
    core: &Arc<CoreManager>,
    sec_id: &str,
    page: usize,
    notice: Option<String>,
) -> BotReply {
    let d = Box::new(state.data.read().await.core_config_projection());
    let core_running = state.live.read().await.core_running;
    let ru = is_ru(&d);
    let Some(sec) = d.sections.iter().find(|s| s.id == sec_id) else {
        return Box::pin(render_sections_list(state, 0, None)).await;
    };
    let clash_proxies = if core_running {
        Box::pin(core.clash_request("GET", "/proxies", None))
            .await
            .ok()
    } else {
        None
    };
    let nodes = resolve_section_outbounds(&d, sec, clash_proxies.as_ref());
    let mut active = sec.active_selected_tag.clone();
    if let Some(px_map) = clash_proxies
        .as_ref()
        .and_then(|v| v.get("proxies"))
        .and_then(Value::as_object)
    {
        for group_tag in candidate_section_group_tags(sec, clash_proxies.as_ref()) {
            if let Some(now_tag) = px_map
                .get(&group_tag)
                .and_then(|g| g.get("now"))
                .and_then(Value::as_str)
                && !now_tag.is_empty()
            {
                active = now_tag.to_string();
                break;
            }
        }
    }

    let tag_snapshot = crate::ubus_bridge::telemetry_tag_display_snapshot(&d);
    let tag_map = crate::ubus_bridge::build_telemetry_tag_display_map_from_snapshot(&tag_snapshot);

    let (safe_page, total_pages, start, end) = paginate(nodes.len(), page, PER_PAGE);
    let page_latencies = {
        let live = state.live.read().await;
        snapshot_node_latencies(&live, &nodes[start..end])
    };
    let mut lines = Vec::new();
    if let Some(n) = notice {
        lines.push(n);
        lines.push(String::new());
    }
    lines.push(format!(
        "<b>{}</b> — {}",
        tr(ru, "Узлы секции", "Section Nodes"),
        escape_html(section_display_name(sec))
    ));
    if !active.is_empty() {
        let active_display = crate::ubus_bridge::resolve_telemetry_tag_display_name_from_snapshot(
            &active,
            &tag_map,
            &tag_snapshot,
        );
        lines.push(format!(
            "{}: <code>{}</code>",
            tr(ru, "Выбран", "Selected"),
            escape_html(&active_display)
        ));
    }

    let mut rows = Vec::new();
    if nodes.is_empty() {
        lines.push(
            tr(
                ru,
                "Для секции не назначены узлы или источники.",
                "No outbound nodes or balancers assigned to this section.",
            )
            .to_string(),
        );
    } else {
        for (tag, latency_ms) in nodes[start..end].iter().zip(page_latencies) {
            let is_cur = active == *tag;
            let node_display = crate::ubus_bridge::resolve_telemetry_tag_display_name_from_snapshot(
                tag,
                &tag_map,
                &tag_snapshot,
            );
            let lat = latency_ms
                .map(|ms| format!(" ({ms} ms)"))
                .unwrap_or_default();
            let prefix = if is_cur { "[*] " } else { "" };
            lines.push(format!(
                "{prefix}<code>{}</code>{lat}",
                escape_html(&node_display)
            ));
            rows.push(vec![cb_btn(
                &format!("{prefix}{}{lat}", truncate_label(&node_display, 26)),
                &format!("sec_pick {} {tag}", sec.id),
            )]);
        }
    }

    add_pagination_row(
        &mut rows,
        &format!("sec_nodes {}", sec.id),
        safe_page,
        total_pages,
    );
    rows.push(vec![
        cb_btn(tr(ru, "Ping узлов", "Ping All"), "src_ping"),
        cb_btn(
            tr(ru, "<- Секция", "<- Section"),
            &format!("sec_view {}", sec.id),
        ),
    ]);

    BotReply::with_kb(lines.join("\n"), inline_kb(rows))
}

async fn handle_sec_pick(
    sec_id: &str,
    tag: &str,
    state: &Arc<AppState>,
    core: &Arc<CoreManager>,
) -> BotReply {
    let ru = current_is_ru(state).await;
    let sec_opt = state
        .data
        .read()
        .await
        .sections
        .iter()
        .find(|s| s.id == sec_id)
        .cloned();
    let note = match Box::pin(core.select_section_node(sec_id, tag)).await {
        Ok(()) => {
            if let Some(sec) = sec_opt {
                let clash_proxies = Box::pin(core.clash_request("GET", "/proxies", None))
                    .await
                    .ok();
                let payload = serde_json::json!({ "name": tag }).to_string();
                let candidates = candidate_section_group_tags(&sec, clash_proxies.as_ref());
                let mut switched_via_group = false;
                for group_tag in candidates {
                    if let Some(px_map) = clash_proxies
                        .as_ref()
                        .and_then(|v| v.get("proxies"))
                        .and_then(Value::as_object)
                        && !px_map.contains_key(&group_tag)
                    {
                        continue;
                    }
                    let encoded = url_encode_proxy_tag(&group_tag);
                    if Box::pin(core.clash_request(
                        "PUT",
                        &format!("/proxies/{encoded}"),
                        Some(&payload),
                    ))
                    .await
                    .is_ok()
                    {
                        switched_via_group = true;
                        break;
                    }
                }
                let _ = switched_via_group;
            }
            let node_display = {
                let tag_snapshot = {
                    let store = state.data.read().await;
                    crate::ubus_bridge::telemetry_tag_display_snapshot(&store)
                };
                let tag_map = crate::ubus_bridge::build_telemetry_tag_display_map_from_snapshot(
                    &tag_snapshot,
                );
                crate::ubus_bridge::resolve_telemetry_tag_display_name_from_snapshot(
                    tag,
                    &tag_map,
                    &tag_snapshot,
                )
            };
            format!(
                "[OK] {} -> <code>{}</code>",
                tr(ru, "Узел выбран", "Selected node"),
                escape_html(&node_display)
            )
        }
        Err(e) => format!("[ERR] {}", escape_html(&e.to_string())),
    };
    render_section_nodes(state, core, sec_id, 0, Some(note)).await
}

async fn render_section_desyncs(state: &Arc<AppState>, sec_id: &str) -> BotReply {
    let snapshot = {
        let data = state.data.read().await;
        data.sections
            .iter()
            .find(|section| section.id == sec_id)
            .map(|section| {
                (
                    is_ru(&data),
                    section.id.clone(),
                    section.desync_preset.clone(),
                    section_display_name(section).to_string(),
                )
            })
    };
    let Some((ru, section_id, desync_preset, section_label)) = snapshot else {
        return render_sections_list(state, 0, None).await;
    };

    let mut rows = Vec::new();
    for &(key, label_ru, label_en) in DESYNC_PRESETS {
        let cur = desync_preset == key
            || (key == "adaptive" && (desync_preset.is_empty() || desync_preset == "auto"));
        let mark = if cur { "[*] " } else { "" };
        rows.push(vec![cb_btn(
            &format!("{mark}{} ({key})", tr(ru, label_ru, label_en)),
            &format!("sec_desync {} {key}", section_id),
        )]);
    }
    rows.push(vec![cb_btn(
        tr(ru, "<- Назад", "<- Back"),
        &format!("sec_view {}", section_id),
    )]);

    BotReply::with_kb(
        format!(
            "<b>{}</b> — {}",
            tr(ru, "Пресет Desync", "Desync Preset"),
            escape_html(section_label.as_str())
        ),
        inline_kb(rows),
    )
}

async fn handle_sec_desync(
    sec_id: &str,
    preset: &str,
    state: &Arc<AppState>,
    core: &Arc<CoreManager>,
) -> BotReply {
    let mut candidate = Box::new(state.data.read().await.clone());
    let ru = is_ru(&candidate);
    let Some(sec) = candidate.sections.iter_mut().find(|s| s.id == sec_id) else {
        return render_sections_list(state, 0, None).await;
    };
    sec.connection_type = "desync".to_string();
    sec.action = "desync".to_string();
    sec.desync_preset = preset.to_string();
    sec.desync_auto_tune = preset == "adaptive" || preset == "auto";
    sec.desync_opts.clear();
    let note = match commit_and_reload(state, core, candidate).await {
        Ok(()) => format!(
            "[OK] {} -> <code>{}</code>",
            tr(ru, "Пресет Desync", "Desync preset"),
            escape_html(preset)
        ),
        Err(e) => format!("[ERR] {}", escape_html(&e.to_string())),
    };
    render_section_view(state, core, sec_id, Some(note)).await
}

async fn render_section_conditions(
    state: &Arc<AppState>,
    sec_id: &str,
    page: usize,
    notice: Option<String>,
) -> BotReply {
    let snapshot = {
        let data = state.data.read().await;
        data.sections
            .iter()
            .find(|section| section.id == sec_id)
            .map(|section| {
                let linked = section
                    .condition_refs
                    .iter()
                    .filter_map(|condition_id| {
                        data.conditions
                            .iter()
                            .find(|condition| &condition.id == condition_id)
                    })
                    .map(|condition| {
                        (
                            condition.id.clone(),
                            condition.enabled,
                            if condition.name.trim().is_empty() {
                                condition.id.clone()
                            } else {
                                condition.name.trim().to_string()
                            },
                            condition.condition_type.clone(),
                            condition.community_lists.len(),
                            condition.domains.len() + condition.user_domains.len(),
                            condition.user_subnets.len(),
                        )
                    })
                    .collect::<Vec<_>>();
                (
                    is_ru(&data),
                    section.id.clone(),
                    section_display_name(section).to_string(),
                    linked,
                )
            })
    };
    let Some((ru, section_id, section_label, linked)) = snapshot else {
        return render_sections_list(state, 0, None).await;
    };

    let (safe_page, total_pages, start, end) = paginate(linked.len(), page, PER_PAGE);
    let mut lines = Vec::new();
    if let Some(n) = notice {
        lines.push(n);
        lines.push(String::new());
    }
    lines.push(format!(
        "<b>{}</b> — {}",
        tr(ru, "Условия секции", "Section Conditions"),
        escape_html(section_label.as_str())
    ));

    let mut rows = Vec::new();
    if linked.is_empty() {
        lines.push(
            tr(
                ru,
                "Привязанных условий нет (используются прямые списки и домены секции).",
                "No linked conditions (section uses inline lists and domains).",
            )
            .to_string(),
        );
    } else {
        for (condition_id, enabled, name, condition_type, list_count, domain_count, subnet_count) in
            &linked[start..end]
        {
            lines.push(format!(
                "{} <b>{}</b> (<code>{}</code>) | L:{} D:{} IP:{}",
                status_badge(*enabled),
                escape_html(name),
                escape_html(condition_type),
                list_count,
                domain_count,
                subnet_count
            ));
            rows.push(vec![cb_btn(
                &format!("{} {}", status_badge(*enabled), truncate_label(name, 24)),
                &format!("sec_cond_tog {} {}", section_id, condition_id),
            )]);
        }
    }

    add_pagination_row(
        &mut rows,
        &format!("sec_conds {}", section_id),
        safe_page,
        total_pages,
    );
    rows.push(vec![
        cb_btn(
            tr(ru, "Списки сервисов", "Service Lists"),
            &format!("sec_lists {} 0", section_id),
        ),
        cb_btn(
            tr(ru, "<- Секция", "<- Section"),
            &format!("sec_view {}", section_id),
        ),
    ]);

    BotReply::with_kb(lines.join("\n"), inline_kb(rows))
}

async fn handle_sec_cond_toggle(
    sec_id: &str,
    cond_id: &str,
    state: &Arc<AppState>,
    core: &Arc<CoreManager>,
) -> BotReply {
    let mut candidate = Box::new(state.data.read().await.clone());
    let ru = is_ru(&candidate);
    let Some(cond) = candidate.conditions.iter_mut().find(|c| c.id == cond_id) else {
        return render_section_conditions(
            state,
            sec_id,
            0,
            Some(tr(ru, "[ERR] Условие не найдено", "[ERR] Condition not found").to_string()),
        )
        .await;
    };
    cond.enabled = !cond.enabled;
    let enabled_now = cond.enabled;
    let note = match commit_and_reload(state, core, candidate).await {
        Ok(()) => format!(
            "[OK] {} -> {}",
            escape_html(cond_id),
            status_badge(enabled_now)
        ),
        Err(e) => format!("[ERR] {}", escape_html(&e.to_string())),
    };
    render_section_conditions(state, sec_id, 0, Some(note)).await
}

async fn render_section_lists(
    state: &Arc<AppState>,
    sec_id: &str,
    page: usize,
    notice: Option<String>,
) -> BotReply {
    let snapshot = {
        let data = state.data.read().await;
        data.sections
            .iter()
            .find(|section| section.id == sec_id)
            .map(|section| {
                (
                    is_ru(&data),
                    section.id.clone(),
                    section_display_name(section).to_string(),
                    collect_section_lists(&data, section),
                )
            })
    };
    let Some((ru, section_id, section_label, active_lists)) = snapshot else {
        return render_sections_list(state, 0, None).await;
    };
    let mut catalog: Vec<String> = COMMUNITY_LIST_CATALOG
        .iter()
        .map(|s| (*s).to_string())
        .collect();
    for existing in &active_lists {
        if !catalog.contains(existing) {
            catalog.push(existing.clone());
        }
    }

    let (safe_page, total_pages, start, end) = paginate(catalog.len(), page, LISTS_PER_PAGE);
    let mut lines = Vec::new();
    if let Some(n) = notice {
        lines.push(n);
        lines.push(String::new());
    }
    lines.push(format!(
        "<b>{}</b> — {}",
        tr(ru, "Списки сервисов", "Service Lists"),
        escape_html(section_label.as_str())
    ));
    lines.push(format!(
        "{}: {}",
        tr(ru, "Активны", "Active"),
        if active_lists.is_empty() {
            "-".to_string()
        } else {
            escape_html(&active_lists.join(", "))
        }
    ));

    let mut rows = Vec::new();
    for chunk in catalog[start..end].chunks(2) {
        let row = chunk
            .iter()
            .map(|item| {
                let on = active_lists.contains(item);
                cb_btn(
                    &format!("{} {item}", status_badge(on)),
                    &format!("sec_list_tog {} {item}", section_id),
                )
            })
            .collect();
        rows.push(row);
    }

    add_pagination_row(
        &mut rows,
        &format!("sec_lists {}", section_id),
        safe_page,
        total_pages,
    );
    rows.push(vec![cb_btn(
        tr(ru, "<- Секция", "<- Section"),
        &format!("sec_view {}", section_id),
    )]);

    BotReply::with_kb(lines.join("\n"), inline_kb(rows))
}

async fn handle_sec_list_toggle(
    sec_id: &str,
    list_id: &str,
    state: &Arc<AppState>,
    core: &Arc<CoreManager>,
) -> BotReply {
    let clean = list_id.trim().to_string();
    let mut candidate = Box::new(state.data.read().await.clone());
    let ru = is_ru(&candidate);
    let Some(sec_idx) = candidate.sections.iter().position(|s| s.id == sec_id) else {
        return render_sections_list(state, 0, None).await;
    };

    let cond_refs = candidate.sections[sec_idx].condition_refs.clone();
    let in_sec = candidate.sections[sec_idx].community_lists.contains(&clean);
    let in_cond = cond_refs.iter().any(|cid| {
        candidate
            .conditions
            .iter()
            .find(|c| &c.id == cid)
            .is_some_and(|c| c.community_lists.contains(&clean))
    });

    let added = !(in_sec || in_cond);
    if !added {
        candidate.sections[sec_idx]
            .community_lists
            .retain(|x| x != &clean);
        for cid in &cond_refs {
            if let Some(c) = candidate.conditions.iter_mut().find(|c| &c.id == cid) {
                c.community_lists.retain(|x| x != &clean);
            }
        }
    } else {
        if !candidate.sections[sec_idx].community_lists.contains(&clean) {
            candidate.sections[sec_idx]
                .community_lists
                .push(clean.clone());
        }
        if let Some(first_cid) = cond_refs.first()
            && let Some(c) = candidate.conditions.iter_mut().find(|c| &c.id == first_cid)
            && !c.community_lists.contains(&clean)
        {
            c.community_lists.push(clean.clone());
        }
    }

    let note = match commit_and_reload(state, core, candidate).await {
        Ok(()) => format!(
            "[OK] {} <code>{}</code> -> {}",
            tr(ru, "Список", "List"),
            escape_html(&clean),
            status_badge(added)
        ),
        Err(e) => format!("[ERR] {}", escape_html(&e.to_string())),
    };
    let page = COMMUNITY_LIST_CATALOG
        .iter()
        .position(|&x| x == clean)
        .map(|i| i / LISTS_PER_PAGE)
        .unwrap_or(0);
    render_section_lists(state, sec_id, page, Some(note)).await
}

enum SectionPromptMode {
    AddDomain,
    RemoveDomain,
    AddIp,
    UpdateFptn,
}

async fn prompt_section_input(
    chat_id: i64,
    state: &Arc<AppState>,
    sec_id: &str,
    mode: SectionPromptMode,
) -> BotReply {
    let (ru, sec_label) = {
        let data = state.data.read().await;
        let sec_label = data
            .sections
            .iter()
            .find(|section| section.id == sec_id)
            .map(|section| escape_html(section_display_name(section)))
            .unwrap_or_else(|| escape_html(sec_id));
        (is_ru(&data), sec_label)
    };

    let (kind, msg) = match mode {
        SectionPromptMode::AddDomain => (
            PendingPromptKind::AddDomainToSection {
                sec_id: sec_id.to_string(),
            },
            tr(
                ru,
                "Отправьте домен(ы) для добавления (через запятую или с новой строки, например: <code>example.com</code>).\nОтмена: /cancel",
                "Send domain(s) to add (comma or newline separated, e.g. <code>example.com</code>).\nCancel: /cancel",
            ),
        ),
        SectionPromptMode::RemoveDomain => (
            PendingPromptKind::RemoveDomainFromSection {
                sec_id: sec_id.to_string(),
            },
            tr(
                ru,
                "Отправьте домен(ы) для удаления из секции.\nОтмена: /cancel",
                "Send domain(s) to remove from this section.\nCancel: /cancel",
            ),
        ),
        SectionPromptMode::AddIp => (
            PendingPromptKind::AddIpToSection {
                sec_id: sec_id.to_string(),
            },
            tr(
                ru,
                "Отправьте IP/CIDR: частный IP (<code>192.168.1.50</code> или <code>lan:192.168.1.50</code>) для маршрутизации клиента, либо внешний IP/CIDR (<code>1.2.3.0/24</code> или <code>dst:8.8.8.8</code>) для адреса назначения.\nОтмена: /cancel",
                "Send IP/CIDR: private IP (<code>192.168.1.50</code> or <code>lan:192.168.1.50</code>) for client routing, or destination IP/CIDR (<code>1.2.3.0/24</code> or <code>dst:8.8.8.8</code>).\nCancel: /cancel",
            ),
        ),
        SectionPromptMode::UpdateFptn => (
            PendingPromptKind::UpdateFptnToken {
                sec_id: sec_id.to_string(),
            },
            tr(
                ru,
                "Отправьте новый токен доступа FPTN (<code>fptn://...</code>, <code>fptnb://...</code>, <code>fptn:...</code>, JSON или <code>.fptn</code>-файл).\nОтмена: /cancel",
                "Send the new FPTN access token (<code>fptn://...</code>, <code>fptnb://...</code>, <code>fptn:...</code>, JSON, or a <code>.fptn</code> file).\nCancel: /cancel",
            ),
        ),
    };

    set_chat_prompt(chat_id, kind);
    let kb = inline_kb(vec![vec![cb_btn(
        tr(ru, "Отмена", "Cancel"),
        &format!("sec_view {sec_id}"),
    )]]);
    BotReply::with_kb(format!("<b>{sec_label}</b>\n\n{msg}"), kb)
}

fn normalize_domain_token(raw: &str) -> Option<String> {
    let mut s = raw.trim().to_ascii_lowercase();
    if s.is_empty() {
        return None;
    }
    if let Some(rest) = s.strip_prefix("https://") {
        s = rest.to_string();
    } else if let Some(rest) = s.strip_prefix("http://") {
        s = rest.to_string();
    }
    if let Some((host, _)) = s.split_once('/') {
        s = host.to_string();
    }
    if let Some((host, _)) = s.split_once(':') {
        s = host.to_string();
    }
    let clean = s.trim_matches('.').trim().to_string();
    if clean.is_empty()
        || !clean.contains('.')
        || !clean
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_')
    {
        return None;
    }
    Some(clean)
}

async fn handle_add_domain_prompt(
    sec_id: &str,
    input: &str,
    chat_id: i64,
    state: &Arc<AppState>,
    core: &Arc<CoreManager>,
) -> BotReply {
    let domains: Vec<String> = input
        .split([',', ';', '\n', '\r', ' '])
        .filter_map(normalize_domain_token)
        .collect();
    let mut candidate = Box::new(state.data.read().await.clone());
    let ru = is_ru(&candidate);
    if domains.is_empty() {
        set_chat_prompt(
            chat_id,
            PendingPromptKind::AddDomainToSection {
                sec_id: sec_id.to_string(),
            },
        );
        return BotReply::text(tr(
            ru,
            "[!] Не найдено корректных доменов (пример: example.com). Повторите или отправьте /cancel.",
            "[!] No valid domain names found (e.g. example.com). Retry or send /cancel.",
        ));
    }

    let Some(sec_idx) = candidate.sections.iter().position(|s| s.id == sec_id) else {
        clear_chat_prompt(chat_id);
        return render_sections_list(state, 0, None).await;
    };

    let first_cond = candidate.sections[sec_idx].condition_refs.first().cloned();
    let mut added = 0usize;
    for dom in &domains {
        if !candidate.sections[sec_idx]
            .domains
            .iter()
            .chain(candidate.sections[sec_idx].user_domains.iter())
            .any(|d| d.eq_ignore_ascii_case(dom))
        {
            candidate.sections[sec_idx].user_domains.push(dom.clone());
            added += 1;
        }
        if let Some(ref cid) = first_cond
            && let Some(cond) = candidate.conditions.iter_mut().find(|c| &c.id == cid)
            && !cond.is_composite()
            && !cond
                .domains
                .iter()
                .chain(cond.user_domains.iter())
                .any(|d| d.eq_ignore_ascii_case(dom))
        {
            cond.user_domains.push(dom.clone());
        }
    }

    clear_chat_prompt(chat_id);
    let note = match commit_and_reload(state, core, candidate).await {
        Ok(()) => format!(
            "[OK] {}: {added} ({})",
            tr(ru, "Добавлено доменов", "Added domains"),
            escape_html(&domains.join(", "))
        ),
        Err(e) => format!("[ERR] {}", escape_html(&e.to_string())),
    };
    render_section_view(state, core, sec_id, Some(note)).await
}

async fn handle_remove_domain_prompt(
    sec_id: &str,
    input: &str,
    chat_id: i64,
    state: &Arc<AppState>,
    core: &Arc<CoreManager>,
) -> BotReply {
    let domains: Vec<String> = input
        .split([',', ';', '\n', '\r', ' '])
        .filter_map(normalize_domain_token)
        .collect();
    let mut candidate = Box::new(state.data.read().await.clone());
    let ru = is_ru(&candidate);
    if domains.is_empty() {
        set_chat_prompt(
            chat_id,
            PendingPromptKind::RemoveDomainFromSection {
                sec_id: sec_id.to_string(),
            },
        );
        return BotReply::text(tr(
            ru,
            "[!] Укажите домен (пример: example.com) или /cancel.",
            "[!] Specify a domain (e.g. example.com) or /cancel.",
        ));
    }

    let Some(sec_idx) = candidate.sections.iter().position(|s| s.id == sec_id) else {
        clear_chat_prompt(chat_id);
        return render_sections_list(state, 0, None).await;
    };

    let cond_refs = candidate.sections[sec_idx].condition_refs.clone();
    let mut removed = 0usize;
    let before =
        candidate.sections[sec_idx].domains.len() + candidate.sections[sec_idx].user_domains.len();
    candidate.sections[sec_idx]
        .domains
        .retain(|d| !domains.contains(&d.to_ascii_lowercase()));
    candidate.sections[sec_idx]
        .user_domains
        .retain(|d| !domains.contains(&d.to_ascii_lowercase()));
    let after =
        candidate.sections[sec_idx].domains.len() + candidate.sections[sec_idx].user_domains.len();
    removed += before.saturating_sub(after);

    for cid in &cond_refs {
        if let Some(cond) = candidate.conditions.iter_mut().find(|c| &c.id == cid) {
            let cb = cond.domains.len() + cond.user_domains.len();
            cond.domains
                .retain(|d| !domains.contains(&d.to_ascii_lowercase()));
            cond.user_domains
                .retain(|d| !domains.contains(&d.to_ascii_lowercase()));
            removed += cb.saturating_sub(cond.domains.len() + cond.user_domains.len());
        }
    }

    clear_chat_prompt(chat_id);
    let note = match commit_and_reload(state, core, candidate).await {
        Ok(()) => format!(
            "[OK] {}: {removed}",
            tr(ru, "Удалено записей", "Removed entries")
        ),
        Err(e) => format!("[ERR] {}", escape_html(&e.to_string())),
    };
    render_section_view(state, core, sec_id, Some(note)).await
}

fn parse_ip_or_cidr_token(raw: &str) -> Option<(bool, String)> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let (explicit_lan, clean) = if let Some(rest) = trimmed.strip_prefix("lan:") {
        (Some(true), rest.trim())
    } else if let Some(rest) = trimmed.strip_prefix("src:") {
        (Some(true), rest.trim())
    } else if let Some(rest) = trimmed.strip_prefix("dst:") {
        (Some(false), rest.trim())
    } else {
        (None, trimmed)
    };

    let (ip_part, prefix_opt) = match clean.split_once('/') {
        Some((ip_s, p_s)) => (ip_s.trim(), Some(p_s.trim().parse::<u8>().ok()?)),
        None => (clean, None),
    };
    let addr: IpAddr = ip_part.parse().ok()?;
    let max_prefix = match addr {
        IpAddr::V4(_) => 32,
        IpAddr::V6(_) => 128,
    };
    if let Some(pfx) = prefix_opt
        && pfx > max_prefix
    {
        return None;
    }

    let is_lan = explicit_lan.unwrap_or_else(|| {
        prefix_opt.is_none()
            && match addr {
                IpAddr::V4(v4) => v4.is_private() || v4.is_link_local(),
                IpAddr::V6(v6) => v6.is_unique_local() || v6.is_unicast_link_local(),
            }
    });

    let normalized = match prefix_opt {
        Some(pfx) => format!("{addr}/{pfx}"),
        None if is_lan => addr.to_string(),
        None => format!("{addr}/{max_prefix}"),
    };
    Some((is_lan, normalized))
}

async fn handle_add_ip_prompt(
    sec_id: &str,
    input: &str,
    chat_id: i64,
    state: &Arc<AppState>,
    core: &Arc<CoreManager>,
) -> BotReply {
    let tokens: Vec<(bool, String)> = input
        .split([',', ';', '\n', '\r', ' '])
        .filter_map(parse_ip_or_cidr_token)
        .collect();
    let mut candidate = Box::new(state.data.read().await.clone());
    let ru = is_ru(&candidate);
    if tokens.is_empty() {
        set_chat_prompt(
            chat_id,
            PendingPromptKind::AddIpToSection {
                sec_id: sec_id.to_string(),
            },
        );
        return BotReply::text(tr(
            ru,
            "[!] Неверный IP/CIDR (пример: 192.168.1.50 или 1.2.3.0/24). Повторите или /cancel.",
            "[!] Invalid IP/CIDR (e.g. 192.168.1.50 or 1.2.3.0/24). Retry or /cancel.",
        ));
    }

    let Some(sec_idx) = candidate.sections.iter().position(|s| s.id == sec_id) else {
        clear_chat_prompt(chat_id);
        return render_sections_list(state, 0, None).await;
    };
    let first_cond = candidate.sections[sec_idx].condition_refs.first().cloned();
    let mut added_labels = Vec::new();
    for (is_lan, val) in tokens {
        if is_lan {
            if !candidate.sections[sec_idx].fully_routed_ips.contains(&val) {
                candidate.sections[sec_idx]
                    .fully_routed_ips
                    .push(val.clone());
            }
            added_labels.push(format!("LAN:{val}"));
        } else {
            if !candidate.sections[sec_idx].user_subnets.contains(&val) {
                candidate.sections[sec_idx].user_subnets.push(val.clone());
            }
            if let Some(ref cid) = first_cond
                && let Some(cond) = candidate.conditions.iter_mut().find(|c| &c.id == cid)
                && !cond.user_subnets.contains(&val)
            {
                cond.user_subnets.push(val.clone());
            }
            added_labels.push(format!("DST:{val}"));
        }
    }

    clear_chat_prompt(chat_id);
    let note = match commit_and_reload(state, core, candidate).await {
        Ok(()) => format!("[OK] {}", escape_html(&added_labels.join(", "))),
        Err(e) => format!("[ERR] {}", escape_html(&e.to_string())),
    };
    render_section_view(state, core, sec_id, Some(note)).await
}

async fn handle_update_fptn_prompt(
    sec_id: &str,
    input: &str,
    chat_id: i64,
    state: &Arc<AppState>,
    core: &Arc<CoreManager>,
) -> BotReply {
    let trimmed = input.trim();
    let mut candidate = Box::new(state.data.read().await.clone());
    let ru = is_ru(&candidate);

    let Some(decoded) =
        decode_fptn_token_json_with_core_bin(trimmed, Some(&candidate.settings.core_bin_path))
    else {
        set_chat_prompt(
            chat_id,
            PendingPromptKind::UpdateFptnToken {
                sec_id: sec_id.to_string(),
            },
        );
        return BotReply::text(tr(
            ru,
            "[!] Не удалось декодировать токен FPTN. Проверьте формат (fptn://, fptnb://, JSON) или отправьте /cancel.",
            "[!] Failed to decode FPTN token. Verify format (fptn://, fptnb://, JSON) or send /cancel.",
        ));
    };

    let Some(sec) = candidate.sections.iter_mut().find(|s| s.id == sec_id) else {
        clear_chat_prompt(chat_id);
        return Box::pin(render_sections_list(state, 0, None)).await;
    };
    sec.fptn_access_token =
        normalize_fptn_token_input(trimmed).unwrap_or_else(|| trimmed.to_string());
    sec.connection_type = "fptn".to_string();
    sec.action = "fptn".to_string();
    sec.outbound_source_refs.clear();

    let srv_cnt = count_fptn_token_servers(&decoded);

    clear_chat_prompt(chat_id);
    let note = match commit_and_reload_with_warning_boxed(state, core, candidate).await {
        Ok(warn) => format!(
            "[OK] {}: {srv_cnt}{}",
            tr(
                ru,
                "Токен FPTN обновлён, серверов",
                "FPTN token updated, servers"
            ),
            format_reload_warn(warn)
        ),
        Err(e) => format!("[ERR] {}", escape_html(&e.to_string())),
    };
    Box::pin(render_section_view(state, core, sec_id, Some(note))).await
}

async fn prompt_source_fptn_input(chat_id: i64, state: &Arc<AppState>, src_id: &str) -> BotReply {
    let (ru, label) = {
        let data = state.data.read().await;
        let label = data
            .outbound_sources
            .iter()
            .find(|source| source.id == src_id)
            .map(|source| {
                let name = source.name.trim();
                if name.is_empty() {
                    source.id.clone()
                } else {
                    name.to_owned()
                }
            })
            .unwrap_or_else(|| src_id.to_owned());
        (is_ru(&data), label)
    };

    set_chat_prompt(
        chat_id,
        PendingPromptKind::UpdateSourceFptnToken {
            src_id: src_id.to_string(),
        },
    );
    let kb = inline_kb(vec![vec![cb_btn(
        tr(ru, "Отмена", "Cancel"),
        &format!("src_view {src_id}"),
    )]]);
    BotReply::with_kb(
        format!(
            "<b>{}</b>\n\n{}",
            escape_html(&label),
            tr(
                ru,
                "Отправьте новый токен доступа FPTN (<code>fptn://...</code>, <code>fptnb://...</code>, <code>fptn:...</code>, JSON или <code>.fptn</code>-файл).\nОтмена: /cancel",
                "Send the new FPTN access token (<code>fptn://...</code>, <code>fptnb://...</code>, <code>fptn:...</code>, JSON, or a <code>.fptn</code> file).\nCancel: /cancel",
            )
        ),
        kb,
    )
}

async fn handle_update_source_fptn_prompt(
    src_id: &str,
    input: &str,
    chat_id: i64,
    state: &Arc<AppState>,
    core: &Arc<CoreManager>,
) -> BotReply {
    let trimmed = input.trim();
    let mut candidate = Box::new(state.data.read().await.clone());
    let ru = is_ru(&candidate);

    let Some(decoded) =
        decode_fptn_token_json_with_core_bin(trimmed, Some(&candidate.settings.core_bin_path))
    else {
        set_chat_prompt(
            chat_id,
            PendingPromptKind::UpdateSourceFptnToken {
                src_id: src_id.to_string(),
            },
        );
        return BotReply::text(tr(
            ru,
            "[!] Не удалось декодировать токен FPTN. Проверьте формат (fptn://, fptnb://, JSON) или отправьте /cancel.",
            "[!] Failed to decode FPTN token. Verify format (fptn://, fptnb://, JSON) or send /cancel.",
        ));
    };

    let Some(src) = candidate
        .outbound_sources
        .iter_mut()
        .find(|s| s.id == src_id)
    else {
        clear_chat_prompt(chat_id);
        return Box::pin(render_sources_list(state, 0, None)).await;
    };
    src.fptn_access_token =
        normalize_fptn_token_input(trimmed).unwrap_or_else(|| trimmed.to_string());
    src.source_type = "fptn".to_string();
    src.last_updated_unix = unix_now_secs();

    let srv_cnt = count_fptn_token_servers(&decoded);

    clear_chat_prompt(chat_id);
    let note = match commit_and_reload_with_warning_boxed(state, core, candidate).await {
        Ok(warn) => format!(
            "[OK] {}: {srv_cnt}{}",
            tr(
                ru,
                "Токен FPTN обновлён, серверов",
                "FPTN token updated, servers"
            ),
            format_reload_warn(warn)
        ),
        Err(e) => format!("[ERR] {}", escape_html(&e.to_string())),
    };
    Box::pin(render_source_view(state, src_id, 0, Some(note))).await
}

// =========================================================================
// 4. Outbound Sources & Nodes
// =========================================================================

async fn render_sources_list(
    state: &Arc<AppState>,
    page: usize,
    notice: Option<String>,
) -> BotReply {
    let (ru, safe_page, total_pages, enabled_count, total_count, source_entries) = {
        let d = state.data.read().await;
        let (safe_page, total_pages, start, end) =
            paginate(d.outbound_sources.len(), page, PER_PAGE);
        let source_entries = d.outbound_sources[start..end]
            .iter()
            .map(OutboundSourceListEntry::from)
            .collect::<Vec<_>>();

        (
            is_ru(&d),
            safe_page,
            total_pages,
            d.outbound_sources.iter().filter(|src| src.enabled).count(),
            d.outbound_sources.len(),
            source_entries,
        )
    };

    let mut lines = Vec::new();
    if let Some(n) = notice {
        lines.push(n);
        lines.push(String::new());
    }
    lines.push(format!(
        "<b>{}</b> ({}/{})",
        tr(ru, "Источники и подписки", "Outbound Sources"),
        enabled_count,
        total_count
    ));

    let mut rows = Vec::new();
    if total_count == 0 {
        lines.push(
            tr(
                ru,
                "Источники не настроены.",
                "No outbound sources configured.",
            )
            .to_string(),
        );
    } else {
        for src in source_entries {
            let sname = src.display_name();
            let quota_str = src.quota_label();
            lines.push(format!(
                "{} <b>{}</b> (<code>{}</code>) | {}: {}{}",
                status_badge(src.enabled),
                escape_html(sname),
                escape_html(&src.source_type),
                tr(ru, "узлов", "nodes"),
                src.node_count,
                quota_str
            ));
            rows.push(vec![
                cb_btn(
                    &format!(
                        "{} {}",
                        status_badge(src.enabled),
                        truncate_label(sname, 22)
                    ),
                    &format!("src_view {}", src.id),
                ),
                cb_btn(
                    if src.enabled { "OFF" } else { "ON" },
                    &format!("src_tog {}", src.id),
                ),
            ]);
        }
    }

    add_pagination_row(&mut rows, "src_list", safe_page, total_pages);
    rows.push(vec![
        cb_btn(tr(ru, "+ Добавить URI/Sub", "+ Add URI/Sub"), "src_add"),
        cb_btn(
            tr(ru, "Обновить подписки", "Refresh Subs"),
            "src_refresh_all",
        ),
    ]);
    rows.push(vec![
        cb_btn("WARP", "src_warp"),
        cb_btn(tr(ru, "Ping всех узлов", "Ping All"), "src_ping"),
        cb_btn(tr(ru, "<- Меню", "<- Menu"), "menu"),
    ]);

    BotReply::with_kb(lines.join("\n"), inline_kb(rows))
}

struct SourceTagInputSnapshot {
    id: String,
    cached_tags: Vec<String>,
    proxy_links: Vec<String>,
    is_fptn: bool,
    fptn_access_token: String,
    fptn_sni: String,
    sni: String,
    fptn_bypass_method: String,
    fptn_preferred_server: String,
}

struct SourceDetailViewSnapshot {
    id: String,
    enabled: bool,
    name: String,
    source_type: String,
    subscription_hosts: Vec<String>,
    sub_upload_bytes: u64,
    sub_download_bytes: u64,
    sub_total_bytes: u64,
    sub_last_error: String,
    warp_ipv4: String,
    wg_endpoint: String,
}

impl From<&OutboundSource> for SourceDetailViewSnapshot {
    fn from(source: &OutboundSource) -> Self {
        Self {
            id: source.id.clone(),
            enabled: source.enabled,
            name: source.name.clone(),
            source_type: source.source_type.clone(),
            subscription_hosts: source
                .subscription_urls
                .iter()
                .map(|url| sanitize_url_host(url))
                .collect(),
            sub_upload_bytes: source.sub_upload_bytes,
            sub_download_bytes: source.sub_download_bytes,
            sub_total_bytes: source.sub_total_bytes,
            sub_last_error: source.sub_last_error.clone(),
            warp_ipv4: source.warp_ipv4.clone(),
            wg_endpoint: source.wg_endpoint.clone(),
        }
    }
}

fn source_tag_inputs_from_store(data: &RouterStoreData) -> Vec<SourceTagInputSnapshot> {
    data.outbound_sources
        .iter()
        .map(|source| {
            let is_fptn = source.source_type == "fptn";
            SourceTagInputSnapshot {
                id: source.id.clone(),
                cached_tags: source
                    .cached_nodes
                    .iter()
                    .map(|node| node.tag.clone())
                    .collect(),
                proxy_links: source.proxy_links.clone(),
                is_fptn,
                fptn_access_token: if is_fptn {
                    source.fptn_access_token.clone()
                } else {
                    String::new()
                },
                fptn_sni: if is_fptn {
                    source.fptn_sni.clone()
                } else {
                    String::new()
                },
                sni: if is_fptn {
                    source.sni.clone()
                } else {
                    String::new()
                },
                fptn_bypass_method: if is_fptn {
                    source.fptn_bypass_method.clone()
                } else {
                    String::new()
                },
                fptn_preferred_server: if is_fptn {
                    source.fptn_preferred_server.clone()
                } else {
                    String::new()
                },
            }
        })
        .collect()
}

fn collect_source_node_tags_for_view(source: &SourceTagInputSnapshot) -> Vec<String> {
    let mut tags = source.cached_tags.clone();
    let mut seen: HashSet<String> = tags.iter().cloned().collect();

    for (idx, link) in source.proxy_links.iter().enumerate() {
        if let Some(node) = parse_proxy_uri(link, idx)
            && seen.insert(node.tag.clone())
        {
            tags.push(node.tag);
        }
    }

    if source.is_fptn && !source.fptn_access_token.trim().is_empty() {
        let sni = if !source.fptn_sni.trim().is_empty() {
            source.fptn_sni.trim()
        } else {
            source.sni.trim()
        };
        for (tag, _) in expand_fptn_token_outbounds(
            &format!("fptn-{}", source.id),
            &source.fptn_access_token,
            sni,
            source.fptn_bypass_method.trim(),
            source.fptn_preferred_server.trim(),
        ) {
            if seen.insert(tag.clone()) {
                tags.push(tag);
            }
        }
    }

    tags
}

fn collect_all_source_node_tags_from_inputs(inputs: &[SourceTagInputSnapshot]) -> Vec<String> {
    let mut tags = Vec::new();
    let mut seen = HashSet::new();

    for source in inputs {
        for tag in &source.cached_tags {
            if seen.insert(tag.clone()) {
                tags.push(tag.clone());
            }
        }
        for (idx, link) in source.proxy_links.iter().enumerate() {
            if let Some(node) = parse_proxy_uri(link, idx)
                && seen.insert(node.tag.clone())
            {
                tags.push(node.tag);
            }
        }
        if source.is_fptn && !source.fptn_access_token.trim().is_empty() {
            let sni = if !source.fptn_sni.trim().is_empty() {
                source.fptn_sni.trim()
            } else {
                source.sni.trim()
            };
            for (tag, _) in expand_fptn_token_outbounds(
                &format!("fptn-{}", source.id),
                &source.fptn_access_token,
                sni,
                source.fptn_bypass_method.trim(),
                source.fptn_preferred_server.trim(),
            ) {
                if seen.insert(tag.clone()) {
                    tags.push(tag);
                }
            }
        }
    }

    tags
}

async fn render_source_view(
    state: &Arc<AppState>,
    src_id: &str,
    page: usize,
    notice: Option<String>,
) -> BotReply {
    let (ru, core_bin_path, src, tag_inputs) = {
        let data = state.data.read().await;
        let src = data
            .outbound_sources
            .iter()
            .find(|source| source.id == src_id)
            .map(SourceDetailViewSnapshot::from);
        let tag_inputs = if src.is_some() {
            source_tag_inputs_from_store(&data)
        } else {
            Vec::new()
        };
        (
            is_ru(&data),
            data.settings.core_bin_path.clone(),
            src,
            tag_inputs,
        )
    };
    let Some(src) = src else {
        return render_sources_list(
            state,
            0,
            Some(tr(ru, "[ERR] Источник не найден", "[ERR] Source not found").to_string()),
        )
        .await;
    };
    let all_tags = collect_all_source_node_tags_from_inputs(&tag_inputs);
    let Some(source_input) = tag_inputs.iter().find(|source| source.id == src.id) else {
        return render_sources_list(
            state,
            0,
            Some(tr(ru, "[ERR] Источник не найден", "[ERR] Source not found").to_string()),
        )
        .await;
    };
    let src_nodes = collect_source_node_tags_for_view(source_input);

    let sname = if src.name.trim().is_empty() {
        src.id.as_str()
    } else {
        src.name.trim()
    };

    let mut lines = Vec::new();
    if let Some(n) = notice {
        lines.push(n);
        lines.push(String::new());
    }
    lines.push(format!("<b>{}</b>", escape_html(sname)));
    lines.push(format!(
        "ID: <code>{}</code> | {} | {}: <code>{}</code>",
        escape_html(&src.id),
        status_badge(src.enabled),
        tr(ru, "Тип", "Type"),
        escape_html(&src.source_type)
    ));
    if !src.subscription_hosts.is_empty() {
        lines.push(format!(
            "URL ({}): <code>{}</code>",
            src.subscription_hosts.len(),
            escape_html(&src.subscription_hosts.join(", "))
        ));
    }
    if src.sub_total_bytes > 0 {
        let used = src.sub_upload_bytes.saturating_add(src.sub_download_bytes);
        lines.push(format!(
            "{}: {} / {}",
            tr(ru, "Трафик", "Traffic"),
            fmt_bytes(used),
            fmt_bytes(src.sub_total_bytes)
        ));
    }
    if !src.sub_last_error.is_empty() {
        lines.push(format!(
            "[!] {}: {}",
            tr(ru, "Ошибка", "Error"),
            escape_html(&src.sub_last_error)
        ));
    }
    if src.source_type == "warp" && !src.warp_ipv4.is_empty() {
        lines.push(format!(
            "WARP IP: <code>{}</code> | Endpoint: <code>{}</code>",
            escape_html(&src.warp_ipv4),
            escape_html(&src.wg_endpoint)
        ));
    }
    if source_input.is_fptn {
        let token_state = if source_input.fptn_access_token.trim().is_empty() {
            tr(ru, "[не задан]", "[not set]").to_string()
        } else if let Some(decoded) = decode_fptn_token_json_with_core_bin(
            &source_input.fptn_access_token,
            Some(&core_bin_path),
        ) {
            let server_count = count_fptn_token_servers(&decoded);
            format!("[OK] ({server_count} {})", tr(ru, "серв.", "servers"))
        } else {
            "[configured]".to_string()
        };
        lines.push(format!("FPTN Token: {token_state}"));
    }

    let mut rows = Vec::new();
    let mut action_row = vec![cb_btn(
        if src.enabled {
            tr(ru, "Выключить", "Disable")
        } else {
            tr(ru, "Включить", "Enable")
        },
        &format!("src_tog {}", src.id),
    )];
    if src.source_type == "subscription" {
        action_row.push(cb_btn(
            tr(ru, "Обновить", "Refresh"),
            &format!("src_refresh {}", src.id),
        ));
    }
    if src.source_type == "fptn" {
        action_row.push(cb_btn(
            tr(ru, "Обновить FPTN токен", "Update FPTN Token"),
            &format!("src_fptn {}", src.id),
        ));
    }
    rows.push(action_row);

    if !src_nodes.is_empty() {
        let (safe_page, total_pages, start, end) = paginate(src_nodes.len(), page, PER_PAGE);
        let page_tags = &src_nodes[start..end];
        let page_latencies = {
            let live = state.live.read().await;
            snapshot_node_latencies(&live, page_tags)
        };
        let all_tag_indexes: HashMap<&str, usize> = all_tags
            .iter()
            .enumerate()
            .map(|(index, tag)| (tag.as_str(), index))
            .collect();

        lines.push(format!(
            "\n<b>{} ({}):</b>",
            tr(ru, "Узлы", "Nodes"),
            src_nodes.len()
        ));
        for (tag, latency_ms) in page_tags.iter().zip(page_latencies) {
            let latency = latency_ms
                .map(|ms| format!(" ({ms} ms)"))
                .unwrap_or_default();
            lines.push(format!("- <code>{}</code>{latency}", escape_html(tag)));
            if let Some(global_idx) = all_tag_indexes.get(tag.as_str()) {
                rows.push(vec![cb_btn(
                    &format!("Exit IP: {}{latency}", truncate_label(tag, 20)),
                    &format!("src_exit {}", global_idx),
                )]);
            }
        }
        add_pagination_row(
            &mut rows,
            &format!("src_view {}", src.id),
            safe_page,
            total_pages,
        );
    }

    rows.push(vec![
        cb_btn(tr(ru, "Удалить", "Delete"), &format!("src_del {}", src.id)),
        cb_btn(tr(ru, "<- Источники", "<- Sources"), "src_list 0"),
    ]);

    BotReply::with_kb(lines.join("\n"), inline_kb(rows))
}

async fn handle_src_toggle(
    src_id: &str,
    state: &Arc<AppState>,
    core: &Arc<CoreManager>,
) -> BotReply {
    let mut candidate = Box::new(state.data.read().await.clone());
    let ru = is_ru(&candidate);
    let Some(src) = candidate
        .outbound_sources
        .iter_mut()
        .find(|s| s.id == src_id)
    else {
        return render_sources_list(
            state,
            0,
            Some(tr(ru, "[ERR] Источник не найден", "[ERR] Source not found").to_string()),
        )
        .await;
    };
    src.enabled = !src.enabled;
    let enabled_now = src.enabled;
    let note = match commit_and_reload_with_warning(state, core, candidate).await {
        Ok(warn) => format!(
            "[OK] {} -> {}{}",
            escape_html(src_id),
            status_badge(enabled_now),
            format_reload_warn(warn)
        ),
        Err(e) => format!("[ERR] {}", escape_html(&e.to_string())),
    };
    render_source_view(state, src_id, 0, Some(note)).await
}

async fn render_source_delete_confirm(state: &Arc<AppState>, src_id: &str) -> BotReply {
    let (ru, label) = {
        let data = state.data.read().await;
        let label = data
            .outbound_sources
            .iter()
            .find(|source| source.id == src_id)
            .map(|source| {
                if source.name.is_empty() {
                    source.id.as_str()
                } else {
                    source.name.as_str()
                }
            })
            .unwrap_or(src_id)
            .to_string();
        (is_ru(&data), label)
    };

    let kb = inline_kb(vec![vec![
        cb_btn(
            tr(ru, "Подтвердить удаление", "Confirm Delete"),
            &format!("src_del_ok {src_id}"),
        ),
        cb_btn(tr(ru, "Отмена", "Cancel"), &format!("src_view {src_id}")),
    ]]);

    BotReply::with_kb(
        format!(
            "<b>{}</b>\n\n{} <code>{}</code>?",
            tr(ru, "Удаление источника", "Delete Source"),
            tr(ru, "Удалить источник", "Delete source"),
            escape_html(&label)
        ),
        kb,
    )
}

async fn handle_src_delete(
    src_id: &str,
    state: &Arc<AppState>,
    core: &Arc<CoreManager>,
) -> BotReply {
    let mut candidate = Box::new(state.data.read().await.clone());
    let ru = is_ru(&candidate);
    let before = candidate.outbound_sources.len();
    candidate.outbound_sources.retain(|s| s.id != src_id);
    if candidate.outbound_sources.len() == before {
        return render_sources_list(
            state,
            0,
            Some(tr(ru, "[ERR] Источник не найден", "[ERR] Source not found").to_string()),
        )
        .await;
    }
    for sec in &mut candidate.sections {
        sec.outbound_source_refs.retain(|r| r != src_id);
    }
    let note = match commit_and_reload(state, core, candidate).await {
        Ok(()) => format!(
            "[OK] {} <code>{}</code>",
            tr(ru, "Удалён источник", "Deleted source"),
            escape_html(src_id)
        ),
        Err(e) => format!("[ERR] {}", escape_html(&e.to_string())),
    };
    render_sources_list(state, 0, Some(note)).await
}

async fn handle_src_refresh(
    src_id: &str,
    state: &Arc<AppState>,
    core: &Arc<CoreManager>,
) -> BotReply {
    let ru = current_is_ru(state).await;
    let res = if src_id.is_empty() {
        Box::pin(core.refresh_all_subscriptions()).await
    } else {
        Box::pin(core.refresh_subscription_source(src_id)).await
    };
    let note = match res {
        Ok(cnt) => format!(
            "[OK] {}: {cnt}",
            tr(ru, "Обновлено подписок", "Refreshed subscriptions")
        ),
        Err(e) => format!("[ERR] {}", escape_html(&e.to_string())),
    };
    if src_id.is_empty() {
        render_sources_list(state, 0, Some(note)).await
    } else {
        render_source_view(state, src_id, 0, Some(note)).await
    }
}

async fn handle_src_warp(state: &Arc<AppState>, core: &Arc<CoreManager>) -> BotReply {
    let ru = current_is_ru(state).await;
    match Box::pin(core.register_warp_source()).await {
        Ok(val) => {
            let ipv4 = val.get("ipv4").and_then(Value::as_str).unwrap_or("-");
            let ep = val.get("endpoint").and_then(Value::as_str).unwrap_or("-");
            let note = format!(
                "[OK] WARP {}: <code>{}</code> ({})",
                tr(ru, "подключён", "registered"),
                escape_html(ipv4),
                escape_html(ep)
            );
            render_source_view(state, "warp_cf", 0, Some(note)).await
        }
        Err(e) => {
            let note = format!("[ERR] WARP: {}", escape_html(&e.to_string()));
            render_sources_list(state, 0, Some(note)).await
        }
    }
}

async fn handle_ping_all(state: &Arc<AppState>, core: &Arc<CoreManager>) -> BotReply {
    let results = Box::pin(core.probe_all_nodes_rtt()).await;
    let ru = current_is_ru(state).await;

    let mut entries: Vec<(String, u32)> = results.into_iter().collect();
    entries.sort_by(|a, b| a.1.cmp(&b.1).then_with(|| a.0.cmp(&b.0)));

    let mut lines = vec![format!(
        "<b>{}</b> ({})",
        tr(ru, "Задержка узлов (RTT)", "Node Latency (RTT)"),
        entries.len()
    )];
    if entries.is_empty() {
        lines.push(
            tr(
                ru,
                "Нет доступных узлов или ядро не отвечает.",
                "No reachable nodes or core did not respond.",
            )
            .to_string(),
        );
    } else {
        let mut table = String::from("<pre>");
        for (tag, ms) in entries.iter().take(20) {
            table.push_str(&format!("{:>4} ms  {}\n", ms, escape_html(tag)));
        }
        table.push_str("</pre>");
        lines.push(table);
        if entries.len() > 20 {
            lines.push(format!("... +{}", entries.len() - 20));
        }
    }

    let kb = inline_kb(vec![vec![
        cb_btn(tr(ru, "Повторить Ping", "Ping Again"), "src_ping"),
        cb_btn(tr(ru, "<- Источники", "<- Sources"), "src_list 0"),
        cb_btn(tr(ru, "Меню", "Menu"), "menu"),
    ]]);
    BotReply::with_kb(lines.join("\n"), kb)
}

async fn handle_src_exit(
    idx_or_tag: &str,
    state: &Arc<AppState>,
    core: &Arc<CoreManager>,
) -> BotReply {
    let (ru, tag_inputs) = {
        let data = state.data.read().await;
        (is_ru(&data), source_tag_inputs_from_store(&data))
    };
    let all_tags = collect_all_source_node_tags_from_inputs(&tag_inputs);
    let tag = if let Ok(idx) = idx_or_tag.parse::<usize>() {
        match all_tags.get(idx) {
            Some(tag) => tag.clone(),
            None => {
                return render_sources_list(
                    state,
                    0,
                    Some(tr(ru, "[ERR] Узел не найден", "[ERR] Node not found").to_string()),
                )
                .await;
            }
        }
    } else {
        idx_or_tag.to_string()
    };

    let (exit_val, rtt_ms) = tokio::join!(
        Box::pin(core.probe_node_exit_ip(&tag)),
        Box::pin(core.probe_single_node_rtt(&tag))
    );
    let ip = exit_val
        .get("ip")
        .or_else(|| exit_val.get("exit_ip"))
        .and_then(Value::as_str)
        .unwrap_or("-");
    let country = exit_val
        .get("country")
        .or_else(|| exit_val.get("country_code"))
        .and_then(Value::as_str)
        .unwrap_or("-");
    let err = exit_val.get("error").and_then(Value::as_str).unwrap_or("");

    let mut msg = format!(
        "<b>{}</b>\n{}: <code>{}</code>\nRTT: <code>{} ms</code>\nExit IP: <code>{}</code> ({})",
        tr(ru, "Проверка узла", "Node Exit Probe"),
        tr(ru, "Узел", "Node"),
        escape_html(&tag),
        rtt_ms,
        escape_html(ip),
        escape_html(country)
    );
    if !err.is_empty() {
        msg.push_str(&format!("\n[!] {}", escape_html(err)));
    }
    let kb = inline_kb(vec![vec![
        cb_btn(tr(ru, "<- Источники", "<- Sources"), "src_list 0"),
        cb_btn(tr(ru, "Меню", "Menu"), "menu"),
    ]]);
    BotReply::with_kb(msg, kb)
}

struct ParsedImportPayload {
    sub_urls: Vec<String>,
    uri_lines: Vec<String>,
    parsed_nodes: Vec<ParsedProxyNode>,
    fptn_tokens: Vec<(String, Value)>,
}

#[inline(never)]
fn parse_import_payload(trimmed: &str, core_bin: &str) -> ParsedImportPayload {
    let mut sub_urls: Vec<String> = Vec::new();
    let mut uri_lines: Vec<String> = Vec::new();
    let mut parsed_nodes: Vec<ParsedProxyNode> = Vec::new();
    let mut fptn_tokens: Vec<(String, Value)> = Vec::new();

    let has_multiple_uri_lines = trimmed.lines().skip(1).any(|l| {
        let s = l.trim().to_ascii_lowercase();
        !s.is_empty()
            && (s.starts_with("http://")
                || s.starts_with("https://")
                || s.contains("://")
                || s.starts_with("fptn:")
                || s.starts_with("fptnb:"))
    });
    let allow_whole_payload = trimmed.starts_with('{') || !has_multiple_uri_lines;
    if allow_whole_payload
        && let Some(decoded) = decode_fptn_token_json_with_core_bin(trimmed, Some(core_bin))
    {
        let norm = normalize_fptn_token_input(trimmed).unwrap_or_else(|| trimmed.to_string());
        fptn_tokens.push((norm, decoded));
    } else {
        for (idx, raw_line) in trimmed.lines().enumerate() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if line.starts_with("https://") || line.starts_with("http://") {
                if !sub_urls.contains(&line.to_string()) {
                    sub_urls.push(line.to_string());
                }
                continue;
            }
            let lower_line = line.to_ascii_lowercase();
            if (lower_line.starts_with("fptn:")
                || lower_line.starts_with("fptn//")
                || lower_line.starts_with("fptnb:")
                || lower_line.starts_with("fptnb//"))
                && let Some(decoded) = decode_fptn_token_json_with_core_bin(line, Some(core_bin))
            {
                let norm = normalize_fptn_token_input(line).unwrap_or_else(|| line.to_string());
                fptn_tokens.push((norm, decoded));
                continue;
            }
            if let Some(node) = parse_proxy_uri(line, idx) {
                uri_lines.push(line.to_string());
                if !parsed_nodes.iter().any(|n| n.tag == node.tag) {
                    parsed_nodes.push(node);
                }
            }
        }
    }

    // Fallback: raw base64 subscription payload pasted directly
    if sub_urls.is_empty() && parsed_nodes.is_empty() && fptn_tokens.is_empty() {
        let b64_nodes = CoreManager::parse_subscription_payload(trimmed);
        for n in b64_nodes {
            if !n.raw_uri.is_empty() {
                uri_lines.push(n.raw_uri.clone());
            }
            if !parsed_nodes.iter().any(|x| x.tag == n.tag) {
                parsed_nodes.push(n);
            }
        }
    }

    ParsedImportPayload {
        sub_urls,
        uri_lines,
        parsed_nodes,
        fptn_tokens,
    }
}

async fn handle_import_subscription_or_uri(
    input: &str,
    chat_id: i64,
    state: &Arc<AppState>,
    core: &Arc<CoreManager>,
) -> BotReply {
    let trimmed = input.trim();
    let ru = current_is_ru(state).await;
    if trimmed.is_empty() {
        set_chat_prompt(chat_id, PendingPromptKind::AddSubscriptionOrUri);
        return BotReply::text(tr(
            ru,
            "[!] Пустой ввод. Отправьте HTTPS-подписку или URI узла, либо /cancel.",
            "[!] Empty input. Send an HTTPS subscription URL or proxy URI, or /cancel.",
        ));
    }

    let core_bin = {
        let d = state.data.read().await;
        d.settings.core_bin_path.clone()
    };

    let ParsedImportPayload {
        sub_urls,
        uri_lines,
        parsed_nodes,
        fptn_tokens,
    } = parse_import_payload(trimmed, &core_bin);

    if sub_urls.is_empty() && parsed_nodes.is_empty() && fptn_tokens.is_empty() {
        set_chat_prompt(chat_id, PendingPromptKind::AddSubscriptionOrUri);
        return BotReply::text(tr(
            ru,
            "[!] Не удалось распознать URL подписки или прокси-URI. Повторите или отправьте /cancel.",
            "[!] Could not parse subscription URL or proxy URI. Retry or send /cancel.",
        ));
    }

    let mut candidate = Box::new(state.data.read().await.clone());
    let existing_ids: Vec<String> = candidate
        .outbound_sources
        .iter()
        .map(|s| s.id.clone())
        .collect();
    let mut created_ids: Vec<String> = Vec::new();
    let mut created_sub_ids: Vec<String> = Vec::new();
    let now = unix_now_secs();

    if !sub_urls.is_empty() {
        let new_id = unique_id("src_sub", &existing_ids);
        let host_label = sanitize_url_host(&sub_urls[0]);
        candidate.outbound_sources.push(OutboundSource {
            id: new_id.clone(),
            enabled: true,
            name: format!("Sub ({host_label})"),
            source_type: "subscription".to_string(),
            subscription_urls: sub_urls,
            subscription_update_enabled: true,
            last_updated_unix: now,
            ..Default::default()
        });
        created_ids.push(new_id.clone());
        created_sub_ids.push(new_id);
    }

    if !parsed_nodes.is_empty() {
        let mut all_ids = existing_ids.clone();
        all_ids.extend(created_ids.clone());
        let new_id = unique_id("src_uri", &all_ids);
        let label = if parsed_nodes.len() == 1 {
            parsed_nodes[0].tag.clone()
        } else {
            format!("Links ({})", parsed_nodes.len())
        };
        candidate.outbound_sources.push(OutboundSource {
            id: new_id.clone(),
            enabled: true,
            name: label,
            source_type: "proxy_links".to_string(),
            proxy_links: uri_lines,
            cached_nodes: parsed_nodes.clone(),
            last_updated_unix: now,
            ..Default::default()
        });
        created_ids.push(new_id);
    }

    for (tok, decoded) in fptn_tokens {
        let mut all_ids = existing_ids.clone();
        all_ids.extend(created_ids.clone());
        let new_id = unique_id("src_fptn", &all_ids);
        let svc_name = decoded
            .get("service_name")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty());
        let name = match svc_name {
            Some(svc) => format!("FPTN ({svc})"),
            None => "FPTN Source".to_string(),
        };
        candidate.outbound_sources.push(OutboundSource {
            id: new_id.clone(),
            enabled: true,
            name,
            source_type: "fptn".to_string(),
            fptn_access_token: tok,
            last_updated_unix: now,
            ..Default::default()
        });
        created_ids.push(new_id);
    }

    clear_chat_prompt(chat_id);
    if let Err(e) = menu_commit_and_sync_boxed(state, candidate).await {
        return menu_render_sources_list_boxed(
            state,
            0,
            Some(format!("[ERR] {}", escape_html(&e.to_string()))),
        )
        .await;
    }

    for sid in &created_sub_ids {
        let _ = menu_refresh_sub_boxed(core, sid).await;
    }
    let reload_warn = format_reload_warn(
        menu_apply_or_reload_boxed(core)
            .await
            .err()
            .map(|e| e.to_string()),
    );

    if let Some(first_id) = created_ids.first() {
        let note = format!(
            "[OK] {}: {}{}",
            tr(ru, "Источник добавлен", "Source added"),
            escape_html(&created_ids.join(", ")),
            reload_warn
        );
        return menu_render_source_view_boxed(state, first_id, 0, Some(note)).await;
    }
    menu_render_sources_list_boxed(state, 0, None).await
}

// =========================================================================
// 5. Inbound VPN Servers
// =========================================================================

fn resolve_public_host_override<'a>(
    srv: &InboundServer,
    subscription_host: &'a str,
    wan_ip: &'a str,
) -> Option<&'a str> {
    if !srv.public_host.trim().is_empty() {
        None
    } else if !subscription_host.trim().is_empty() {
        Some(subscription_host.trim())
    } else if !wan_ip.trim().is_empty() {
        Some(wan_ip.trim())
    } else {
        None
    }
}

async fn render_servers_list(
    state: &Arc<AppState>,
    page: usize,
    notice: Option<String>,
) -> BotReply {
    let (ru, safe_page, total_pages, enabled_count, total_count, server_entries) = {
        let d = state.data.read().await;
        let (safe_page, total_pages, start, end) = paginate(d.servers.len(), page, PER_PAGE);
        let server_entries = d.servers[start..end]
            .iter()
            .map(InboundServerListEntry::from)
            .collect::<Vec<_>>();

        (
            is_ru(&d),
            safe_page,
            total_pages,
            d.servers.iter().filter(|srv| srv.enabled).count(),
            d.servers.len(),
            server_entries,
        )
    };

    let mut lines = Vec::new();
    if let Some(n) = notice {
        lines.push(n);
        lines.push(String::new());
    }
    lines.push(format!(
        "<b>{}</b> ({}/{})",
        tr(ru, "Входящие VPN-серверы", "Inbound VPN Servers"),
        enabled_count,
        total_count
    ));

    let mut rows = Vec::new();
    if total_count == 0 {
        lines.push(tr(ru, "Серверов пока нет.", "No inbound servers configured.").to_string());
    } else {
        for srv in server_entries {
            let label = srv.display_name();
            lines.push(format!(
                "{} <b>{}</b> | <code>{}</code> :{} | {}: {}",
                status_badge(srv.enabled),
                escape_html(label),
                escape_html(&srv.protocol),
                srv.listen_port,
                tr(ru, "клиенты", "clients"),
                srv.client_count
            ));
            rows.push(vec![
                cb_btn(
                    &format!(
                        "{} {} :{}",
                        status_badge(srv.enabled),
                        truncate_label(label, 18),
                        srv.listen_port
                    ),
                    &format!("srv_view {}", srv.id),
                ),
                cb_btn(
                    if srv.enabled { "OFF" } else { "ON" },
                    &format!("srv_tog {}", srv.id),
                ),
            ]);
        }
    }

    add_pagination_row(&mut rows, "srv_list", safe_page, total_pages);
    rows.push(vec![
        cb_btn(tr(ru, "+ Новый сервер", "+ New Server"), "srv_new_menu"),
        cb_btn(tr(ru, "Экспорт подписки", "Export Sub"), "srv_sub"),
    ]);
    rows.push(vec![cb_btn(tr(ru, "<- Меню", "<- Menu"), "menu")]);

    BotReply::with_kb(lines.join("\n"), inline_kb(rows))
}

async fn render_server_view(
    state: &Arc<AppState>,
    srv_id: &str,
    notice: Option<String>,
) -> BotReply {
    let (ru, server) = {
        let data = state.data.read().await;
        (
            is_ru(&data),
            data.servers
                .iter()
                .find(|server| server.id == srv_id)
                .map(ServerDetailViewSnapshot::from),
        )
    };

    let Some(server) = server else {
        return render_servers_list(
            state,
            0,
            Some(tr(ru, "[ERR] Сервер не найден", "[ERR] Server not found").to_string()),
        )
        .await;
    };

    let mut lines = Vec::new();
    if let Some(n) = notice {
        lines.push(n);
        lines.push(String::new());
    }
    lines.push(format!("<b>{}</b>", escape_html(server.display_name())));
    lines.push(format!(
        "ID: <code>{}</code> | {}",
        escape_html(&server.id),
        status_badge(server.enabled)
    ));
    lines.push(format!(
        "{}: <code>{}</code> | {}: <code>{}</code> | {}: <code>{}</code>",
        tr(ru, "Протокол", "Protocol"),
        escape_html(&server.protocol),
        tr(ru, "Порт", "Port"),
        server.listen_port,
        tr(ru, "Защита", "Security"),
        escape_html(server.security_label())
    ));
    if !server.public_host.is_empty() {
        lines.push(format!(
            "Host: <code>{}</code>",
            escape_html(&server.public_host)
        ));
    }
    lines.push(format!(
        "{}: <code>{}</code> | {}: {}",
        tr(ru, "Маршрутизация", "Routing"),
        escape_html(server.routing_mode_label()),
        tr(ru, "Клиенты", "Clients"),
        server.client_count
    ));

    let mut rows = vec![vec![
        cb_btn(
            if server.enabled {
                tr(ru, "Выключить", "Disable")
            } else {
                tr(ru, "Включить", "Enable")
            },
            &format!("srv_tog {}", server.id),
        ),
        cb_btn(
            tr(ru, "Share URI", "Share URI"),
            &format!("srv_uri {}", server.id),
        ),
    ]];
    if server.protocol == "awg" || server.protocol == "wireguard" {
        rows.push(vec![cb_btn(
            tr(ru, "Скачать .conf", "Download .conf"),
            &format!("srv_wg {}", server.id),
        )]);
    }
    rows.push(vec![
        cb_btn(
            &format!("{} ({})", tr(ru, "Клиенты", "Clients"), server.client_count),
            &format!("srv_clients {} 0", server.id),
        ),
        cb_btn(tr(ru, "<- Серверы", "<- Servers"), "srv_list 0"),
    ]);

    BotReply::with_kb(lines.join("\n"), inline_kb(rows))
}

async fn handle_srv_toggle(
    srv_id: &str,
    state: &Arc<AppState>,
    core: &Arc<CoreManager>,
) -> BotReply {
    let mut candidate = Box::new(state.data.read().await.clone());
    let ru = is_ru(&candidate);
    let Some(srv) = candidate.servers.iter_mut().find(|s| s.id == srv_id) else {
        return render_servers_list(
            state,
            0,
            Some(tr(ru, "[ERR] Сервер не найден", "[ERR] Server not found").to_string()),
        )
        .await;
    };
    srv.enabled = !srv.enabled;
    let enabled_now = srv.enabled;
    let note = match commit_and_reload(state, core, candidate).await {
        Ok(()) => format!(
            "[OK] {} -> {}",
            escape_html(srv_id),
            status_badge(enabled_now)
        ),
        Err(e) => format!("[ERR] {}", escape_html(&e.to_string())),
    };
    render_server_view(state, srv_id, Some(note)).await
}

async fn handle_srv_uri(srv_id: &str, state: &Arc<AppState>) -> BotReply {
    let snapshot = {
        let data = state.data.read().await;
        data.servers
            .iter()
            .find(|server| server.id == srv_id)
            .map(|server| {
                (
                    is_ru(&data),
                    server.clone(),
                    data.settings.server_subscription_host.clone(),
                )
            })
    };
    let Some((ru, srv, subscription_host)) = snapshot else {
        return render_servers_list(state, 0, None).await;
    };
    let (_lan, wan_ip) = detect_router_ips();
    let host_ov = resolve_public_host_override(&srv, &subscription_host, &wan_ip);
    let uri = build_server_share_uri(&srv, host_ov);

    let kb = inline_kb(vec![vec![
        cb_btn(
            tr(ru, "<- Сервер", "<- Server"),
            &format!("srv_view {}", srv.id),
        ),
        cb_btn(tr(ru, "<- Серверы", "<- Servers"), "srv_list 0"),
    ]]);
    BotReply::with_kb(
        format!(
            "<b>{} — {}</b>\n\n<pre><code>{}</code></pre>",
            tr(ru, "Клиентская ссылка", "Client Share URI"),
            escape_html(&srv.label),
            escape_html(&uri)
        ),
        kb,
    )
}

async fn handle_srv_wg(srv_id: &str, state: &Arc<AppState>) -> BotReply {
    let snapshot = {
        let data = state.data.read().await;
        data.servers
            .iter()
            .find(|server| server.id == srv_id)
            .map(|server| {
                (
                    is_ru(&data),
                    server.clone(),
                    data.settings.server_subscription_host.clone(),
                )
            })
    };
    let Some((ru, srv, subscription_host)) = snapshot else {
        return render_servers_list(state, 0, None).await;
    };
    let (_lan, wan_ip) = detect_router_ips();
    let host_ov = resolve_public_host_override(&srv, &subscription_host, &wan_ip);
    let conf = build_server_wg_conf(&srv, host_ov);
    let safe_name: String = srv
        .id
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let filename = format!("{safe_name}.conf");
    let kb = inline_kb(vec![vec![cb_btn(
        tr(ru, "<- Сервер", "<- Server"),
        &format!("srv_view {}", srv.id),
    )]]);
    let caption = format!("{} ({})", srv.label, srv.protocol);
    BotReply::with_doc(
        format!(
            "<b>{}</b>: <code>{}</code>",
            tr(ru, "Конфигурация WireGuard / AWG", "WireGuard / AWG Config"),
            escape_html(&filename)
        ),
        Some(kb),
        filename,
        conf.into_bytes(),
        caption,
    )
}

async fn handle_srv_sub(state: &Arc<AppState>) -> BotReply {
    let (ru, servers, subscription_host, subscription_format) = {
        let data = state.data.read().await;
        (
            is_ru(&data),
            data.servers
                .iter()
                .filter(|server| server.enabled)
                .cloned()
                .collect::<Vec<_>>(),
            data.settings.server_subscription_host.clone(),
            data.settings.server_subscription_format.clone(),
        )
    };
    let enabled_cnt = servers.len();
    if enabled_cnt == 0 {
        return render_servers_list(
            state,
            0,
            Some(
                tr(
                    ru,
                    "[!] Нет включённых входящих серверов для экспорта.",
                    "[!] No enabled inbound servers to export.",
                )
                .to_string(),
            ),
        )
        .await;
    }

    let (_lan, wan_ip) = detect_router_ips();
    let host_ov = (!subscription_host.trim().is_empty())
        .then_some(subscription_host.trim())
        .or((!wan_ip.trim().is_empty()).then_some(wan_ip.as_str()));
    let fmt = if subscription_format.trim().is_empty() {
        "plain"
    } else {
        subscription_format.trim()
    };
    let payload =
        build_router_subscription_payload_from_snapshot(&servers, &subscription_host, host_ov, fmt);
    let kb = inline_kb(vec![vec![cb_btn(
        tr(ru, "<- Серверы", "<- Servers"),
        "srv_list 0",
    )]]);
    BotReply::with_doc(
        format!(
            "<b>{}</b>\n{}: {enabled_cnt} | {}: <code>{}</code>",
            tr(
                ru,
                "Подписка серверов роутера",
                "Router Server Subscription"
            ),
            tr(ru, "Активных серверов", "Enabled servers"),
            tr(ru, "Формат", "Format"),
            escape_html(fmt)
        ),
        Some(kb),
        "tachyon-subscription.txt",
        payload.into_bytes(),
        format!("Tachyon Servers ({enabled_cnt})"),
    )
}

async fn render_server_new_menu(state: &Arc<AppState>) -> BotReply {
    let ru = current_is_ru(state).await;
    let mut rows = Vec::new();
    for chunk in SERVER_PROTOCOLS.chunks(2) {
        let row = chunk
            .iter()
            .map(|&p| cb_btn(&p.to_uppercase(), &format!("srv_create {p}")))
            .collect();
        rows.push(row);
    }
    rows.push(vec![cb_btn(
        tr(ru, "<- Серверы", "<- Servers"),
        "srv_list 0",
    )]);
    BotReply::with_kb(
        tr(
            ru,
            "<b>Новый входящий VPN-сервер</b>\n\nВыберите протокол для авто-настройки:",
            "<b>New Inbound VPN Server</b>\n\nSelect protocol to auto-configure:",
        ),
        inline_kb(rows),
    )
}

fn pick_free_server_port(d: &RouterStoreData, preferred: u16) -> u16 {
    let mut used: HashSet<u16> = HashSet::new();
    used.insert(d.settings.listen_port);
    used.insert(1602);
    used.insert(1080);
    used.insert(53);
    used.insert(4534);
    used.insert(4535);
    if d.settings.direct_bypass_port > 0 {
        used.insert(d.settings.direct_bypass_port);
    }
    for s in &d.servers {
        used.insert(s.listen_port);
    }
    if preferred > 0 && !used.contains(&preferred) {
        return preferred;
    }
    for port in 20000..=55000 {
        if !used.contains(&port) {
            return port;
        }
    }
    44300
}

fn json_str(v: &Value, key: &str) -> String {
    v.get(key).and_then(Value::as_str).unwrap_or("").to_string()
}

fn json_u16(v: &Value, key: &str) -> u16 {
    v.get(key).and_then(Value::as_u64).unwrap_or(0) as u16
}

fn json_u32(v: &Value, key: &str) -> u32 {
    v.get(key).and_then(Value::as_u64).unwrap_or(0) as u32
}

fn json_u64(v: &Value, key: &str) -> u64 {
    v.get(key).and_then(Value::as_u64).unwrap_or(0)
}

fn json_bool(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}

async fn handle_srv_create(
    proto_raw: &str,
    state: &Arc<AppState>,
    core: &Arc<CoreManager>,
) -> BotReply {
    let proto = proto_raw.trim().to_ascii_lowercase();
    let mut candidate = Box::new(state.data.read().await.clone());
    let ru = is_ru(&candidate);

    if proto.is_empty() || !SERVER_PROTOCOLS.contains(&proto.as_str()) {
        return render_server_new_menu(state).await;
    }

    let cfg = auto_configure_server(&proto);
    let preferred_port = json_u16(&cfg, "listen_port");
    let listen_port = pick_free_server_port(&candidate, preferred_port);
    let existing_ids: Vec<String> = candidate.servers.iter().map(|s| s.id.clone()).collect();
    let srv_id = unique_id(&format!("srv_{proto}"), &existing_ids);
    let (_lan, wan_ip) = detect_router_ips();
    let public_host = if !candidate
        .settings
        .server_subscription_host
        .trim()
        .is_empty()
    {
        candidate
            .settings
            .server_subscription_host
            .trim()
            .to_string()
    } else {
        wan_ip
    };

    let mut security = json_str(&cfg, "security");
    if security.is_empty() && matches!(proto.as_str(), "trojan" | "anytls") {
        security = "tls".to_string();
    }

    let srv = InboundServer {
        id: srv_id.clone(),
        enabled: true,
        label: format!("{} :{}", proto.to_uppercase(), listen_port),
        protocol: json_str(&cfg, "protocol").if_empty_then(&proto),
        listen: "0.0.0.0".to_string(),
        listen_port,
        public_host,
        open_firewall_port: true,
        routing_mode: "rules".to_string(),
        security,
        server_uuid: json_str(&cfg, "server_uuid"),
        server_username: json_str(&cfg, "server_username"),
        password: json_str(&cfg, "password"),
        method: json_str(&cfg, "method"),
        vless_flow: json_str(&cfg, "vless_flow"),
        client_fingerprint: json_str(&cfg, "client_fingerprint"),
        reality_handshake_server: json_str(&cfg, "reality_handshake_server"),
        reality_handshake_server_port: json_u16(&cfg, "reality_handshake_server_port"),
        reality_private_key: json_str(&cfg, "reality_private_key"),
        reality_public_key: json_str(&cfg, "reality_public_key"),
        reality_short_id: json_str(&cfg, "reality_short_id"),
        transport: json_str(&cfg, "transport"),
        tewfai_uuid: json_str(&cfg, "tewfai_uuid"),
        tewfai_password: json_str(&cfg, "tewfai_password"),
        tewfai_inbound_transport: json_str(&cfg, "tewfai_inbound_transport"),
        tewfai_inner_cipher: json_str(&cfg, "tewfai_inner_cipher"),
        tewfai_shaper_profile: json_str(&cfg, "tewfai_shaper_profile"),
        tewfai_morph_profile: json_str(&cfg, "tewfai_morph_profile"),
        tewfai_pqc_enabled: json_bool(&cfg, "tewfai_pqc_enabled"),
        wdtt_mode: json_str(&cfg, "wdtt_mode"),
        wdtt_obfs: json_str(&cfg, "wdtt_obfs"),
        wdtt_network: json_str(&cfg, "wdtt_network"),
        wdtt_mtu: json_u16(&cfg, "wdtt_mtu"),
        hysteria2_obfs_type: json_str(&cfg, "hysteria2_obfs_type"),
        hysteria2_obfs_password: json_str(&cfg, "hysteria2_obfs_password"),
        hysteria2_up_mbps: json_u64(&cfg, "hysteria2_up_mbps"),
        hysteria2_down_mbps: json_u64(&cfg, "hysteria2_down_mbps"),
        tuic_congestion_control: json_str(&cfg, "tuic_congestion_control"),
        shadowtls_handshake_server: json_str(&cfg, "shadowtls_handshake_server"),
        shadowtls_handshake_server_port: json_u16(&cfg, "shadowtls_handshake_server_port"),
        shadowtls_version: json_u16(&cfg, "shadowtls_version") as u8,
        mtproto_secret: json_str(&cfg, "mtproto_secret"),
        mtproto_faketls: json_str(&cfg, "mtproto_faketls"),
        mtproto_padding: json_bool(&cfg, "mtproto_padding"),
        mtproto_tolerate_time_skewness: json_bool(&cfg, "mtproto_tolerate_time_skewness"),
        awg_version: json_str(&cfg, "awg_version"),
        awg_mtu: json_u16(&cfg, "awg_mtu"),
        awg_local_address: json_str(&cfg, "awg_local_address"),
        awg_client_address: json_str(&cfg, "awg_client_address"),
        awg_dns: json_str(&cfg, "awg_dns"),
        awg_jc: json_u16(&cfg, "awg_jc"),
        awg_jmin: json_u16(&cfg, "awg_jmin"),
        awg_jmax: json_u16(&cfg, "awg_jmax"),
        awg_s1: json_u16(&cfg, "awg_s1"),
        awg_s2: json_u16(&cfg, "awg_s2"),
        awg_h1: json_u32(&cfg, "awg_h1"),
        awg_h2: json_u32(&cfg, "awg_h2"),
        awg_h3: json_u32(&cfg, "awg_h3"),
        awg_h4: json_u32(&cfg, "awg_h4"),
        awg_keepalive: json_u16(&cfg, "awg_keepalive"),
        awg_private_key: json_str(&cfg, "awg_private_key"),
        awg_server_public_key: json_str(&cfg, "awg_server_public_key"),
        awg_client_private_key: json_str(&cfg, "awg_client_private_key"),
        awg_peer_public_key: json_str(&cfg, "awg_peer_public_key"),
        awg_preshared_key: json_str(&cfg, "awg_preshared_key"),
        ..Default::default()
    };

    candidate.servers.push(srv);
    match commit_and_reload(state, core, candidate).await {
        Ok(()) => {
            let note = format!(
                "[OK] {} <code>{}:{}</code>",
                tr(ru, "Создан сервер", "Created server"),
                escape_html(&proto),
                listen_port
            );
            render_server_view(state, &srv_id, Some(note)).await
        }
        Err(e) => {
            render_servers_list(
                state,
                0,
                Some(format!("[ERR] {}", escape_html(&e.to_string()))),
            )
            .await
        }
    }
}

async fn render_server_clients(
    state: &Arc<AppState>,
    srv_id: &str,
    page: usize,
    notice: Option<String>,
) -> BotReply {
    let snapshot = {
        let data = state.data.read().await;
        data.servers
            .iter()
            .find(|server| server.id == srv_id)
            .map(|server| ServerClientsViewSnapshot::from_server(server, page, is_ru(&data)))
    };
    let Some(snapshot) = snapshot else {
        return render_servers_list(state, 0, None).await;
    };

    let mut lines = Vec::new();
    if let Some(n) = notice {
        lines.push(n);
        lines.push(String::new());
    }
    lines.push(format!(
        "<b>{}</b> — {} ({})",
        tr(snapshot.ru, "Клиенты сервера", "Server Clients"),
        escape_html(&snapshot.server_label),
        snapshot.client_count
    ));

    let mut rows = Vec::new();
    if snapshot.client_count == 0 {
        lines.push(
            tr(
                snapshot.ru,
                "Отдельных клиентских записей нет (используются общие ключи сервера).",
                "No individual client entries (shared server credentials in use).",
            )
            .to_string(),
        );
    } else {
        for client in &snapshot.clients {
            lines.push(format!(
                "#{} {} <b>{}</b> | TX {} / RX {}",
                client.index + 1,
                status_badge(client.enabled),
                escape_html(&client.display_name),
                fmt_bytes(client.up),
                fmt_bytes(client.down)
            ));
            rows.push(vec![cb_btn(
                &format!(
                    "{} {}",
                    status_badge(client.enabled),
                    truncate_label(&client.display_name, 24)
                ),
                &format!("srv_client_tog {} {}", snapshot.server_id, client.index),
            )]);
        }
    }

    add_pagination_row(
        &mut rows,
        &format!("srv_clients {}", snapshot.server_id),
        snapshot.safe_page,
        snapshot.total_pages,
    );
    rows.push(vec![cb_btn(
        tr(snapshot.ru, "<- Сервер", "<- Server"),
        &format!("srv_view {}", snapshot.server_id),
    )]);

    BotReply::with_kb(lines.join("\n"), inline_kb(rows))
}

async fn handle_srv_client_toggle(
    srv_id: &str,
    idx: usize,
    state: &Arc<AppState>,
    core: &Arc<CoreManager>,
) -> BotReply {
    let mut candidate = Box::new(state.data.read().await.clone());
    let ru = is_ru(&candidate);
    let Some(srv) = candidate.servers.iter_mut().find(|s| s.id == srv_id) else {
        return render_servers_list(state, 0, None).await;
    };
    let Some(cli) = srv.clients.get_mut(idx) else {
        return render_server_clients(
            state,
            srv_id,
            0,
            Some(tr(ru, "[ERR] Клиент не найден", "[ERR] Client not found").to_string()),
        )
        .await;
    };
    cli.enabled = !cli.enabled;
    let enabled_now = cli.enabled;
    let kick_user = if !cli.name.trim().is_empty() {
        cli.name.clone()
    } else {
        cli.id.clone()
    };

    let note = match commit_and_reload(state, core, candidate).await {
        Ok(()) => {
            if !enabled_now && !kick_user.is_empty() {
                let _ =
                    Box::pin(core.kick_core_session(&kick_user, &format!("srv-{srv_id}"))).await;
            }
            format!(
                "[OK] {} -> {}",
                escape_html(&kick_user),
                status_badge(enabled_now)
            )
        }
        Err(e) => format!("[ERR] {}", escape_html(&e.to_string())),
    };
    render_server_clients(state, srv_id, idx / PER_PAGE, Some(note)).await
}

// =========================================================================
// 6. LAN Devices, WoL, Parental, Guest Wi-Fi & Schedules
// =========================================================================

struct DeviceRegistryEntrySnapshot {
    mac: String,
    custom_name: String,
}

struct DeviceSectionButtonEntry {
    id: String,
    display_name: String,
}

/// Shared collection data used by list, detail, mutation and WoL paths.
struct DeviceCollectionSnapshot {
    ru: bool,
    registry: HashMap<String, DeviceRegistryEntrySnapshot>,
    routed_section_by_ip: HashMap<String, String>,
}

/// Detail-only indexes are built only when a device detail screen is opened.
struct DeviceDetailSnapshot {
    excluded_ips: HashSet<String>,
    section_labels: HashMap<String, String>,
    visible_sections: Vec<DeviceSectionButtonEntry>,
}

/// Minimal Telegram view model. Avoid cloning telemetry-only fields from LanDevice.
struct DeviceViewEntry {
    ip: String,
    mac: String,
    hostname: String,
    custom_name: String,
    vendor: String,
    interface: String,
    reachable: bool,
    routed_section: String,
    upload_bytes: u64,
    download_bytes: u64,
    active_sessions: usize,
}

struct DeviceSectionCollectionInput {
    id: String,
    fully_routed_ips: Vec<String>,
    detail: Option<DeviceSectionDetailInput>,
}

struct DeviceSectionDetailInput {
    label: String,
    excluded_ips: Vec<String>,
}

/// Clone-only read inputs captured while data -> live guards are held.
/// Hash indexes and display projections are built only after both guards are dropped.
struct DeviceCollectionInput {
    ru: bool,
    registry: Vec<(String, DeviceRegistryEntrySnapshot)>,
    sections: Vec<DeviceSectionCollectionInput>,
    include_details: bool,
}

impl DeviceCollectionInput {
    fn from_store(data: &RouterStoreData, include_details: bool) -> Self {
        let registry = data
            .device_registry
            .iter()
            .map(|(ip, meta)| {
                (
                    ip.clone(),
                    DeviceRegistryEntrySnapshot {
                        mac: meta.mac.clone(),
                        custom_name: meta.custom_name.clone(),
                    },
                )
            })
            .collect();

        let sections = data
            .sections
            .iter()
            .map(|section| DeviceSectionCollectionInput {
                id: section.id.clone(),
                fully_routed_ips: section.fully_routed_ips.clone(),
                detail: include_details.then(|| DeviceSectionDetailInput {
                    label: section.label.clone(),
                    excluded_ips: section.excluded_ips.clone(),
                }),
            })
            .collect();

        Self {
            ru: is_ru(data),
            registry,
            sections,
            include_details,
        }
    }

    fn into_snapshots(self) -> (DeviceCollectionSnapshot, Option<DeviceDetailSnapshot>) {
        let mut registry = HashMap::with_capacity(self.registry.len());
        for (ip, meta) in self.registry {
            registry.insert(ip, meta);
        }

        let mut routed_section_by_ip = HashMap::new();
        let mut detail = self.include_details.then(|| DeviceDetailSnapshot {
            excluded_ips: HashSet::new(),
            section_labels: HashMap::new(),
            visible_sections: Vec::with_capacity(6),
        });

        for section in self.sections {
            for ip in section.fully_routed_ips {
                routed_section_by_ip
                    .entry(ip)
                    .or_insert_with(|| section.id.clone());
            }

            if let Some(section_detail) = section.detail
                && let Some(detail) = detail.as_mut()
            {
                let display_name = if section_detail.label.trim().is_empty() {
                    section.id.clone()
                } else {
                    section_detail.label.trim().to_owned()
                };
                detail
                    .section_labels
                    .entry(section.id.clone())
                    .or_insert_with(|| display_name.clone());
                detail.excluded_ips.extend(section_detail.excluded_ips);
                if detail.visible_sections.len() < 6 {
                    detail.visible_sections.push(DeviceSectionButtonEntry {
                        id: section.id,
                        display_name,
                    });
                }
            }
        }

        (
            DeviceCollectionSnapshot {
                ru: self.ru,
                registry,
                routed_section_by_ip,
            },
            detail,
        )
    }
}

impl DeviceCollectionSnapshot {
    #[cfg(test)]
    fn from_store(data: &RouterStoreData) -> Self {
        DeviceCollectionInput::from_store(data, false)
            .into_snapshots()
            .0
    }

    fn project_live_devices(&self, live_devices: &[LanDevice]) -> Vec<DeviceViewEntry> {
        live_devices
            .iter()
            .map(|device| {
                let meta = self.registry.get(&device.ip);
                let custom_name = meta
                    .filter(|meta| !meta.custom_name.is_empty())
                    .map(|meta| meta.custom_name.as_str())
                    .unwrap_or(&device.custom_name);
                let mac = if device.mac.is_empty() {
                    meta.map(|meta| meta.mac.as_str()).unwrap_or("")
                } else {
                    device.mac.as_str()
                };

                DeviceViewEntry {
                    ip: device.ip.clone(),
                    mac: mac.to_owned(),
                    hostname: device.hostname.clone(),
                    custom_name: custom_name.to_owned(),
                    vendor: device.vendor.clone(),
                    interface: device.interface.clone(),
                    reachable: device.reachable,
                    routed_section: self
                        .routed_section_by_ip
                        .get(&device.ip)
                        .cloned()
                        .unwrap_or_default(),
                    upload_bytes: device.upload_bytes,
                    download_bytes: device.download_bytes,
                    active_sessions: device.active_sessions,
                }
            })
            .collect()
    }

    fn finish_devices(&self, mut devices: Vec<DeviceViewEntry>) -> Vec<DeviceViewEntry> {
        // Borrow existing IP strings: the membership index must not clone every live IP.
        let mut known_ips: HashSet<&str> =
            devices.iter().map(|device| device.ip.as_str()).collect();
        let mut registry_only =
            Vec::with_capacity(self.registry.len().saturating_sub(devices.len()));

        for (ip, meta) in &self.registry {
            if known_ips.insert(ip.as_str()) {
                registry_only.push(DeviceViewEntry {
                    ip: ip.clone(),
                    mac: meta.mac.clone(),
                    hostname: String::new(),
                    custom_name: meta.custom_name.clone(),
                    vendor: String::new(),
                    interface: "br-lan".to_owned(),
                    reachable: false,
                    routed_section: self
                        .routed_section_by_ip
                        .get(ip)
                        .cloned()
                        .unwrap_or_default(),
                    upload_bytes: 0,
                    download_bytes: 0,
                    active_sessions: 0,
                });
            }
        }

        drop(known_ips);
        devices.extend(registry_only);
        devices.sort_by(|left, right| left.ip.cmp(&right.ip));
        devices
    }

    #[cfg(test)]
    fn collect_devices(&self, live_devices: &[LanDevice]) -> Vec<DeviceViewEntry> {
        self.finish_devices(self.project_live_devices(live_devices))
    }
}

impl DeviceDetailSnapshot {
    #[cfg(test)]
    fn from_store(data: &RouterStoreData) -> Self {
        DeviceCollectionInput::from_store(data, true)
            .into_snapshots()
            .1
            .expect("detail input requested")
    }
}

/// Capture only raw registry/section inputs and LAN telemetry under the established
/// data -> live lock order. Build indexes, project entries and perform discovery afterward.
async fn collect_device_snapshot(
    state: &AppState,
    include_details: bool,
) -> (
    DeviceCollectionSnapshot,
    Option<DeviceDetailSnapshot>,
    Vec<DeviceViewEntry>,
) {
    let (input, live_devices) = {
        let data = state.data.read().await;
        let live = state.live.read().await;
        (
            DeviceCollectionInput::from_store(&data, include_details),
            live.lan_devices.clone(),
        )
    };

    let (snapshot, detail_snapshot) = input.into_snapshots();
    let devices = collect_device_entries(&snapshot, live_devices);
    (snapshot, detail_snapshot, devices)
}

/// Mutation handlers still need a full checked candidate. Capture that candidate and the
/// LAN vector at one data -> live read point; all projection work follows after both guards.
async fn collect_device_mutation_snapshot(
    state: &AppState,
) -> (
    Box<RouterStoreData>,
    DeviceCollectionSnapshot,
    Vec<DeviceViewEntry>,
) {
    let (candidate, live_devices) = {
        let data = state.data.read().await;
        let live = state.live.read().await;
        (Box::new(data.clone()), live.lan_devices.clone())
    };

    let input = DeviceCollectionInput::from_store(&candidate, false);
    let (snapshot, _) = input.into_snapshots();
    let devices = collect_device_entries(&snapshot, live_devices);
    (candidate, snapshot, devices)
}

fn collect_device_entries(
    snapshot: &DeviceCollectionSnapshot,
    live_devices: Vec<LanDevice>,
) -> Vec<DeviceViewEntry> {
    let projected = if live_devices.is_empty() {
        let discovered = discover_lan_devices();
        snapshot.project_live_devices(&discovered)
    } else {
        snapshot.project_live_devices(&live_devices)
    };

    snapshot.finish_devices(projected)
}

fn device_display_name(dev: &DeviceViewEntry) -> &str {
    if !dev.custom_name.trim().is_empty() {
        dev.custom_name.trim()
    } else if !dev.hostname.trim().is_empty() {
        dev.hostname.trim()
    } else if !dev.vendor.trim().is_empty() {
        dev.vendor.trim()
    } else {
        "LAN Client"
    }
}

fn find_device_index_by_ip(devices: &[DeviceViewEntry], ip: &str) -> Option<usize> {
    devices.iter().position(|device| device.ip == ip)
}

#[cfg(test)]
mod device_callback_identity_tests {
    use super::*;

    fn entry(ip: &str) -> DeviceViewEntry {
        DeviceViewEntry {
            ip: ip.to_string(),
            mac: String::new(),
            hostname: String::new(),
            custom_name: String::new(),
            vendor: String::new(),
            interface: String::new(),
            reachable: true,
            routed_section: String::new(),
            upload_bytes: 0,
            download_bytes: 0,
            active_sessions: 0,
        }
    }

    #[test]
    fn device_callback_identity_survives_list_reordering_and_fails_closed() {
        let rendered = [entry("192.168.1.20"), entry("192.168.1.40")];
        let selected_ip = rendered[1].ip.clone();
        let callback = format!("dev_view {selected_ip}");
        let callback_ip = callback.strip_prefix("dev_view ").expect("device callback");

        let reordered = vec![
            entry("192.168.1.10"),
            entry("192.168.1.20"),
            entry("192.168.1.40"),
        ];
        assert_ne!(
            reordered[1].ip, selected_ip,
            "the old array index now points elsewhere"
        );
        let resolved = find_device_index_by_ip(&reordered, callback_ip)
            .map(|index| reordered[index].ip.as_str());
        assert_eq!(resolved, Some("192.168.1.40"));

        let removed = vec![entry("192.168.1.10"), entry("192.168.1.20")];
        assert!(
            find_device_index_by_ip(&removed, callback_ip).is_none(),
            "a stale callback must not fall through to another device"
        );
    }
}

async fn render_devices_list(
    state: &Arc<AppState>,
    page: usize,
    notice: Option<String>,
) -> BotReply {
    state.touch_telemetry_access();
    let (snapshot, _, devices) = collect_device_snapshot(state, false).await;
    let ru = snapshot.ru;

    let (safe_page, total_pages, start, end) = paginate(devices.len(), page, PER_PAGE);
    let mut lines = Vec::new();
    if let Some(n) = notice {
        lines.push(n);
        lines.push(String::new());
    }
    lines.push(format!(
        "<b>{}</b> ({})",
        tr(ru, "Устройства LAN", "LAN Devices"),
        devices.len()
    ));

    let mut rows = Vec::new();
    if devices.is_empty() {
        lines.push(
            tr(
                ru,
                "Активные клиенты LAN не обнаружены.",
                "No active LAN devices found.",
            )
            .to_string(),
        );
    } else {
        for dev in &devices[start..end] {
            let name = device_display_name(dev);
            let route = if dev.routed_section.is_empty() {
                tr(ru, "правила", "rules")
            } else {
                dev.routed_section.as_str()
            };
            lines.push(format!(
                "{} <b>{}</b> — <code>{}</code> | <code>{}</code>",
                status_badge(dev.reachable),
                escape_html(name),
                escape_html(&dev.ip),
                escape_html(route)
            ));
            rows.push(vec![cb_btn(
                &format!("{} ({})", truncate_label(name, 16), dev.ip),
                &format!("dev_view {}", dev.ip),
            )]);
        }
    }

    add_pagination_row(&mut rows, "dev_list", safe_page, total_pages);
    rows.push(vec![
        cb_btn(
            tr(ru, "Обновить", "Refresh"),
            &format!("dev_list {safe_page}"),
        ),
        cb_btn(tr(ru, "<- Меню", "<- Menu"), "menu"),
    ]);

    BotReply::with_kb(lines.join("\n"), inline_kb(rows))
}

async fn render_device_view(state: &Arc<AppState>, ip: &str, notice: Option<String>) -> BotReply {
    state.touch_telemetry_access();
    let (snapshot, detail_snapshot, devices) = collect_device_snapshot(state, true).await;
    let detail_snapshot = detail_snapshot.expect("device detail snapshot requested");
    let ru = snapshot.ru;

    let Some(idx) = find_device_index_by_ip(&devices, ip) else {
        return render_devices_list(
            state,
            0,
            Some(tr(ru, "[ERR] Устройство не найдено", "[ERR] Device not found").to_string()),
        )
        .await;
    };
    let dev = &devices[idx];

    let name = device_display_name(dev);
    let is_excluded = detail_snapshot.excluded_ips.contains(&dev.ip);
    let route_desc = if !dev.routed_section.is_empty() {
        detail_snapshot
            .section_labels
            .get(&dev.routed_section)
            .map(String::as_str)
            .unwrap_or(dev.routed_section.as_str())
            .to_owned()
    } else if is_excluded {
        tr(ru, "Исключено (Direct)", "Excluded (Direct)").to_string()
    } else {
        tr(ru, "По правилам секций", "Default section rules").to_string()
    };

    let mut lines = Vec::new();
    if let Some(n) = notice {
        lines.push(n);
        lines.push(String::new());
    }
    lines.push(format!("<b>{}</b>", escape_html(name)));
    lines.push(format!(
        "IP: <code>{}</code> | MAC: <code>{}</code>",
        escape_html(&dev.ip),
        escape_html(if dev.mac.is_empty() { "-" } else { &dev.mac })
    ));
    lines.push(format!(
        "{}: {} | {}: <code>{}</code> | {}: {}",
        tr(ru, "Статус", "Reachable"),
        status_badge(dev.reachable),
        tr(ru, "Интерфейс", "Interface"),
        escape_html(if dev.interface.is_empty() {
            "br-lan"
        } else {
            &dev.interface
        }),
        tr(ru, "Сессии", "Sessions"),
        dev.active_sessions
    ));
    lines.push(format!(
        "{}: TX {} / RX {}",
        tr(ru, "Трафик", "Traffic"),
        fmt_bytes(dev.upload_bytes),
        fmt_bytes(dev.download_bytes)
    ));
    lines.push(format!(
        "{}: <code>{}</code>",
        tr(ru, "Маршрут", "Route"),
        escape_html(&route_desc)
    ));

    let mut rows = Vec::new();
    let sec_buttons: Vec<Value> = detail_snapshot
        .visible_sections
        .iter()
        .map(|section| {
            let mark = if dev.routed_section == section.id {
                "* "
            } else {
                ""
            };
            cb_btn(
                &format!("{mark}{}", truncate_label(&section.display_name, 16)),
                &format!("dev_sec {} {}", dev.ip, section.id),
            )
        })
        .collect();
    for chunk in sec_buttons.chunks(2) {
        rows.push(chunk.to_vec());
    }

    rows.push(vec![
        cb_btn(
            tr(ru, "Сброс (правила)", "Default (Clear)"),
            &format!("dev_sec {} clear", dev.ip),
        ),
        cb_btn(
            tr(ru, "Исключить (Direct)", "Exclude IP"),
            &format!("dev_sec {} exclude", dev.ip),
        ),
    ]);

    let mut action_row = vec![cb_btn(
        tr(ru, "Заблокировать", "Block Device"),
        &format!("dev_block {}", dev.ip),
    )];
    if !dev.mac.is_empty() {
        action_row.push(cb_btn("Wake-on-LAN", &format!("dev_wol {}", dev.ip)));
    }
    rows.push(action_row);
    rows.push(vec![
        cb_btn(
            tr(ru, "<- Устройства", "<- Devices"),
            &format!("dev_list {}", idx / PER_PAGE),
        ),
        cb_btn(tr(ru, "Меню", "Menu"), "menu"),
    ]);

    BotReply::with_kb(lines.join("\n"), inline_kb(rows))
}

async fn handle_dev_section(
    ip: &str,
    sec_arg: &str,
    state: &Arc<AppState>,
    core: &Arc<CoreManager>,
) -> BotReply {
    let (mut candidate, snapshot, devices) = collect_device_mutation_snapshot(state).await;
    let ru = snapshot.ru;

    let Some(idx) = find_device_index_by_ip(&devices, ip) else {
        return render_devices_list(
            state,
            0,
            Some(tr(ru, "[ERR] Устройство не найдено", "[ERR] Device not found").to_string()),
        )
        .await;
    };
    let device_ip = devices[idx].ip.clone();
    for s in &mut candidate.sections {
        s.fully_routed_ips.retain(|x| x != &device_ip);
        s.excluded_ips.retain(|x| x != &device_ip);
    }

    let action_desc = if sec_arg.is_empty() || sec_arg == "clear" || sec_arg == "default" {
        tr(ru, "Маршрут сброшен к правилам", "Reset to section rules").to_string()
    } else if sec_arg == "exclude" {
        for s in &mut candidate.sections {
            if s.connection_type != "direct" && s.connection_type != "block" {
                s.excluded_ips.push(device_ip.clone());
            }
        }
        tr(
            ru,
            "Устройство исключено (Direct)",
            "Device excluded (Direct)",
        )
        .to_string()
    } else if let Some(target_sec) = candidate.sections.iter_mut().find(|s| s.id == sec_arg) {
        target_sec.fully_routed_ips.push(device_ip.clone());
        format!(
            "{} -> {}",
            tr(ru, "Направлено в", "Routed to"),
            escape_html(section_display_name(target_sec))
        )
    } else {
        return render_device_view(
            state,
            &device_ip,
            Some(tr(ru, "[ERR] Секция не найдена", "[ERR] Section not found").to_string()),
        )
        .await;
    };

    let note = match commit_and_reload(state, core, candidate).await {
        Ok(()) => format!("[OK] {action_desc}"),
        Err(e) => format!("[ERR] {}", escape_html(&e.to_string())),
    };
    render_device_view(state, &device_ip, Some(note)).await
}

async fn handle_dev_block(ip: &str, state: &Arc<AppState>, core: &Arc<CoreManager>) -> BotReply {
    let (mut candidate, snapshot, devices) = collect_device_mutation_snapshot(state).await;
    let ru = snapshot.ru;

    let Some(idx) = find_device_index_by_ip(&devices, ip) else {
        return render_devices_list(
            state,
            0,
            Some(tr(ru, "[ERR] Устройство не найдено", "[ERR] Device not found").to_string()),
        )
        .await;
    };
    let device_ip = devices[idx].ip.clone();
    for s in &mut candidate.sections {
        s.fully_routed_ips.retain(|x| x != &device_ip);
        s.excluded_ips.retain(|x| x != &device_ip);
    }

    if let Some(block_sec) = candidate
        .sections
        .iter_mut()
        .find(|s| s.connection_type == "block" || s.id == "block" || s.id == "sec_block")
    {
        block_sec.enabled = true;
        if !block_sec.fully_routed_ips.contains(&device_ip) {
            block_sec.fully_routed_ips.push(device_ip.clone());
        }
    } else {
        candidate.sections.insert(
            0,
            RoutingSection {
                id: "sec_block".to_string(),
                enabled: true,
                label: "Blocked Devices".to_string(),
                connection_type: "block".to_string(),
                action: "block".to_string(),
                fully_routed_ips: vec![device_ip.clone()],
                ..Default::default()
            },
        );
    }

    let note = match commit_and_reload(state, core, candidate).await {
        Ok(()) => format!(
            "[OK] {} <code>{}</code>",
            tr(ru, "Устройство заблокировано", "Blocked device"),
            escape_html(&device_ip)
        ),
        Err(e) => format!("[ERR] {}", escape_html(&e.to_string())),
    };
    render_device_view(state, &device_ip, Some(note)).await
}

async fn handle_dev_wol(ip: &str, state: &Arc<AppState>, core: &Arc<CoreManager>) -> BotReply {
    let (snapshot, _, devices) = collect_device_snapshot(state, false).await;
    let ru = snapshot.ru;

    let Some(idx) = find_device_index_by_ip(&devices, ip) else {
        return render_devices_list(
            state,
            0,
            Some(tr(ru, "[ERR] Устройство не найдено", "[ERR] Device not found").to_string()),
        )
        .await;
    };
    let dev = &devices[idx];
    let device_ip = dev.ip.clone();
    if dev.mac.trim().is_empty() {
        return render_device_view(
            state,
            &device_ip,
            Some(
                tr(
                    ru,
                    "[!] MAC-адрес устройства неизвестен",
                    "[!] Device MAC is empty",
                )
                .to_string(),
            ),
        )
        .await;
    }
    let mac = dev.mac.clone();
    let iface = if dev.interface.trim().is_empty() {
        "br-lan".to_owned()
    } else {
        dev.interface.trim().to_owned()
    };
    let note = match Box::pin(core.send_wake_on_lan(&mac, &iface)).await {
        Ok(()) => format!(
            "[OK] WoL -> <code>{}</code> ({})",
            escape_html(&mac),
            escape_html(&iface)
        ),
        Err(e) => format!("[ERR] WoL: {}", escape_html(&e.to_string())),
    };
    render_device_view(state, &device_ip, Some(note)).await
}

async fn handle_wol_command(arg: &str, state: &Arc<AppState>, core: &Arc<CoreManager>) -> BotReply {
    let (snapshot, _, devices) = collect_device_snapshot(state, false).await;
    let ru = snapshot.ru;

    if !arg.is_empty() {
        if let Some(device_ip) = devices
            .iter()
            .find(|dev| {
                dev.mac.eq_ignore_ascii_case(arg)
                    || dev.ip == arg
                    || dev.hostname.eq_ignore_ascii_case(arg)
                    || dev.custom_name.eq_ignore_ascii_case(arg)
            })
            .map(|dev| dev.ip.clone())
        {
            return handle_dev_wol(&device_ip, state, core).await;
        }
        let msg = match Box::pin(core.send_wake_on_lan(arg, "br-lan")).await {
            Ok(()) => format!("[OK] WoL -> <code>{}</code>", escape_html(arg)),
            Err(e) => format!("[ERR] WoL: {}", escape_html(&e.to_string())),
        };
        return BotReply::with_kb(
            msg,
            inline_kb(vec![vec![
                cb_btn(tr(ru, "Устройства", "Devices"), "dev_list 0"),
                cb_btn(tr(ru, "Меню", "Menu"), "menu"),
            ]]),
        );
    }

    let mut lines = vec![format!(
        "<b>Wake-on-LAN</b>\n{}",
        tr(
            ru,
            "Выберите устройство или введите <code>/wol AA:BB:CC:DD:EE:FF</code>:",
            "Select a device or send <code>/wol AA:BB:CC:DD:EE:FF</code>:"
        )
    )];
    let mut rows = Vec::new();
    for dev in &devices {
        if dev.mac.is_empty() || rows.len() >= PER_PAGE {
            continue;
        }
        let name = device_display_name(dev);
        lines.push(format!(
            "- <b>{}</b>: <code>{}</code> (<code>{}</code>)",
            escape_html(name),
            escape_html(&dev.mac),
            escape_html(&dev.ip)
        ));
        rows.push(vec![cb_btn(
            &format!("WoL: {} ({})", truncate_label(name, 16), dev.mac),
            &format!("dev_wol {}", dev.ip),
        )]);
    }
    if rows.is_empty() {
        lines.push(
            tr(
                ru,
                "Устройств с известным MAC пока нет.",
                "No devices with known MAC addresses yet.",
            )
            .to_string(),
        );
    }
    rows.push(vec![
        cb_btn(tr(ru, "Все устройства", "All Devices"), "dev_list 0"),
        cb_btn(tr(ru, "<- Меню", "<- Menu"), "menu"),
    ]);
    BotReply::with_kb(lines.join("\n"), inline_kb(rows))
}

async fn render_parental_list(
    state: &Arc<AppState>,
    page: usize,
    notice: Option<String>,
) -> BotReply {
    let (ru, safe_page, total_pages, enabled_count, total_count, profile_entries) = {
        let d = state.data.read().await;
        let (safe_page, total_pages, start, end) = paginate(d.profiles.len(), page, PER_PAGE);
        let profile_entries = d.profiles[start..end]
            .iter()
            .map(ParentalProfileListEntry::from)
            .collect::<Vec<_>>();

        (
            is_ru(&d),
            safe_page,
            total_pages,
            d.profiles.iter().filter(|profile| profile.enabled).count(),
            d.profiles.len(),
            profile_entries,
        )
    };

    let mut lines = Vec::new();
    if let Some(n) = notice {
        lines.push(n);
        lines.push(String::new());
    }
    lines.push(format!(
        "<b>{}</b> ({}/{})",
        tr(ru, "Родительский контроль", "Parental Control"),
        enabled_count,
        total_count
    ));

    let mut rows = Vec::new();
    if total_count == 0 {
        lines.push(
            tr(
                ru,
                "Профили не настроены.",
                "No parental profiles configured.",
            )
            .to_string(),
        );
    } else {
        for prof in profile_entries {
            let pname = prof.display_name();
            lines.push(format!(
                "{} <b>{}</b> | IP:{} | {}: {} | SafeSearch:{} DoH:{}",
                status_badge(prof.enabled),
                escape_html(pname),
                prof.device_ip_count,
                tr(ru, "Квота", "Quota"),
                prof.quota_label(),
                status_badge(prof.safe_search),
                status_badge(prof.block_doh)
            ));
            rows.push(vec![cb_btn(
                &format!(
                    "{} {}",
                    status_badge(prof.enabled),
                    truncate_label(pname, 24)
                ),
                &format!("par_tog {}", prof.id),
            )]);
        }
    }

    add_pagination_row(&mut rows, "par_list", safe_page, total_pages);
    rows.push(vec![
        cb_btn(tr(ru, "Гостевой Wi-Fi", "Guest Wi-Fi"), "guest_view"),
        cb_btn(tr(ru, "Расписание", "Schedules"), "sched_list"),
    ]);
    rows.push(vec![cb_btn(tr(ru, "<- Меню", "<- Menu"), "menu")]);

    BotReply::with_kb(lines.join("\n"), inline_kb(rows))
}

async fn handle_parental_toggle(
    prof_id: &str,
    state: &Arc<AppState>,
    core: &Arc<CoreManager>,
) -> BotReply {
    let mut candidate = Box::new(state.data.read().await.clone());
    let ru = is_ru(&candidate);
    let Some(prof) = candidate.profiles.iter_mut().find(|p| p.id == prof_id) else {
        return render_parental_list(
            state,
            0,
            Some(tr(ru, "[ERR] Профиль не найден", "[ERR] Profile not found").to_string()),
        )
        .await;
    };
    prof.enabled = !prof.enabled;
    let enabled_now = prof.enabled;
    let note = match commit_and_reload(state, core, candidate).await {
        Ok(()) => format!(
            "[OK] {} -> {}",
            escape_html(prof_id),
            status_badge(enabled_now)
        ),
        Err(e) => format!("[ERR] {}", escape_html(&e.to_string())),
    };
    render_parental_list(state, 0, Some(note)).await
}

async fn render_guest_view(state: &Arc<AppState>, notice: Option<String>) -> BotReply {
    let snapshot = {
        let data = state.data.read().await;
        let guest = &data.guest_mode;
        GuestModeViewSnapshot {
            ru: is_ru(&data),
            enabled: guest.enabled,
            mode: guest.mode.clone(),
            isolate_lan: guest.isolate_lan,
            block_router_admin: guest.block_router_admin,
            guest_device_count: guest.guest_devices.len(),
            trusted_device_count: guest.trusted_devices.len(),
            bandwidth_limit_mbps: guest.bandwidth_limit_mbps,
            daily_time_limit: guest.daily_time_limit,
        }
    };

    let mut lines = Vec::new();
    if let Some(n) = notice {
        lines.push(n);
        lines.push(String::new());
    }
    lines.push(format!(
        "<b>{}</b>",
        tr(snapshot.ru, "Гостевой режим Wi-Fi", "Guest Wi-Fi Mode")
    ));
    lines.push(format!(
        "{}: {} | {}: <code>{}</code>\n\
         {}: {} | Block Admin: {}\n\
         {}: {} | {}: {}\n\
         {}: {} Mbps | {}: {} min",
        tr(snapshot.ru, "Статус", "Enabled"),
        status_badge(snapshot.enabled),
        tr(snapshot.ru, "Режим", "Mode"),
        escape_html(if snapshot.mode.is_empty() {
            "selected"
        } else {
            &snapshot.mode
        }),
        tr(snapshot.ru, "Изоляция LAN", "Isolate LAN"),
        status_badge(snapshot.isolate_lan),
        status_badge(snapshot.block_router_admin),
        tr(snapshot.ru, "Гостевых устр.", "Guest devices"),
        snapshot.guest_device_count,
        tr(snapshot.ru, "Доверенных", "Trusted"),
        snapshot.trusted_device_count,
        tr(snapshot.ru, "Лимит скорости", "Speed limit"),
        snapshot.bandwidth_limit_mbps,
        tr(snapshot.ru, "Лимит времени", "Time limit"),
        snapshot.daily_time_limit
    ));

    let kb = inline_kb(vec![
        vec![
            cb_btn(
                &format!(
                    "{} {}",
                    tr(snapshot.ru, "Гостевой режим", "Guest Mode"),
                    status_badge(snapshot.enabled)
                ),
                "guest_tog",
            ),
            cb_btn(
                &format!(
                    "{} {}",
                    tr(snapshot.ru, "Изоляция LAN", "Isolate LAN"),
                    status_badge(snapshot.isolate_lan)
                ),
                "guest_iso",
            ),
        ],
        vec![
            cb_btn(tr(snapshot.ru, "Родители", "Parental"), "par_list"),
            cb_btn(tr(snapshot.ru, "<- Меню", "<- Menu"), "menu"),
        ],
    ]);
    BotReply::with_kb(lines.join("\n"), kb)
}

async fn handle_guest_toggle(
    toggle_iso: bool,
    state: &Arc<AppState>,
    core: &Arc<CoreManager>,
) -> BotReply {
    let mut candidate = Box::new(state.data.read().await.clone());
    let label = if toggle_iso {
        candidate.guest_mode.isolate_lan = !candidate.guest_mode.isolate_lan;
        format!(
            "isolate_lan -> {}",
            status_badge(candidate.guest_mode.isolate_lan)
        )
    } else {
        candidate.guest_mode.enabled = !candidate.guest_mode.enabled;
        format!(
            "guest_mode -> {}",
            status_badge(candidate.guest_mode.enabled)
        )
    };
    let note = match commit_and_reload(state, core, candidate).await {
        Ok(()) => format!("[OK] {label}"),
        Err(e) => format!("[ERR] {}", escape_html(&e.to_string())),
    };
    render_guest_view(state, Some(note)).await
}

async fn render_schedules_list(
    state: &Arc<AppState>,
    page: usize,
    notice: Option<String>,
) -> BotReply {
    let (ru, safe_page, total_pages, enabled_count, total_count, schedule_entries) = {
        let d = state.data.read().await;
        let (safe_page, total_pages, start, end) = paginate(d.schedules.len(), page, PER_PAGE);
        let schedule_entries = d.schedules[start..end]
            .iter()
            .map(ScheduleListEntry::from)
            .collect::<Vec<_>>();

        (
            is_ru(&d),
            safe_page,
            total_pages,
            d.schedules
                .iter()
                .filter(|schedule| schedule.enabled)
                .count(),
            d.schedules.len(),
            schedule_entries,
        )
    };

    let mut lines = Vec::new();
    if let Some(n) = notice {
        lines.push(n);
        lines.push(String::new());
    }
    lines.push(format!(
        "<b>{}</b> ({}/{})",
        tr(ru, "Правила расписания", "Schedule Rules"),
        enabled_count,
        total_count
    ));

    let mut rows = Vec::new();
    if total_count == 0 {
        lines.push(
            tr(
                ru,
                "Правил расписания нет.",
                "No schedule rules configured.",
            )
            .to_string(),
        );
    } else {
        for sched in schedule_entries {
            let sname = sched.display_name();
            let window = sched.window_label();
            lines.push(format!(
                "{} <b>{}</b> | <code>{}</code> | {} | {}",
                status_badge(sched.enabled),
                escape_html(sname),
                escape_html(sched.action_label()),
                escape_html(&window),
                escape_html(&sched.days)
            ));
            rows.push(vec![cb_btn(
                &format!(
                    "{} {}",
                    status_badge(sched.enabled),
                    truncate_label(sname, 24)
                ),
                &format!("sched_tog {}", sched.id),
            )]);
        }
    }

    add_pagination_row(&mut rows, "sched_list", safe_page, total_pages);
    rows.push(vec![
        cb_btn(tr(ru, "Родители", "Parental"), "par_list"),
        cb_btn(tr(ru, "<- Меню", "<- Menu"), "menu"),
    ]);

    BotReply::with_kb(lines.join("\n"), inline_kb(rows))
}

async fn handle_schedule_toggle(
    sched_id: &str,
    state: &Arc<AppState>,
    core: &Arc<CoreManager>,
) -> BotReply {
    let mut candidate = Box::new(state.data.read().await.clone());
    let ru = is_ru(&candidate);
    let Some(sched) = candidate.schedules.iter_mut().find(|s| s.id == sched_id) else {
        return render_schedules_list(
            state,
            0,
            Some(
                tr(
                    ru,
                    "[ERR] Правило не найдено",
                    "[ERR] Schedule rule not found",
                )
                .to_string(),
            ),
        )
        .await;
    };
    sched.enabled = !sched.enabled;
    let enabled_now = sched.enabled;
    let note = match commit_and_reload(state, core, candidate).await {
        Ok(()) => format!(
            "[OK] {} -> {}",
            escape_html(sched_id),
            status_badge(enabled_now)
        ),
        Err(e) => format!("[ERR] {}", escape_html(&e.to_string())),
    };
    render_schedules_list(state, 0, Some(note)).await
}

fn preview_list(items: &[String], max: usize) -> String {
    if items.len() <= max {
        items.join(", ")
    } else {
        format!("{} (+{})", items[..max].join(", "), items.len() - max)
    }
}

fn truncate_label(s: &str, max_chars: usize) -> String {
    let mut out = String::new();
    for (idx, ch) in s.chars().enumerate() {
        if idx >= max_chars {
            out.push_str("..");
            break;
        }
        out.push(ch);
    }
    out
}

trait StrFallback {
    fn if_empty_then(self, fallback: &str) -> String;
}

impl StrFallback for String {
    fn if_empty_then(self, fallback: &str) -> String {
        if self.trim().is_empty() {
            fallback.to_string()
        } else {
            self
        }
    }
}
#[cfg(test)]
mod list_projection_tests {
    use super::*;

    #[test]
    fn inbound_server_projection_preserves_list_fields_and_label_fallback() {
        let server = InboundServer {
            id: "server-1".to_owned(),
            enabled: false,
            label: "  Edge node  ".to_owned(),
            protocol: "vless".to_owned(),
            listen_port: 443,
            ..Default::default()
        };

        let entry = InboundServerListEntry::from(&server);
        assert_eq!(entry.id, "server-1");
        assert!(!entry.enabled);
        assert_eq!(entry.display_name(), "Edge node");
        assert_eq!(entry.protocol, "vless");
        assert_eq!(entry.listen_port, 443);
        assert_eq!(entry.client_count, 0);

        let unnamed = InboundServerListEntry::from(&InboundServer {
            id: "fallback-id".to_owned(),
            label: "  ".to_owned(),
            ..Default::default()
        });
        assert_eq!(unnamed.display_name(), "fallback-id");
    }

    #[test]
    fn outbound_source_projection_preserves_node_and_quota_semantics() {
        let source = OutboundSource {
            id: "source-1".to_owned(),
            enabled: true,
            name: "  Main subscription  ".to_owned(),
            source_type: "subscription".to_owned(),
            proxy_links: vec!["vless://one".to_owned(), "vless://two".to_owned()],
            sub_upload_bytes: u64::MAX,
            sub_download_bytes: 1,
            sub_total_bytes: 4096,
            ..Default::default()
        };

        let entry = OutboundSourceListEntry::from(&source);
        assert_eq!(entry.id, "source-1");
        assert!(entry.enabled);
        assert_eq!(entry.display_name(), "Main subscription");
        assert_eq!(entry.source_type, "subscription");
        assert_eq!(entry.node_count, 2);
        assert_eq!(entry.used_bytes, u64::MAX);
        assert_eq!(entry.total_bytes, 4096);
        assert!(!entry.quota_label().is_empty());

        let no_quota = OutboundSourceListEntry::from(&OutboundSource::default());
        assert!(no_quota.quota_label().is_empty());
    }

    #[test]
    fn schedule_projection_preserves_display_defaults() {
        let schedule = ScheduleRule {
            id: "schedule-1".to_owned(),
            enabled: true,
            label: "  School nights  ".to_owned(),
            action: String::new(),
            start_time: String::new(),
            end_time: "07:30".to_owned(),
            days: vec!["mon".to_owned(), "wed".to_owned()],
            ..Default::default()
        };

        let entry = ScheduleListEntry::from(&schedule);
        assert_eq!(entry.id, "schedule-1");
        assert!(entry.enabled);
        assert_eq!(entry.display_name(), "School nights");
        assert_eq!(entry.action_label(), "block");
        assert_eq!(entry.window_label(), "00:00-07:30");
        assert_eq!(entry.days, "mon,wed");

        let fallback = ScheduleListEntry::from(&ScheduleRule {
            id: "fallback-id".to_owned(),
            ..Default::default()
        });
        assert_eq!(fallback.display_name(), "fallback-id");
        assert_eq!(fallback.action_label(), "block");
        assert_eq!(fallback.window_label(), "00:00-23:59");
    }

    #[test]
    fn parental_profile_projection_preserves_display_fields_and_fallbacks() {
        let profile = ParentalProfile {
            id: "family-1".to_owned(),
            enabled: false,
            label: "  Family  ".to_owned(),
            device_ips: vec!["192.0.2.1".to_owned(), "192.0.2.2".to_owned()],
            safe_search: true,
            block_doh: true,
            daily_quota_minutes: 120,
            used_minutes_today: 45,
            ..Default::default()
        };

        let entry = ParentalProfileListEntry::from(&profile);
        assert_eq!(entry.id, "family-1");
        assert!(!entry.enabled);
        assert_eq!(entry.display_name(), "Family");
        assert_eq!(entry.device_ip_count, 2);
        assert!(entry.safe_search);
        assert!(entry.block_doh);
        assert_eq!(entry.quota_label(), "45/120m");

        let no_quota = ParentalProfileListEntry::from(&ParentalProfile {
            id: "fallback-id".to_owned(),
            label: "  ".to_owned(),
            ..Default::default()
        });
        assert_eq!(no_quota.display_name(), "fallback-id");
        assert_eq!(no_quota.quota_label(), "-");
    }

    #[test]
    fn device_collection_snapshot_preserves_registry_and_first_section_route() {
        let mut data = RouterStoreData::empty_base();
        data.device_registry.insert(
            "192.0.2.1".to_owned(),
            crate::store::DeviceMeta {
                ip: "192.0.2.1".to_owned(),
                mac: "02:00:00:00:00:01".to_owned(),
                custom_name: " Office ".to_owned(),
                note: "desk".to_owned(),
                static_lease: true,
                ..Default::default()
            },
        );
        data.device_registry.insert(
            "192.0.2.2".to_owned(),
            crate::store::DeviceMeta {
                ip: "192.0.2.2".to_owned(),
                mac: "02:00:00:00:00:02".to_owned(),
                custom_name: "Printer".to_owned(),
                ..Default::default()
            },
        );
        data.sections.push(RoutingSection {
            id: "first".to_owned(),
            fully_routed_ips: vec!["192.0.2.1".to_owned()],
            excluded_ips: vec!["192.0.2.2".to_owned()],
            ..Default::default()
        });
        data.sections.push(RoutingSection {
            id: "second".to_owned(),
            fully_routed_ips: vec!["192.0.2.1".to_owned()],
            ..Default::default()
        });
        let live = LiveTelemetry {
            lan_devices: vec![LanDevice {
                ip: "192.0.2.1".to_owned(),
                hostname: "workstation".to_owned(),
                ..Default::default()
            }],
            ..Default::default()
        };

        let snapshot = DeviceCollectionSnapshot::from_store(&data);
        let devices = snapshot.collect_devices(&live.lan_devices);
        assert_eq!(devices.len(), 2);
        assert_eq!(devices[0].ip, "192.0.2.1");
        assert_eq!(devices[0].mac, "02:00:00:00:00:01");
        assert_eq!(devices[0].custom_name, " Office ");
        assert_eq!(devices[0].routed_section, "first");
        assert_eq!(devices[1].ip, "192.0.2.2");
        assert_eq!(devices[1].custom_name, "Printer");
        assert_eq!(devices[1].interface, "br-lan");
    }

    #[test]
    fn page_node_latency_snapshot_preserves_visible_order_and_missing_values() {
        let mut live = LiveTelemetry::default();
        live.node_latencies_ms.insert("alpha".to_owned(), 12);
        live.node_latencies_ms.insert("beta".to_owned(), 34);
        let visible_tags = vec!["alpha".to_owned(), "missing".to_owned(), "beta".to_owned()];

        assert_eq!(
            snapshot_node_latencies(&live, &visible_tags),
            vec![Some(12), None, Some(34)]
        );
    }

    #[test]
    fn source_tag_snapshot_preserves_first_seen_order_and_deduplicates() {
        let inputs = vec![
            SourceTagInputSnapshot {
                id: "source-1".to_owned(),
                cached_tags: vec![
                    "node-a".to_owned(),
                    "node-b".to_owned(),
                    "node-a".to_owned(),
                ],
                proxy_links: Vec::new(),
                is_fptn: false,
                fptn_access_token: String::new(),
                fptn_sni: String::new(),
                sni: String::new(),
                fptn_bypass_method: String::new(),
                fptn_preferred_server: String::new(),
            },
            SourceTagInputSnapshot {
                id: "source-2".to_owned(),
                cached_tags: vec!["node-b".to_owned(), "node-c".to_owned()],
                proxy_links: Vec::new(),
                is_fptn: false,
                fptn_access_token: String::new(),
                fptn_sni: String::new(),
                sni: String::new(),
                fptn_bypass_method: String::new(),
                fptn_preferred_server: String::new(),
            },
        ];

        assert_eq!(
            collect_all_source_node_tags_from_inputs(&inputs),
            vec![
                "node-a".to_owned(),
                "node-b".to_owned(),
                "node-c".to_owned()
            ]
        );
    }

    #[test]
    fn source_detail_snapshot_copies_only_fields_used_by_the_view() {
        let source = OutboundSource {
            id: "source-1".to_owned(),
            enabled: false,
            name: "Primary".to_owned(),
            source_type: "warp".to_owned(),
            subscription_urls: vec!["https://sub.example.test/path".to_owned()],
            sub_upload_bytes: 10,
            sub_download_bytes: 20,
            sub_total_bytes: 100,
            sub_last_error: "last error".to_owned(),
            warp_ipv4: "172.16.0.2".to_owned(),
            wg_endpoint: "endpoint.example.test:2408".to_owned(),
            ..Default::default()
        };
        let snapshot = SourceDetailViewSnapshot::from(&source);
        assert_eq!(snapshot.id, "source-1");
        assert!(!snapshot.enabled);
        assert_eq!(snapshot.name, "Primary");
        assert_eq!(snapshot.source_type, "warp");
        assert_eq!(
            snapshot.subscription_hosts,
            vec!["sub.example.test".to_owned()]
        );
        assert_eq!(snapshot.sub_upload_bytes, 10);
        assert_eq!(snapshot.sub_download_bytes, 20);
        assert_eq!(snapshot.sub_total_bytes, 100);
        assert_eq!(snapshot.sub_last_error, "last error");
        assert_eq!(snapshot.warp_ipv4, "172.16.0.2");
        assert_eq!(snapshot.wg_endpoint, "endpoint.example.test:2408");
    }

    #[test]
    fn source_view_node_projection_preserves_cached_duplicates_and_order() {
        let input = SourceTagInputSnapshot {
            id: "source-1".to_owned(),
            cached_tags: vec![
                "cached-a".to_owned(),
                "cached-a".to_owned(),
                "cached-b".to_owned(),
            ],
            proxy_links: vec![
                "vless://11111111-1111-4111-8111-111111111111@example.test:443?security=tls&type=tcp#cached-b"
                    .to_owned(),
                "vless://11111111-1111-4111-8111-111111111111@example.test:443?security=tls&type=tcp#link-a"
                    .to_owned(),
            ],
            is_fptn: false,
            fptn_access_token: String::new(),
            fptn_sni: String::new(),
            sni: String::new(),
            fptn_bypass_method: String::new(),
            fptn_preferred_server: String::new(),
        };
        assert_eq!(
            collect_source_node_tags_for_view(&input),
            vec![
                "cached-a".to_owned(),
                "cached-a".to_owned(),
                "cached-b".to_owned(),
                "link-a".to_owned(),
            ]
        );
    }

    #[test]
    fn source_tag_input_skips_fptn_credentials_for_other_source_types() {
        let mut data = RouterStoreData::empty_base();
        data.outbound_sources.push(OutboundSource {
            id: "subscription-1".to_owned(),
            source_type: "subscription".to_owned(),
            fptn_access_token: "unused-token".to_owned(),
            fptn_sni: "unused-sni".to_owned(),
            ..Default::default()
        });
        let snapshots = source_tag_inputs_from_store(&data);
        assert_eq!(snapshots.len(), 1);
        assert!(!snapshots[0].is_fptn);
        assert!(snapshots[0].fptn_access_token.is_empty());
        assert!(snapshots[0].fptn_sni.is_empty());
    }

    #[test]
    fn server_clients_snapshot_copies_only_the_requested_page_and_preserves_indexes() {
        let clients = (0..7)
            .map(|index| InboundClient {
                id: format!("client-{index}"),
                name: if index == 6 {
                    "  ".to_owned()
                } else {
                    format!(" Client {index} ")
                },
                enabled: index % 2 == 0,
                up: index as u64 * 1024,
                down: index as u64 * 2048,
                ..Default::default()
            })
            .collect();
        let server = InboundServer {
            id: "server-1".to_owned(),
            label: "Edge".to_owned(),
            clients,
            ..Default::default()
        };

        let snapshot = ServerClientsViewSnapshot::from_server(&server, 1, true);
        assert!(snapshot.ru);
        assert_eq!(snapshot.server_id, "server-1");
        assert_eq!(snapshot.server_label, "Edge");
        assert_eq!(snapshot.client_count, 7);
        assert_eq!(snapshot.safe_page, 1);
        assert_eq!(snapshot.total_pages, 2);
        assert_eq!(snapshot.clients.len(), 1);
        assert_eq!(snapshot.clients[0].index, 6);
        assert_eq!(snapshot.clients[0].display_name, "client-6");
        assert!(snapshot.clients[0].enabled);
        assert_eq!(snapshot.clients[0].up, 6 * 1024);
        assert_eq!(snapshot.clients[0].down, 6 * 2048);
    }

    #[cfg(feature = "parental")]
    #[test]
    fn guest_mode_snapshot_contains_only_fields_used_by_the_view() {
        let mut data = RouterStoreData::empty_base();
        data.telegram.language = "en".to_owned();
        data.guest_mode.enabled = true;
        data.guest_mode.mode = "all".to_owned();
        data.guest_mode.isolate_lan = false;
        data.guest_mode.block_router_admin = false;
        data.guest_mode.guest_devices = vec!["192.0.2.1".to_owned()];
        data.guest_mode.trusted_devices = vec!["192.0.2.2".to_owned()];
        data.guest_mode.bandwidth_limit_mbps = 25;
        data.guest_mode.daily_time_limit = 90;

        let guest = &data.guest_mode;
        let snapshot = GuestModeViewSnapshot {
            ru: is_ru(&data),
            enabled: guest.enabled,
            mode: guest.mode.clone(),
            isolate_lan: guest.isolate_lan,
            block_router_admin: guest.block_router_admin,
            guest_device_count: guest.guest_devices.len(),
            trusted_device_count: guest.trusted_devices.len(),
            bandwidth_limit_mbps: guest.bandwidth_limit_mbps,
            daily_time_limit: guest.daily_time_limit,
        };

        assert!(!snapshot.ru);
        assert!(snapshot.enabled);
        assert_eq!(snapshot.mode, "all");
        assert!(!snapshot.isolate_lan);
        assert!(!snapshot.block_router_admin);
        assert_eq!(snapshot.guest_device_count, 1);
        assert_eq!(snapshot.trusted_device_count, 1);
        assert_eq!(snapshot.bandwidth_limit_mbps, 25);
        assert_eq!(snapshot.daily_time_limit, 90);
    }
    #[test]
    fn server_detail_projection_preserves_display_fields_and_defaults() {
        let server = InboundServer {
            id: "server-2".to_owned(),
            enabled: false,
            label: "  Edge gateway  ".to_owned(),
            protocol: "wireguard".to_owned(),
            listen_port: 51820,
            security: String::new(),
            public_host: "vpn.example.test".to_owned(),
            routing_mode: String::new(),
            clients: vec![InboundClient::default(), InboundClient::default()],
            ..Default::default()
        };

        let snapshot = ServerDetailViewSnapshot::from(&server);
        assert_eq!(snapshot.display_name(), "Edge gateway");
        assert!(!snapshot.enabled);
        assert_eq!(snapshot.protocol, "wireguard");
        assert_eq!(snapshot.listen_port, 51820);
        assert_eq!(snapshot.security_label(), "none");
        assert_eq!(snapshot.public_host, "vpn.example.test");
        assert_eq!(snapshot.routing_mode_label(), "rules");
        assert_eq!(snapshot.client_count, 2);
    }
}

#[cfg(test)]
mod section_count_projection_tests {
    use super::*;

    #[test]
    fn candidate_group_tags_keep_balancer_then_sorted_proxy_order() {
        let section = RoutingSection {
            id: "main".to_owned(),
            balancer_refs: vec![
                "primary".to_owned(),
                "primary".to_owned(),
                "backup".to_owned(),
            ],
            ..Default::default()
        };
        let clash = serde_json::json!({
            "proxies": {
                "bal-main-backup": {},
                "bal-main-primary": {},
                "unrelated": {}
            }
        });

        assert_eq!(
            candidate_section_group_tags(&section, Some(&clash)),
            vec![
                "bal-main-primary".to_owned(),
                "bal-main-backup".to_owned(),
                "sel-main".to_owned(),
                "main-out".to_owned(),
                "main".to_owned(),
            ]
        );
    }

    #[test]
    fn borrowed_section_counts_match_ordered_unique_collectors() {
        let mut data = RouterStoreData::empty_base();
        let mut section = RoutingSection {
            id: "main".to_string(),
            community_lists: vec![
                " youtube ".to_string(),
                "youtube".to_string(),
                "GitHub".to_string(),
                "github".to_string(),
                " ".to_string(),
            ],
            domains: vec![
                " example.com ".to_string(),
                "example.com".to_string(),
                "EXAMPLE.com".to_string(),
            ],
            user_domains: vec!["sub.example.com".to_string()],
            condition_refs: vec!["cond-1".to_string()],
            ..Default::default()
        };
        data.conditions.push(crate::store::TrafficCondition {
            id: "cond-1".to_string(),
            community_lists: vec!["youtube".to_string(), " discord ".to_string()],
            domains: vec!["example.com".to_string(), "sub.example.com".to_string()],
            user_domains: vec!["other.example.com".to_string()],
            ..Default::default()
        });

        assert_eq!(
            count_section_lists(&data, &section),
            collect_section_lists(&data, &section).len()
        );
        assert_eq!(
            count_section_domains(&data, &section),
            collect_section_domains(&data, &section).len()
        );
        assert_eq!(
            collect_section_lists(&data, &section),
            vec![
                "youtube".to_owned(),
                "GitHub".to_owned(),
                "github".to_owned(),
                "discord".to_owned(),
            ]
        );
        assert_eq!(
            collect_section_domains(&data, &section),
            vec![
                "example.com".to_owned(),
                "EXAMPLE.com".to_owned(),
                "sub.example.com".to_owned(),
                "other.example.com".to_owned(),
            ]
        );

        section.community_lists.push("Discord".to_string());
        assert_eq!(
            count_section_lists(&data, &section),
            collect_section_lists(&data, &section).len()
        );
    }
}

#[cfg(test)]
mod device_collection_snapshot_tests {
    use super::*;

    #[test]
    fn device_detail_snapshot_precomputes_exclusion_and_visible_section_indexes() {
        let mut data = RouterStoreData::empty_base();
        data.device_registry.insert(
            "192.0.2.1".to_owned(),
            crate::store::DeviceMeta {
                ip: "192.0.2.1".to_owned(),
                mac: "AA:AA:AA:AA:AA:01".to_owned(),
                custom_name: "Registry phone".to_owned(),
                note: "registry note".to_owned(),
                static_lease: true,
                ..Default::default()
            },
        );
        data.device_registry.insert(
            "192.0.2.2".to_owned(),
            crate::store::DeviceMeta {
                ip: "192.0.2.2".to_owned(),
                mac: "BB:BB:BB:BB:BB:02".to_owned(),
                custom_name: "Registry-only".to_owned(),
                note: "managed".to_owned(),
                static_lease: true,
                ..Default::default()
            },
        );
        data.sections = vec![
            RoutingSection {
                id: "first".to_owned(),
                label: " First section ".to_owned(),
                fully_routed_ips: vec!["192.0.2.1".to_owned()],
                excluded_ips: vec!["192.0.2.3".to_owned()],
                ..Default::default()
            },
            RoutingSection {
                id: "second".to_owned(),
                label: "Second section".to_owned(),
                fully_routed_ips: vec!["192.0.2.1".to_owned(), "192.0.2.2".to_owned()],
                ..Default::default()
            },
        ];
        for index in 2..8 {
            data.sections.push(RoutingSection {
                id: format!("section-{index}"),
                label: format!("Section {index}"),
                ..Default::default()
            });
        }

        let snapshot = DeviceCollectionSnapshot::from_store(&data);
        let detail = DeviceDetailSnapshot::from_store(&data);
        assert_eq!(
            snapshot
                .routed_section_by_ip
                .get("192.0.2.1")
                .map(String::as_str),
            Some("first")
        );
        assert_eq!(
            snapshot
                .routed_section_by_ip
                .get("192.0.2.2")
                .map(String::as_str),
            Some("second")
        );
        assert!(detail.excluded_ips.contains("192.0.2.3"));
        assert_eq!(
            detail.section_labels.get("first").map(String::as_str),
            Some("First section")
        );
        assert_eq!(detail.visible_sections.len(), 6);
        assert_eq!(detail.visible_sections[0].id, "first");
        assert_eq!(detail.visible_sections[0].display_name, "First section");
        assert_eq!(detail.visible_sections[5].id, "section-5");

        let devices = snapshot.collect_devices(&[
            LanDevice {
                ip: "192.0.2.1".to_owned(),
                mac: "DD:DD:DD:DD:DD:01".to_owned(),
                custom_name: "Live phone".to_owned(),
                ..Default::default()
            },
            LanDevice {
                ip: "192.0.2.4".to_owned(),
                ..Default::default()
            },
        ]);
        assert_eq!(
            devices
                .iter()
                .map(|device| device.ip.as_str())
                .collect::<Vec<_>>(),
            vec!["192.0.2.1", "192.0.2.2", "192.0.2.4"]
        );
        assert_eq!(devices[0].mac, "DD:DD:DD:DD:DD:01");
        assert_eq!(devices[0].custom_name, "Registry phone");
        assert_eq!(devices[0].routed_section, "first");
        assert_eq!(devices[1].mac, "BB:BB:BB:BB:BB:02");
        assert_eq!(devices[1].custom_name, "Registry-only");
        assert_eq!(devices[1].interface, "br-lan");
        assert_eq!(devices[1].routed_section, "second");
        assert!(devices[2].routed_section.is_empty());
    }
}

#[cfg(test)]
mod section_active_latency_tests {
    use super::*;

    #[test]
    fn section_view_reads_only_the_active_node_latency() {
        let mut live = LiveTelemetry::default();
        live.node_latencies_ms.insert("node-a".to_string(), 42);
        live.node_latencies_ms.insert("node-b".to_string(), 17);

        assert_eq!(section_active_latency_ms(&live, "node-a"), Some(42));
        assert_eq!(section_active_latency_ms(&live, "missing"), None);
    }
}
