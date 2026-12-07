//! Native Smart Detect 2.0 background detector and target-section resolver.
//!
//! Consumes structured telemetry directly from `tachyon-core` (`/tachyon/anomalies` and
//! `/tachyon/flight?only_failed=true`), probes direct vs selected proxy sections through
//! `POST /tachyon/delay-batch`, enforces strict non-tunnel section exclusions (`block`,
//! `direct`, `bypass`, `dns`, `desync`), and persists confirmed domains to the chosen
//! target section's `user_domains` via transactional config updates + hot-reload.

use std::collections::{HashMap, HashSet};
use std::net::IpAddr;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tokio::sync::RwLock;

use crate::config_gen;
use crate::core_mgr::CoreManager;
use crate::crypto_gen;
use crate::store::{AppState, OutboundSource, RouterStoreData, RoutingSection, unix_now_secs};
use crate::transaction;
use crate::ubus_bridge;

const MAX_STREAKS: usize = 256;
const MAX_COOLDOWNS: usize = 512;
const MAX_TRS_MATCH_CACHE: usize = 512;
const MAX_RECENT_EVENTS: usize = 40;
const COOLDOWN_SECS: i64 = 300;
const DEFAULT_CONFIRM_WINDOW_SECS: i64 = 60;
const DEFAULT_MIN_FAILURES: u32 = 2;
const LOOP_INTERVAL_SECS: u64 = 30;
const MAX_PROBES_PER_TICK: usize = 3;
const TMPFS_COOLDOWN_PATH: &str = "/tmp/tachyon/smart_detect_seen.json";

/// Multi-label public suffixes that must never become the registered root domain.
const MULTI_LABEL_PUBLIC_SUFFIXES: &[&str] = &[
    "co.uk",
    "org.uk",
    "ac.uk",
    "gov.uk",
    "com.ru",
    "org.ru",
    "net.ru",
    "spb.ru",
    "msk.ru",
    "com.ua",
    "org.ua",
    "net.ua",
    "com.au",
    "net.au",
    "org.au",
    "co.jp",
    "ne.jp",
    "or.jp",
    "com.br",
    "net.br",
    "org.br",
    "com.tr",
    "com.cn",
    "net.cn",
    "org.cn",
    "co.in",
    "com.hk",
    "co.kr",
    "co.nz",
    "co.il",
    "co.za",
    "com.mx",
    "com.ar",
    "com.sg",
    "com.tw",
    "github.io",
    "gitlab.io",
    "pages.dev",
    "workers.dev",
    "vercel.app",
    "netlify.app",
    "herokuapp.com",
    "appspot.com",
    "googleapis.com",
    "amazonaws.com",
    "s3.amazonaws.com",
    "cloudfront.net",
    "azurewebsites.net",
    "fastly.net",
    "akamaiedge.net",
    "edgekey.net",
    "firebaseapp.com",
    "web.app",
    "fly.dev",
    "onrender.com",
    "r2.dev",
];

#[derive(Debug, Clone, Serialize, Deserialize)]
struct CandidateStreak {
    first_fail_unix: i64,
    last_seen_unix: i64,
    failures: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SmartDetectEvent {
    pub timestamp: i64,
    pub domain: String,
    pub saved_rule: String,
    pub section_id: String,
    pub action: String,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct TrsMatchCacheEntry {
    mtime_secs: u64,
    mtime_nanos: u32,
    file_len: u64,
    matcher_path: PathBuf,
    matcher_mtime_secs: u64,
    matcher_mtime_nanos: u32,
    matcher_file_len: u64,
    matched: bool,
    last_used_seq: u64,
}

#[derive(Debug, Default)]
struct SmartDetectRuntimeState {
    last_tick_unix: i64,
    paused_reason: String,
    streaks: HashMap<String, CandidateStreak>,
    cooldowns: HashMap<String, i64>,
    trs_match_cache: HashMap<(String, PathBuf), TrsMatchCacheEntry>,
    trs_cache_seq: u64,
    cooldowns_loaded: bool,
    recent_events: Vec<SmartDetectEvent>,
}

static RUNTIME_STATE: OnceLock<RwLock<SmartDetectRuntimeState>> = OnceLock::new();
static COOLDOWN_LOAD_LOCK: OnceLock<tokio::sync::Mutex<()>> = OnceLock::new();

fn runtime_state() -> &'static RwLock<SmartDetectRuntimeState> {
    RUNTIME_STATE.get_or_init(|| RwLock::new(SmartDetectRuntimeState::default()))
}

fn cooldown_load_lock() -> &'static tokio::sync::Mutex<()> {
    COOLDOWN_LOAD_LOCK.get_or_init(|| tokio::sync::Mutex::new(()))
}

const NON_TUNNEL_ACTIONS: &[&str] = &[
    "block", "reject", "direct", "bypass", "dns", "desync", "hosts", "zapret", "zapret2", "byedpi",
];
const NON_TUNNEL_CONNECTION_TYPES: &[&str] = &[
    "block", "reject", "direct", "bypass", "dns", "desync", "hosts",
];
const NON_TUNNEL_SOURCE_TYPES: &[&str] = &[
    "desync", "direct", "block", "reject", "zapret", "zapret2", "byedpi",
];

type SourceEligibilityIndex<'a> = HashMap<&'a str, bool>;

fn matches_ascii_case_insensitive(value: &str, candidates: &[&str]) -> bool {
    let value = value.trim();
    candidates
        .iter()
        .any(|candidate| value.eq_ignore_ascii_case(candidate))
}

/// Build a first-enabled-source index once instead of scanning all sources for every section.
fn build_source_eligibility_index(sources: &[OutboundSource]) -> SourceEligibilityIndex<'_> {
    let mut index = HashMap::with_capacity(sources.len());
    for source in sources.iter().filter(|source| source.enabled) {
        index.entry(source.id.as_str()).or_insert_with(|| {
            !matches_ascii_case_insensitive(&source.source_type, NON_TUNNEL_SOURCE_TYPES)
        });
    }
    index
}

fn is_section_eligible_with_source_lookup(
    sec: &RoutingSection,
    mut source_is_tunnel: impl FnMut(&str) -> Option<bool>,
) -> bool {
    if !sec.enabled
        || matches_ascii_case_insensitive(&sec.action, NON_TUNNEL_ACTIONS)
        || matches_ascii_case_insensitive(&sec.connection_type, NON_TUNNEL_CONNECTION_TYPES)
    {
        return false;
    }

    // Modular sections with `action = "connection"` can still point exclusively to `desync` sources.
    let has_other_tunnel_refs = !sec.outbound_group_refs.is_empty()
        || !sec.outbound_group_ref.trim().is_empty()
        || !sec.section_refs.is_empty()
        || !sec.balancer_refs.is_empty()
        || !sec.interfaces.is_empty()
        || !sec.output_interface.trim().is_empty();

    if !sec.outbound_source_refs.is_empty() && !has_other_tunnel_refs {
        let mut found_any = false;
        let mut has_tunnel_source = false;
        for source_ref in &sec.outbound_source_refs {
            if let Some(is_tunnel_source) = source_is_tunnel(source_ref.as_str()) {
                found_any = true;
                if is_tunnel_source {
                    has_tunnel_source = true;
                    break;
                }
            }
        }
        if found_any && !has_tunnel_source {
            return false;
        }
    }

    true
}

fn is_section_eligible_with_index(
    sec: &RoutingSection,
    source_index: &SourceEligibilityIndex<'_>,
) -> bool {
    is_section_eligible_with_source_lookup(sec, |source_ref| source_index.get(source_ref).copied())
}

/// Returns `true` strictly for active tunnel/proxy sections eligible as Smart Detect targets.
/// Non-tunnel actions (`block`, `reject`, `direct`, `bypass`, `dns`, `desync`, `hosts`) and
/// modular `Core Desync`-only sections are unconditionally excluded.
pub fn is_section_eligible(sec: &RoutingSection, sources: &[OutboundSource]) -> bool {
    // A one-off query is cheaper as a linear lookup; multi-section callers build and reuse the index.
    is_section_eligible_with_source_lookup(sec, |source_ref| {
        sources
            .iter()
            .find(|source| source.enabled && source.id == source_ref)
            .map(|source| {
                !matches_ascii_case_insensitive(&source.source_type, NON_TUNNEL_SOURCE_TYPES)
            })
    })
}

/// Resolve ordered eligible target section IDs for Smart Detect:
/// 1. Explicit single target `settings.smart_detect_section` (if set and eligible);
/// 2. Otherwise ordered `settings.smart_detect_sections` filtered by eligibility;
/// 3. Otherwise the first eligible tunnel section in `data.sections` (never `block`/`direct`/`desync`).
pub fn resolve_target_sections(data: &RouterStoreData) -> Vec<String> {
    let explicit = data.settings.smart_detect_section.trim();
    if !explicit.is_empty()
        && let Some(section) = data.sections.iter().find(|section| section.id == explicit)
        && is_section_eligible(section, &data.outbound_sources)
    {
        return vec![section.id.clone()];
    }

    // Only multi-target/fallback resolution needs a shared index across sections.
    let source_index = build_source_eligibility_index(&data.outbound_sources);

    if !data.settings.smart_detect_sections.is_empty() {
        let mut sections_by_id = HashMap::with_capacity(data.sections.len());
        for section in &data.sections {
            sections_by_id.entry(section.id.as_str()).or_insert(section);
        }

        let mut out = Vec::new();
        let mut seen = HashSet::with_capacity(data.settings.smart_detect_sections.len());
        for id in &data.settings.smart_detect_sections {
            let trimmed = id.trim();
            if trimmed.is_empty() || !seen.insert(trimmed) {
                continue;
            }
            if let Some(section) = sections_by_id.get(trimmed).copied()
                && is_section_eligible_with_index(section, &source_index)
            {
                out.push(section.id.clone());
            }
        }
        if !out.is_empty() {
            return out;
        }
    }

    for section in &data.sections {
        if is_section_eligible_with_index(section, &source_index) {
            return vec![section.id.clone()];
        }
    }
    Vec::new()
}

/// List all active tunnel sections eligible as Smart Detect targets.
pub fn list_eligible_sections(data: &RouterStoreData) -> Vec<Value> {
    let source_index = build_source_eligibility_index(&data.outbound_sources);
    data.sections
        .iter()
        .filter(|section| is_section_eligible_with_index(section, &source_index))
        .map(|section| {
            json!({
                "id": section.id,
                "label": if section.label.trim().is_empty() { &section.id } else { &section.label },
                "action": section.action,
                "connection_type": section.connection_type,
            })
        })
        .collect()
}

/// Normalize and validate a candidate hostname (rejects IPs, local domains, invalid syntax).
pub fn normalize_candidate_host(raw: &str) -> Option<String> {
    let trimmed = raw.trim().trim_end_matches('.');
    if trimmed.is_empty() || trimmed.len() > 253 {
        return None;
    }
    let no_scheme = trimmed
        .split_once("://")
        .map(|(_, rest)| rest)
        .unwrap_or(trimmed);
    let authority = no_scheme.split(['/', '?', '#']).next().unwrap_or(no_scheme);
    let host = if authority.starts_with('[') {
        return None;
    } else {
        authority.split(':').next().unwrap_or(authority)
    }
    .trim()
    .trim_end_matches('.')
    .to_ascii_lowercase();

    if host.is_empty() || !host.contains('.') || host.contains("..") {
        return None;
    }
    if host.parse::<IpAddr>().is_ok() {
        return None;
    }
    if !host
        .bytes()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'.')
    {
        return None;
    }
    if host
        .split('.')
        .any(|lbl| lbl.is_empty() || lbl.len() > 63 || lbl.starts_with('-') || lbl.ends_with('-'))
    {
        return None;
    }
    if matches!(
        host.as_str(),
        "localhost"
            | "localhost.localdomain"
            | "router.local"
            | "openwrt.lan"
            | "invalid"
            | "test"
            | "example"
    ) || host.ends_with(".local")
        || host.ends_with(".lan")
        || host.ends_with(".home")
        || host.ends_with(".arpa")
        || host.ends_with(".internal")
        || host.ends_with(".localhost")
        || host.ends_with(".invalid")
        || host.ends_with(".test")
        || host.ends_with(".example")
    {
        return None;
    }
    Some(host)
}

fn host_matches_domain_rule(host: &str, raw_rule: &str) -> bool {
    let token = raw_rule
        .split('#')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    if token.is_empty() {
        return false;
    }
    let clean = token
        .strip_prefix("domain:")
        .or_else(|| token.strip_prefix("full:"))
        .or_else(|| token.strip_prefix("domain_suffix:"))
        .unwrap_or(&token)
        .trim_start_matches("*.")
        .trim_start_matches('.')
        .trim_end_matches('.');
    if clean.is_empty() {
        return false;
    }
    host == clean || host.ends_with(&format!(".{clean}"))
}

/// Expand a detected subdomain to its registrable root domain when `expand_to_root` is true,
/// preserving multi-label public suffixes and refusing expansion if it would swallow an exclusion.
pub fn expand_to_registrable_domain(
    host: &str,
    expand_to_root: bool,
    excludes: &[String],
) -> String {
    if !expand_to_root {
        return host.to_string();
    }
    let labels: Vec<&str> = host.split('.').collect();
    if labels.len() <= 2 {
        return host.to_string();
    }

    let tail2 = format!("{}.{}", labels[labels.len() - 2], labels[labels.len() - 1]);
    let tail3 = if labels.len() >= 3 {
        Some(format!(
            "{}.{}.{}",
            labels[labels.len() - 3],
            labels[labels.len() - 2],
            labels[labels.len() - 1]
        ))
    } else {
        None
    };

    let candidate = if let Some(ref t3) = tail3
        && MULTI_LABEL_PUBLIC_SUFFIXES.contains(&t3.as_str())
    {
        if labels.len() <= 3 {
            return host.to_string();
        }
        format!("{}.{}", labels[labels.len() - 4], t3)
    } else if MULTI_LABEL_PUBLIC_SUFFIXES.contains(&tail2.as_str()) {
        if labels.len() <= 2 {
            return host.to_string();
        }
        format!("{}.{}", labels[labels.len() - 3], tail2)
    } else {
        tail2
    };

    // Never expand to a parent domain if an explicit exclusion sits underneath it.
    let would_swallow_exclude = excludes.iter().any(|ex| {
        let ex_clean = ex
            .split('#')
            .next()
            .unwrap_or("")
            .trim()
            .trim_start_matches("*.")
            .trim_start_matches('.')
            .trim_end_matches('.')
            .to_ascii_lowercase();
        !ex_clean.is_empty()
            && (ex_clean == candidate || ex_clean.ends_with(&format!(".{candidate}")))
    });
    if would_swallow_exclude {
        host.to_string()
    } else {
        candidate
    }
}

/// Extract normalized `.trs` list tokens configured for `smart_detect_exclude_lists`
/// as well as `community_lists` on active `block` / `direct` sections so domains in those
/// lists are never pulled into a proxy section.
fn collect_exclusion_trs_tokens(data: &RouterStoreData) -> Vec<String> {
    let mut out = Vec::new();
    let mut seen_tokens = HashSet::new();
    let mut push_tok = |raw: &str| {
        let clean = raw
            .trim()
            .trim_start_matches("trs-")
            .trim_end_matches(".trs")
            .trim_end_matches(".srs")
            .trim()
            .to_string();
        if !clean.is_empty() && seen_tokens.insert(clean.clone()) {
            out.push(clean);
        }
    };
    for raw in &data.settings.smart_detect_exclude_lists {
        push_tok(raw);
    }

    let mut conditions_by_id: HashMap<&str, &crate::store::TrafficCondition> =
        HashMap::with_capacity(data.conditions.len());
    for condition in &data.conditions {
        conditions_by_id
            .entry(condition.id.as_str())
            .or_insert(condition);
    }

    let mut pending_conditions = Vec::new();
    for section in data.sections.iter().filter(|section| section.enabled) {
        let action = section.action.trim().to_ascii_lowercase();
        let connection_type = section.connection_type.trim().to_ascii_lowercase();
        if matches!(action.as_str(), "block" | "reject" | "bypass" | "direct")
            || matches!(
                connection_type.as_str(),
                "block" | "reject" | "bypass" | "direct"
            )
        {
            for list in &section.community_lists {
                push_tok(list);
            }
            pending_conditions.extend(section.condition_refs.iter().map(String::as_str));
        }
    }

    let mut visited_conditions = HashSet::new();
    while let Some(condition_id) = pending_conditions.pop() {
        if !visited_conditions.insert(condition_id) {
            continue;
        }
        let Some(condition) = conditions_by_id.get(condition_id) else {
            continue;
        };
        if !condition.enabled {
            continue;
        }
        for list in &condition.community_lists {
            push_tok(list);
        }
        pending_conditions.extend(condition.children.iter().map(String::as_str));
    }

    out
}

fn is_safe_trs_list_token(token: &str) -> bool {
    if token.is_empty()
        || token.len() > 128
        || token.contains('/')
        || token.contains('\\')
        || token.chars().any(|character| character.is_control())
    {
        return false;
    }

    let mut components = Path::new(token).components();
    matches!(components.next(), Some(std::path::Component::Normal(_)))
        && components.next().is_none()
}

fn find_trs_list_paths(data: &RouterStoreData, token: &str) -> Result<Vec<std::path::PathBuf>, ()> {
    if !is_safe_trs_list_token(token) {
        return Err(());
    }

    let mut dirs = Vec::new();
    if !data.settings.rulesets_dir.trim().is_empty() {
        dirs.push(Path::new(data.settings.rulesets_dir.trim()).to_path_buf());
    }
    dirs.push(Path::new("/etc/tachyon/rulesets").to_path_buf());
    dirs.push(Path::new("/tmp/tachyon-rulesets").to_path_buf());

    let mut paths = Vec::new();
    for dir in dirs {
        for name in [
            format!("trs-{token}.trs"),
            format!("{token}.trs"),
            format!("community-{token}.trs"),
        ] {
            let p = dir.join(name);
            if p.is_file() && !paths.contains(&p) {
                paths.push(p);
            }
        }
    }
    Ok(paths)
}

fn trs_file_fingerprint(path: &Path) -> Option<(u64, u32, u64)> {
    let meta = std::fs::metadata(path).ok()?;
    let modified = meta.modified().ok()?;
    let dur = modified
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or(Duration::ZERO);
    Some((dur.as_secs(), dur.subsec_nanos(), meta.len()))
}

fn lookup_trs_match_cache(
    st: &mut SmartDetectRuntimeState,
    host: &str,
    path: &Path,
    file_fp: (u64, u32, u64),
    matcher_path: &Path,
    matcher_fp: (u64, u32, u64),
) -> Option<bool> {
    let key = (host.to_string(), path.to_path_buf());
    if let Some(entry) = st.trs_match_cache.get_mut(&key) {
        let file_unchanged = (entry.mtime_secs, entry.mtime_nanos, entry.file_len) == file_fp;
        let matcher_unchanged = entry.matcher_path.as_path() == matcher_path
            && (
                entry.matcher_mtime_secs,
                entry.matcher_mtime_nanos,
                entry.matcher_file_len,
            ) == matcher_fp;
        if file_unchanged && matcher_unchanged {
            st.trs_cache_seq = st.trs_cache_seq.saturating_add(1);
            entry.last_used_seq = st.trs_cache_seq;
            return Some(entry.matched);
        }
        st.trs_match_cache.remove(&key);
    }
    None
}

fn insert_trs_match_cache_bounded(
    st: &mut SmartDetectRuntimeState,
    host: &str,
    path: &Path,
    file_fp: (u64, u32, u64),
    matcher_path: &Path,
    matcher_fp: (u64, u32, u64),
    matched: bool,
) {
    let key = (host.to_string(), path.to_path_buf());
    if !st.trs_match_cache.contains_key(&key)
        && st.trs_match_cache.len() >= MAX_TRS_MATCH_CACHE
        && let Some(victim) = st
            .trs_match_cache
            .iter()
            .min_by_key(|(_, entry)| entry.last_used_seq)
            .map(|(key, _)| key.clone())
    {
        st.trs_match_cache.remove(&victim);
    }
    st.trs_cache_seq = st.trs_cache_seq.saturating_add(1);
    st.trs_match_cache.insert(
        key,
        TrsMatchCacheEntry {
            mtime_secs: file_fp.0,
            mtime_nanos: file_fp.1,
            file_len: file_fp.2,
            matcher_path: matcher_path.to_path_buf(),
            matcher_mtime_secs: matcher_fp.0,
            matcher_mtime_nanos: matcher_fp.1,
            matcher_file_len: matcher_fp.2,
            matched,
            last_used_seq: st.trs_cache_seq,
        },
    );
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum TrsExclusionResult {
    Matched(String),
    NoMatch,
    Unavailable(String),
}

async fn explain_exclusion_trs_match_with_rt(
    matcher_path: &Path,
    host: &str,
    data: &RouterStoreData,
    rt_lock: &RwLock<SmartDetectRuntimeState>,
) -> TrsExclusionResult {
    let tokens = collect_exclusion_trs_tokens(data);
    if tokens.is_empty() {
        return TrsExclusionResult::NoMatch;
    }
    if !matcher_path.is_file() {
        return TrsExclusionResult::Unavailable(
            "Tachyon Core matcher executable is unavailable".to_string(),
        );
    }

    let matcher_path = matcher_path.to_path_buf();
    let matcher_fp = trs_file_fingerprint(&matcher_path);
    let mut unavailable_reason = None;

    for token in tokens {
        let paths = match find_trs_list_paths(data, &token) {
            Ok(paths) => paths,
            Err(()) => {
                unavailable_reason.get_or_insert_with(|| {
                    "Configured exclusion list name is not a single safe filename".to_string()
                });
                continue;
            }
        };
        if paths.is_empty() {
            unavailable_reason.get_or_insert_with(|| {
                format!(
                    "Configured exclusion list '{token}' is not present in the rulesets directories"
                )
            });
            continue;
        }

        for path in paths {
            let file_fp = trs_file_fingerprint(&path);
            if let (Some(file_fp), Some(matcher_fp)) = (file_fp, matcher_fp) {
                let cached = {
                    let mut rt = rt_lock.write().await;
                    lookup_trs_match_cache(&mut rt, host, &path, file_fp, &matcher_path, matcher_fp)
                };
                match cached {
                    Some(true) => {
                        return TrsExclusionResult::Matched(format!("excluded_trs:{token}"));
                    }
                    Some(false) => continue,
                    None => {}
                }
            }

            let mut cmd = tokio::process::Command::new(&matcher_path);
            cmd.args(["rule-set", "match", "--domain", host])
                .arg(&path)
                .stdout(std::process::Stdio::piped())
                .stderr(std::process::Stdio::null())
                .kill_on_drop(true);

            let output = match tokio::time::timeout(Duration::from_secs(2), cmd.output()).await {
                Ok(Ok(out)) if out.status.success() => out,
                Ok(Ok(out)) => {
                    unavailable_reason.get_or_insert_with(|| {
                        format!(
                            "Core matcher exited with status {:?} for exclusion list '{token}'",
                            out.status.code()
                        )
                    });
                    continue;
                }
                Ok(Err(err)) => {
                    unavailable_reason.get_or_insert_with(|| {
                        format!("Core matcher could not read exclusion list '{token}': {err}")
                    });
                    continue;
                }
                Err(_) => {
                    unavailable_reason.get_or_insert_with(|| {
                        format!("Core matcher timed out for exclusion list '{token}'")
                    });
                    continue;
                }
            };

            let output_text = String::from_utf8_lossy(&output.stdout);
            let output_lines: Vec<&str> = output_text
                .lines()
                .map(str::trim)
                .filter(|line| !line.is_empty())
                .collect();
            let matched = output_lines
                .iter()
                .any(|line| line.starts_with("[0] match"));
            let explicit_no_match = output_lines
                .iter()
                .all(|line| line.starts_with("[0] no match"));
            if !matched && !output_lines.is_empty() && !explicit_no_match {
                unavailable_reason.get_or_insert_with(|| {
                    format!(
                        "Core matcher returned an unrecognized result for exclusion list '{token}'"
                    )
                });
                continue;
            }

            if let (Some(file_fp), Some(matcher_fp)) = (file_fp, matcher_fp) {
                let mut rt = rt_lock.write().await;
                insert_trs_match_cache_bounded(
                    &mut rt,
                    host,
                    &path,
                    file_fp,
                    &matcher_path,
                    matcher_fp,
                    matched,
                );
            }
            if matched {
                return TrsExclusionResult::Matched(format!("excluded_trs:{token}"));
            }
        }
    }

    match unavailable_reason {
        Some(reason) => TrsExclusionResult::Unavailable(reason),
        None => TrsExclusionResult::NoMatch,
    }
}

async fn explain_exclusion_trs_match(
    core: &CoreManager,
    host: &str,
    data: &RouterStoreData,
) -> TrsExclusionResult {
    let bin_path = core.resolve_bin_path().await;
    if bin_path.trim().is_empty() {
        return TrsExclusionResult::Unavailable("Tachyon Core matcher path is empty".to_string());
    }
    explain_exclusion_trs_match_with_rt(Path::new(&bin_path), host, data, runtime_state()).await
}

fn trs_exclusion_result_reason(result: TrsExclusionResult) -> Option<String> {
    match result {
        TrsExclusionResult::Matched(reason) => Some(reason),
        TrsExclusionResult::NoMatch => None,
        TrsExclusionResult::Unavailable(reason) => {
            Some(format!("trs_exclusion_unavailable:{reason}"))
        }
    }
}

async fn domain_matches_exclusion_trs_lists(
    core: &CoreManager,
    host: &str,
    data: &RouterStoreData,
) -> bool {
    !matches!(
        explain_exclusion_trs_match(core, host, data).await,
        TrsExclusionResult::NoMatch
    )
}

pub fn explain_domain_exclusion(host: &str, data: &RouterStoreData) -> Option<String> {
    if let Some(rule) = data
        .settings
        .smart_detect_exclude
        .iter()
        .find(|ex| host_matches_domain_rule(host, ex))
    {
        return Some(format!("smart_detect_exclude:{}", rule.trim()));
    }

    for sec in data.sections.iter().filter(|s| s.enabled) {
        if sec
            .domains
            .iter()
            .chain(sec.user_domains.iter())
            .chain(sec.exclude_domains.iter())
            .any(|d| host_matches_domain_rule(host, d))
        {
            return Some(format!("section:{}", sec.id));
        }
        for cref in &sec.condition_refs {
            if let Some(cond) = data.conditions.iter().find(|c| c.id == *cref)
                && cond
                    .domains
                    .iter()
                    .chain(cond.user_domains.iter())
                    .chain(cond.exclude_domains.iter())
                    .any(|d| host_matches_domain_rule(host, d))
            {
                return Some(format!("condition:{}", cond.id));
            }
        }
    }

    None
}

/// Check if a domain is excluded by `smart_detect_exclude` or already matched by any active section
/// (including `block`, `direct`, `bypass`, or already-learned `user_domains`).
pub fn is_domain_excluded_or_routed(host: &str, data: &RouterStoreData) -> bool {
    explain_domain_exclusion(host, data).is_some()
}

fn is_direct_outbound_tag(tag: &str) -> bool {
    matches!(
        tag.trim().to_ascii_lowercase().as_str(),
        "" | "direct" | "direct-out" | "bypass" | "direct-bypass"
    )
}

/// Extract candidate hostnames that failed over the direct/unproxied path from
/// `tachyon-core` `/tachyon/anomalies` and `/tachyon/flight?only_failed=true`.
pub fn extract_direct_failure_candidates(
    anomalies: Option<&Value>,
    flight_failures: Option<&Value>,
    mode: &str,
) -> Vec<String> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();

    if let Some(entries) = flight_failures
        .and_then(|v| v.get("entries"))
        .and_then(Value::as_array)
    {
        for e in entries {
            let outbound = e.get("outbound").and_then(Value::as_str).unwrap_or("");
            if !is_direct_outbound_tag(outbound) {
                continue;
            }
            let status = e.get("status").and_then(Value::as_str).unwrap_or("");
            let err_kind = e.get("error_kind").and_then(Value::as_str).unwrap_or("");
            let is_explicit_failure = !err_kind.trim().is_empty()
                || matches!(
                    status.trim().to_ascii_lowercase().as_str(),
                    "error" | "failed" | "timeout"
                );
            if !is_explicit_failure {
                continue;
            }
            let raw_host = e
                .get("host")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .or_else(|| e.get("destination").and_then(Value::as_str))
                .unwrap_or("");
            if let Some(host) = normalize_candidate_host(raw_host)
                && seen.insert(host.clone())
            {
                out.push(host);
            }
        }
    }

    let min_anom_fails = if mode.eq_ignore_ascii_case("plus") {
        1
    } else {
        2
    };
    if let Some(hosts) = anomalies
        .and_then(|v| v.get("hosts"))
        .and_then(Value::as_array)
    {
        for h in hosts {
            let fails = h
                .get("failures")
                .or_else(|| h.get("count"))
                .and_then(Value::as_u64)
                .unwrap_or(0);
            if fails < min_anom_fails {
                continue;
            }
            if let Some(ob) = h.get("outbound").and_then(Value::as_str)
                && !is_direct_outbound_tag(ob)
            {
                continue;
            }
            let raw_host = h.get("host").and_then(Value::as_str).unwrap_or("");
            if let Some(host) = normalize_candidate_host(raw_host)
                && seen.insert(host.clone())
            {
                out.push(host);
            }
        }
    }

    out
}

#[derive(Debug, Clone, Serialize)]
pub struct SmartDetectProbeOutcome {
    pub domain: String,
    pub saved_rule: String,
    pub direct_ok: bool,
    pub direct_ms: Option<u64>,
    pub matched_section: Option<String>,
    pub matched_outbound: Option<String>,
    pub proxy_ms: Option<u64>,
    pub tested_sections: Vec<Value>,
    pub verdict: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exclude_reason: Option<String>,
    pub applied: bool,
}

fn resolve_leaf_outbound_from_proxies_json(proxies_json: &Value, tag: &str) -> Option<String> {
    let proxies = proxies_json.get("proxies").and_then(Value::as_object)?;
    let mut cur = tag.trim();
    if cur.is_empty() {
        return None;
    }
    let mut visited = HashSet::new();
    for _ in 0..8 {
        if !visited.insert(cur.to_string()) {
            return None;
        }
        let entry = proxies.get(cur)?;
        let kind = entry
            .get("type")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_ascii_lowercase();
        let is_group = matches!(
            kind.as_str(),
            "selector" | "urltest" | "fallback" | "loadbalance" | "load-balance"
        );
        if !is_group {
            return Some(cur.to_string());
        }
        let next = entry.get("now").and_then(Value::as_str)?.trim();
        if next.is_empty() {
            return None;
        }
        cur = next;
    }
    None
}

async fn resolve_live_leaf_outbounds(
    core: &Arc<CoreManager>,
    tags: &[String],
) -> HashMap<String, String> {
    let mut resolved = HashMap::new();
    let Ok(proxies_json) = core.clash_request("GET", "/proxies", None).await else {
        return resolved;
    };
    for tag in tags {
        if let Some(leaf) = resolve_leaf_outbound_from_proxies_json(&proxies_json, tag) {
            resolved.insert(tag.clone(), leaf);
        }
    }
    resolved
}

#[derive(Debug, Clone)]
struct SmartDetectProbePair {
    section_id: String,
    outbound_tag: String,
    probe_tag: String,
}

#[derive(Debug, Clone)]
struct SmartDetectProbePlan {
    probe_pairs: Vec<SmartDetectProbePair>,
    names: Vec<String>,
}

fn build_smart_detect_probe_plan(
    targets: &[String],
    tag_map: &HashMap<String, String>,
    leaf_map: &HashMap<String, String>,
) -> anyhow::Result<SmartDetectProbePlan> {
    let mut probe_pairs = Vec::new();
    let mut names = vec!["direct".to_string()];
    let mut seen_names = HashSet::from(["direct".to_string()]);

    for section_id in targets {
        let Some(outbound_tag) = tag_map.get(section_id) else {
            continue;
        };
        if outbound_tag.is_empty()
            || is_direct_outbound_tag(outbound_tag)
            || outbound_tag.eq_ignore_ascii_case("block")
        {
            continue;
        }

        let probe_tag = leaf_map
            .get(outbound_tag)
            .cloned()
            .unwrap_or_else(|| outbound_tag.clone());
        if is_direct_outbound_tag(&probe_tag) || probe_tag.eq_ignore_ascii_case("block") {
            continue;
        }

        if seen_names.insert(probe_tag.clone()) {
            names.push(probe_tag.clone());
        }
        probe_pairs.push(SmartDetectProbePair {
            section_id: section_id.clone(),
            outbound_tag: outbound_tag.clone(),
            probe_tag,
        });
    }

    if probe_pairs.is_empty() {
        anyhow::bail!("Выбранные целевые секции не имеют активного outbound в tachyon-core");
    }

    Ok(SmartDetectProbePlan { probe_pairs, names })
}

async fn prepare_smart_detect_probe_plan(
    data: &RouterStoreData,
    core: &Arc<CoreManager>,
) -> anyhow::Result<SmartDetectProbePlan> {
    let targets = resolve_target_sections(data);
    if targets.is_empty() {
        anyhow::bail!("Нет активных прокси-секций для проверки Smart Detect");
    }

    let tag_map = config_gen::resolve_section_outbound_tags(data);
    let mut raw_tags = Vec::new();
    let mut seen_raw_tags = HashSet::new();
    for section_id in &targets {
        if let Some(tag) = tag_map.get(section_id)
            && !tag.is_empty()
            && !is_direct_outbound_tag(tag)
            && !tag.eq_ignore_ascii_case("block")
            && seen_raw_tags.insert(tag.clone())
        {
            raw_tags.push(tag.clone());
        }
    }

    let leaf_map = resolve_live_leaf_outbounds(core, &raw_tags).await;
    build_smart_detect_probe_plan(&targets, &tag_map, &leaf_map)
}

async fn run_delay_batch_probe(
    core: &Arc<CoreManager>,
    domain: &str,
    outbound_tags: &[String],
    timeout_ms: u64,
) -> anyhow::Result<Value> {
    let url = format!("https://{domain}/");
    let body = json!({
        "names": outbound_tags,
        "url": url,
        "timeout": timeout_ms,
    })
    .to_string();
    core.clash_request("POST", "/tachyon/delay-batch", Some(&body))
        .await
}

fn delay_from_batch(resp: &Value, tag: &str) -> Option<u64> {
    resp.get("results")
        .and_then(|r| r.get(tag))
        .and_then(|entry| entry.get("delay"))
        .and_then(Value::as_u64)
        .filter(|&ms| ms > 0)
}

fn insert_domain_into_section_and_linked_condition(
    candidate: &mut RouterStoreData,
    section_id: &str,
    domain_rule: &str,
) -> anyhow::Result<bool> {
    let Some(sec) = candidate.sections.iter_mut().find(|s| s.id == section_id) else {
        anyhow::bail!("Целевая секция '{section_id}' не найдена");
    };
    if !is_section_eligible(sec, &candidate.outbound_sources) {
        anyhow::bail!("Секция '{section_id}' не может использоваться как цель Smart Detect");
    }

    let mut changed = false;
    if !sec
        .domains
        .iter()
        .chain(sec.user_domains.iter())
        .any(|d| d.eq_ignore_ascii_case(domain_rule))
    {
        sec.user_domains.push(domain_rule.to_string());
        changed = true;
    }
    let linked_cond_id = sec.condition_refs.first().cloned();

    if let Some(ref cid) = linked_cond_id
        && let Some(cond) = candidate.conditions.iter_mut().find(|c| c.id == *cid)
        && !cond.is_composite()
        && !cond
            .domains
            .iter()
            .chain(cond.user_domains.iter())
            .any(|d| d.eq_ignore_ascii_case(domain_rule))
    {
        cond.user_domains.push(domain_rule.to_string());
        changed = true;
    }

    Ok(changed)
}

fn stage_detected_domains_batch(
    candidate: &mut RouterStoreData,
    items: &[(String, String)],
) -> anyhow::Result<usize> {
    let mut changed_sections = HashSet::new();

    for (section_id, domain_rule) in items {
        if insert_domain_into_section_and_linked_condition(candidate, section_id, domain_rule)? {
            changed_sections.insert(section_id.as_str());
        }
    }

    Ok(changed_sections.len())
}

pub(crate) async fn apply_detected_domains_batch(
    state: &Arc<AppState>,
    core: &Arc<CoreManager>,
    items: &[(String, String)],
) -> anyhow::Result<usize> {
    if items.is_empty() {
        return Ok(0);
    }
    let mut candidate = state.data.read().await.clone();
    let changed_sections = stage_detected_domains_batch(&mut candidate, items)?;
    if changed_sections == 0 {
        return Ok(0);
    }

    transaction::commit_transaction_with_source(state, candidate, "smart_detect").await?;
    ubus_bridge::sync_app_state_to_json_and_cache(state).await;
    if let Err(err) = core.apply_or_reload().await {
        eprintln!("[tachyon] smart_detect apply_or_reload failed: {err:#}");
        state.live.write().await.push_event(
            "warn",
            "smart_detect",
            &format!("Перезагрузка ядра после smart_detect не выполнена: {err:#}"),
        );
    }
    Ok(changed_sections)
}

async fn apply_detected_domain_to_section(
    state: &Arc<AppState>,
    core: &Arc<CoreManager>,
    section_id: &str,
    domain_rule: &str,
) -> anyhow::Result<bool> {
    apply_detected_domains_batch(
        state,
        core,
        &[(section_id.to_string(), domain_rule.to_string())],
    )
    .await
    .map(|n| n > 0)
}

async fn read_cooldowns_from_path(path: &Path, now: i64) -> Option<HashMap<String, i64>> {
    let raw = tokio::fs::read_to_string(path).await.ok()?;
    let map = serde_json::from_str::<HashMap<String, i64>>(&raw).ok()?;
    Some(
        map.into_iter()
            .filter(|(_, ts)| now.saturating_sub(*ts) < COOLDOWN_SECS)
            .take(MAX_COOLDOWNS)
            .collect(),
    )
}

async fn load_cooldowns_once() {
    let already_loaded = {
        let runtime = runtime_state().read().await;
        runtime.cooldowns_loaded
    };
    if already_loaded {
        return;
    }

    let _load_guard = cooldown_load_lock().lock().await;
    let already_loaded = {
        let runtime = runtime_state().read().await;
        runtime.cooldowns_loaded
    };
    if already_loaded {
        return;
    }

    let cooldowns = read_cooldowns_from_path(Path::new(TMPFS_COOLDOWN_PATH), unix_now_secs()).await;
    let mut runtime = runtime_state().write().await;
    if !runtime.cooldowns_loaded {
        runtime.cooldowns_loaded = true;
        if let Some(cooldowns) = cooldowns {
            runtime.cooldowns = cooldowns;
        }
    }
}

fn persist_cooldowns_tmpfs(cooldowns: &HashMap<String, i64>) {
    if cfg!(windows) {
        return;
    }
    let path = Path::new(TMPFS_COOLDOWN_PATH);
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(raw) = serde_json::to_string(cooldowns) {
        let _ = crypto_gen::write_file_if_changed(path, raw.as_bytes());
    }
}

fn record_cooldown_bounded(st: &mut SmartDetectRuntimeState, host: &str, now_ts: i64) {
    st.streaks.remove(host);
    st.cooldowns.insert(host.to_string(), now_ts);
    while st.cooldowns.len() > MAX_COOLDOWNS {
        let Some(oldest) = st
            .cooldowns
            .iter()
            .min_by_key(|(_, ts)| *ts)
            .map(|(k, _)| k.clone())
        else {
            break;
        };
        st.cooldowns.remove(&oldest);
    }
}

fn record_event(st: &mut SmartDetectRuntimeState, ev: SmartDetectEvent) {
    st.recent_events.push(ev);
    if st.recent_events.len() > MAX_RECENT_EVENTS {
        let drop_n = st.recent_events.len() - MAX_RECENT_EVENTS;
        st.recent_events.drain(0..drop_n);
    }
}

/// Probe a single domain against `direct` and the resolved Smart Detect target sections.
/// When `apply` is `true` and the domain fails directly while succeeding via a target section,
/// adds the normalized rule to that target section and reloads `tachyon-core`.
pub async fn probe_single_domain(
    state: &Arc<AppState>,
    core: &Arc<CoreManager>,
    raw_domain: &str,
    apply: bool,
) -> anyhow::Result<SmartDetectProbeOutcome> {
    let data = {
        let store = state.data.read().await;
        store.core_config_projection()
    };
    let plan = prepare_smart_detect_probe_plan(&data, core).await?;
    probe_single_domain_with_plan(state, core, raw_domain, apply, &data, &plan).await
}

async fn probe_single_domain_with_plan(
    state: &Arc<AppState>,
    core: &Arc<CoreManager>,
    raw_domain: &str,
    apply: bool,
    data: &RouterStoreData,
    plan: &SmartDetectProbePlan,
) -> anyhow::Result<SmartDetectProbeOutcome> {
    let Some(domain) = normalize_candidate_host(raw_domain) else {
        anyhow::bail!("Некорректное или локальное доменное имя: '{raw_domain}'");
    };

    let batch = run_delay_batch_probe(core, &domain, &plan.names, 5000).await?;
    let mut direct_ms = delay_from_batch(&batch, "direct");

    // Always confirm an apparent direct failure with a second short probe so transient
    // handshake/packet jitter on reachable sites cannot poison routing lists.
    if direct_ms.is_none() {
        tokio::time::sleep(Duration::from_millis(1200)).await;
        if let Ok(recheck) =
            run_delay_batch_probe(core, &domain, &["direct".to_string()], 4000).await
        {
            direct_ms = delay_from_batch(&recheck, "direct");
        }
    }

    let mut tested_sections = Vec::new();
    let mut matched_section: Option<String> = None;
    let mut matched_outbound: Option<String> = None;
    let mut proxy_ms: Option<u64> = None;
    for pair in &plan.probe_pairs {
        let ms = delay_from_batch(&batch, &pair.probe_tag);
        tested_sections.push(json!({
            "section_id": pair.section_id,
            "outbound_tag": pair.outbound_tag,
            "resolved_outbound": pair.probe_tag,
            "ok": ms.is_some(),
            "delay_ms": ms,
        }));
        if matched_section.is_none()
            && let Some(d_ms) = ms
        {
            matched_section = Some(pair.section_id.clone());
            matched_outbound = Some(pair.probe_tag.clone());
            proxy_ms = Some(d_ms);
        }
    }

    let mut saved_rule = expand_to_registrable_domain(
        &domain,
        data.settings.smart_detect_expand_to_root,
        &data.settings.smart_detect_exclude,
    );

    if direct_ms.is_none() && matched_section.is_some() && saved_rule != domain {
        // Never expand a failing subdomain (e.g. a dead tracker host) onto a root domain
        // that is either directly reachable itself or covered by an exclusion list.
        let expanded_excluded = is_domain_excluded_or_routed(&saved_rule, data)
            || domain_matches_exclusion_trs_lists(core, &saved_rule, data).await;
        if expanded_excluded {
            saved_rule = domain.clone();
        } else if let Ok(root_probe) =
            run_delay_batch_probe(core, &saved_rule, &["direct".to_string()], 4000).await
            && delay_from_batch(&root_probe, "direct").is_some()
        {
            saved_rule = domain.clone();
        }
    }

    let mut exclude_reason = explain_domain_exclusion(&domain, data)
        .or_else(|| explain_domain_exclusion(&saved_rule, data));
    if exclude_reason.is_none() {
        exclude_reason =
            trs_exclusion_result_reason(explain_exclusion_trs_match(core, &domain, data).await);
    }
    if exclude_reason.is_none() && saved_rule != domain {
        exclude_reason =
            trs_exclusion_result_reason(explain_exclusion_trs_match(core, &saved_rule, data).await);
    }

    let (verdict, applied) = if direct_ms.is_some() {
        ("direct_reachable".to_string(), false)
    } else if exclude_reason.is_some() {
        ("excluded_by_rule".to_string(), false)
    } else if let Some(ref sec_id) = matched_section {
        if apply {
            let added = apply_detected_domain_to_section(state, core, sec_id, &saved_rule).await?;
            let mut rt = runtime_state().write().await;
            record_event(
                &mut rt,
                SmartDetectEvent {
                    timestamp: unix_now_secs(),
                    domain: domain.clone(),
                    saved_rule: saved_rule.clone(),
                    section_id: sec_id.clone(),
                    action: if added {
                        "added".to_string()
                    } else {
                        "already_present".to_string()
                    },
                    detail: format!(
                        "Прямой доступ не прошёл; подтверждено через '{sec_id}' ({} мс)",
                        proxy_ms.unwrap_or(0)
                    ),
                },
            );
            (
                if added {
                    "added".to_string()
                } else {
                    "already_present".to_string()
                },
                added,
            )
        } else {
            ("proxy_confirmed".to_string(), false)
        }
    } else {
        ("unreachable_everywhere".to_string(), false)
    };

    Ok(SmartDetectProbeOutcome {
        domain,
        saved_rule,
        direct_ok: direct_ms.is_some(),
        direct_ms,
        matched_section,
        matched_outbound,
        proxy_ms,
        tested_sections,
        verdict,
        exclude_reason,
        applied,
    })
}

/// Remove an auto-detected domain from a section (and optionally add it to `smart_detect_exclude`).
pub async fn remove_detected_domain(
    state: &Arc<AppState>,
    core: &Arc<CoreManager>,
    section_id: &str,
    raw_domain: &str,
    add_to_exclude: bool,
) -> anyhow::Result<Value> {
    let target_dom = raw_domain.trim().to_ascii_lowercase();
    if target_dom.is_empty() {
        anyhow::bail!("Домен не указан");
    }

    let mut candidate = state.data.read().await.clone();
    let mut removed = false;
    let linked_cond_id = candidate
        .sections
        .iter()
        .find(|s| s.id == section_id)
        .and_then(|s| s.condition_refs.first().cloned());

    if let Some(sec) = candidate.sections.iter_mut().find(|s| s.id == section_id) {
        let before = sec.user_domains.len();
        sec.user_domains
            .retain(|d| !d.trim().eq_ignore_ascii_case(&target_dom));
        removed |= sec.user_domains.len() != before;
    }

    if let Some(ref cid) = linked_cond_id
        && let Some(cond) = candidate.conditions.iter_mut().find(|c| c.id == *cid)
    {
        let before = cond.user_domains.len();
        cond.user_domains
            .retain(|d| !d.trim().eq_ignore_ascii_case(&target_dom));
        removed |= cond.user_domains.len() != before;
    }

    let mut excluded_added = false;
    if add_to_exclude {
        let rule = expand_to_registrable_domain(
            &target_dom,
            candidate.settings.smart_detect_expand_to_root,
            &candidate.settings.smart_detect_exclude,
        );
        if !candidate
            .settings
            .smart_detect_exclude
            .iter()
            .any(|e| e.trim().eq_ignore_ascii_case(&rule))
        {
            candidate.settings.smart_detect_exclude.push(rule);
            excluded_added = true;
        }
    }

    if removed || excluded_added {
        transaction::commit_transaction_with_source(state, candidate, "smart_detect").await?;
        ubus_bridge::sync_app_state_to_json_and_cache(state).await;
        if let Err(err) = core.apply_or_reload().await {
            eprintln!("[tachyon] smart_detect apply_or_reload failed: {err:#}");
            state.live.write().await.push_event(
                "warn",
                "smart_detect",
                &format!("Перезагрузка ядра после smart_detect не выполнена: {err:#}"),
            );
        }
    }

    Ok(json!({
        "ok": true,
        "section_id": section_id,
        "domain": target_dom,
        "removed": removed,
        "excluded": excluded_added,
    }))
}

/// Snapshot of Smart Detect 2.0 configuration, resolved target sections, learned domains, and runtime status.
/// Build the Smart Detect status payload from borrowed store state.
///
/// Only the settings and routing fields exposed by this endpoint are materialized;
/// the full RouterStoreData (including cached proxy nodes and unrelated history) is
/// never cloned just to answer a status request.
fn build_smart_detect_status_config(data: &RouterStoreData) -> Value {
    let resolved_targets = resolve_target_sections(data);
    let eligible_sections = list_eligible_sections(data);

    let mut detected_domains = Vec::new();
    for sec in &data.sections {
        for domain in &sec.user_domains {
            let trimmed = domain.trim();
            if !trimmed.is_empty() {
                detected_domains.push(json!({
                    "domain": trimmed,
                    "section_id": sec.id,
                    "section_label": if sec.label.trim().is_empty() { &sec.id } else { &sec.label },
                }));
            }
        }
    }

    json!({
        "ok": true,
        "enabled": data.settings.smart_detect,
        "mode": data.settings.smart_detect_mode,
        "target_section": data.settings.smart_detect_section,
        "configured_sections": data.settings.smart_detect_sections,
        "resolved_targets": resolved_targets,
        "eligible_sections": eligible_sections,
        "expand_to_root": data.settings.smart_detect_expand_to_root,
        "exclude": data.settings.smart_detect_exclude,
        "exclude_lists": data.settings.smart_detect_exclude_lists,
        "persistent": data.settings.ai_persistent_smart_detect,
        "detected_domains": detected_domains,
    })
}

pub async fn get_status(state: &Arc<AppState>) -> Value {
    let mut response = {
        let data = state.data.read().await;
        build_smart_detect_status_config(&data)
    };
    let rt = runtime_state().read().await;
    let object = response
        .as_object_mut()
        .expect("Smart Detect status config must be a JSON object");
    object.insert("last_tick_unix".into(), json!(rt.last_tick_unix));
    object.insert("paused_reason".into(), json!(rt.paused_reason));
    object.insert("tracked_candidates".into(), json!(rt.streaks.len()));
    object.insert("cooldown_entries".into(), json!(rt.cooldowns.len()));
    object.insert("recent_events".into(), json!(rt.recent_events));
    response
}

/// Build the read-only store subset used by the 30-second Smart Detect worker.
/// Omit cached nodes and all unrelated config collections.
fn snapshot_smart_detect_tick_store(data: &RouterStoreData) -> RouterStoreData {
    let settings = crate::store::GlobalSettings {
        rulesets_dir: data.settings.rulesets_dir.clone(),
        smart_detect_section: data.settings.smart_detect_section.clone(),
        smart_detect_sections: data.settings.smart_detect_sections.clone(),
        smart_detect_exclude: data.settings.smart_detect_exclude.clone(),
        smart_detect_exclude_lists: data.settings.smart_detect_exclude_lists.clone(),
        ..crate::store::GlobalSettings::projection_base()
    };
    let sections = data
        .sections
        .iter()
        .map(|sec| RoutingSection {
            id: sec.id.clone(),
            enabled: sec.enabled,
            action: sec.action.clone(),
            connection_type: sec.connection_type.clone(),
            condition_refs: sec.condition_refs.clone(),
            outbound_source_refs: sec.outbound_source_refs.clone(),
            section_refs: sec.section_refs.clone(),
            balancer_refs: sec.balancer_refs.clone(),
            outbound_group_ref: sec.outbound_group_ref.clone(),
            outbound_group_refs: sec.outbound_group_refs.clone(),
            interfaces: sec.interfaces.clone(),
            output_interface: sec.output_interface.clone(),
            community_lists: sec.community_lists.clone(),
            domains: sec.domains.clone(),
            user_domains: sec.user_domains.clone(),
            exclude_domains: sec.exclude_domains.clone(),
            ..Default::default()
        })
        .collect();
    let conditions = data
        .conditions
        .iter()
        .map(|cond| crate::store::TrafficCondition {
            id: cond.id.clone(),
            community_lists: cond.community_lists.clone(),
            domains: cond.domains.clone(),
            user_domains: cond.user_domains.clone(),
            exclude_domains: cond.exclude_domains.clone(),
            ..Default::default()
        })
        .collect();
    let outbound_sources = data
        .outbound_sources
        .iter()
        .map(|src| OutboundSource {
            id: src.id.clone(),
            enabled: src.enabled,
            source_type: src.source_type.clone(),
            ..Default::default()
        })
        .collect();

    // GlobalSettings::default() generates credentials and probes the LAN; this worker
    // projection must contain only the selected Smart Detect inputs.
    RouterStoreData {
        settings,
        sections,
        conditions,
        outbound_sources,
        ..RouterStoreData::empty_base()
    }
}

/// Execute one bounded Smart Detect poll cycle (called by the background loop).
pub async fn run_smart_detect_tick(state: &Arc<AppState>, core: &Arc<CoreManager>) {
    let now = unix_now_secs();
    let (smart_detect_enabled, smart_detect_mode, ai_persistent_smart_detect, data_snap) = {
        let data = state.data.read().await;
        (
            data.settings.smart_detect,
            data.settings.smart_detect_mode.clone(),
            data.settings.ai_persistent_smart_detect,
            snapshot_smart_detect_tick_store(&data),
        )
    };
    let (core_running, wan_healthy, dns_healthy, config_drift) = {
        let live = state.live.read().await;
        (
            live.core_running,
            live.wan_healthy,
            live.dns_healthy,
            live.config_drift,
        )
    };

    if !smart_detect_enabled {
        let mut rt = runtime_state().write().await;
        rt.paused_reason = "disabled".to_string();
        return;
    }
    if !core_running {
        let mut rt = runtime_state().write().await;
        rt.last_tick_unix = now;
        rt.paused_reason = "core_stopped".to_string();
        return;
    }
    if !wan_healthy || !dns_healthy {
        let mut rt = runtime_state().write().await;
        rt.last_tick_unix = now;
        rt.paused_reason = "wan_or_dns_unhealthy".to_string();
        return;
    }
    if config_drift {
        let mut rt = runtime_state().write().await;
        rt.last_tick_unix = now;
        rt.paused_reason = "config_drift".to_string();
        return;
    }

    let targets = resolve_target_sections(&data_snap);
    if targets.is_empty() {
        let mut rt = runtime_state().write().await;
        rt.last_tick_unix = now;
        rt.paused_reason = "no_eligible_target_sections".to_string();
        return;
    }

    let (anomalies_res, flight_res) = tokio::join!(
        core.get_core_anomalies(),
        core.get_core_flight_filtered(true, None, 40),
    );
    let candidates = extract_direct_failure_candidates(
        anomalies_res.ok().as_ref(),
        flight_res.ok().as_ref(),
        &smart_detect_mode,
    );

    let is_plus = smart_detect_mode.eq_ignore_ascii_case("plus");
    let mut ready_to_probe: Vec<String> = Vec::new();
    load_cooldowns_once().await;
    {
        let mut rt = runtime_state().write().await;
        rt.last_tick_unix = now;
        rt.paused_reason.clear();
        rt.cooldowns
            .retain(|_, ts| now.saturating_sub(*ts) < COOLDOWN_SECS);
        rt.streaks
            .retain(|_, s| now.saturating_sub(s.last_seen_unix) < COOLDOWN_SECS);

        for host in candidates {
            if rt.cooldowns.contains_key(&host) {
                continue;
            }
            if is_domain_excluded_or_routed(&host, &data_snap) {
                continue;
            }
            let entry = rt.streaks.entry(host.clone()).or_insert(CandidateStreak {
                first_fail_unix: now,
                last_seen_unix: now,
                failures: 0,
            });
            entry.failures = entry.failures.saturating_add(1);
            entry.last_seen_unix = now;

            let confirmed = if is_plus {
                entry.failures >= 1
            } else {
                entry.failures >= DEFAULT_MIN_FAILURES
                    && now.saturating_sub(entry.first_fail_unix) >= DEFAULT_CONFIRM_WINDOW_SECS
            };
            if confirmed && ready_to_probe.len() < MAX_PROBES_PER_TICK {
                ready_to_probe.push(host);
            }
            if rt.streaks.len() > MAX_STREAKS {
                break;
            }
        }
    }

    let should_apply = ai_persistent_smart_detect;
    struct PendingDetect {
        domain: String,
        saved_rule: String,
        section_id: String,
        proxy_ms: Option<u64>,
    }
    let mut pending_batch: Vec<PendingDetect> = Vec::new();

    let probe_data = if ready_to_probe.is_empty() {
        None
    } else {
        Some({
            let store = state.data.read().await;
            store.core_config_projection()
        })
    };
    let probe_plan = match probe_data.as_ref() {
        Some(data) => Some(prepare_smart_detect_probe_plan(data, core).await),
        None => None,
    };

    for host in ready_to_probe {
        match explain_exclusion_trs_match(core, &host, &data_snap).await {
            TrsExclusionResult::Matched(_) => {
                let mut rt = runtime_state().write().await;
                rt.streaks.remove(&host);
                rt.cooldowns.insert(host, unix_now_secs());
                continue;
            }
            TrsExclusionResult::NoMatch => {}
            TrsExclusionResult::Unavailable(reason) => {
                let now_ts = unix_now_secs();
                let mut rt = runtime_state().write().await;
                rt.paused_reason = "trs_exclusion_unavailable".to_string();
                let recently_reported = rt.recent_events.iter().any(|event| {
                    event.action == "skipped_trs_unavailable"
                        && event.detail == reason
                        && now_ts.saturating_sub(event.timestamp) < 300
                });
                if !recently_reported {
                    record_event(
                        &mut rt,
                        SmartDetectEvent {
                            timestamp: now_ts,
                            domain: host.clone(),
                            saved_rule: String::new(),
                            section_id: String::new(),
                            action: "skipped_trs_unavailable".to_string(),
                            detail: reason,
                        },
                    );
                }
                break;
            }
        }
        let probe_result = match (&probe_data, &probe_plan) {
            (Some(data), Some(Ok(plan))) => {
                probe_single_domain_with_plan(state, core, &host, false, data, plan).await
            }
            (Some(_), Some(Err(err))) => Err(anyhow::anyhow!("{err:#}")),
            _ => continue,
        };
        match probe_result {
            Ok(outcome) => {
                if outcome.verdict == "proxy_confirmed"
                    && let Some(ref sec_id) = outcome.matched_section
                {
                    if should_apply {
                        pending_batch.push(PendingDetect {
                            domain: outcome.domain.clone(),
                            saved_rule: outcome.saved_rule.clone(),
                            section_id: sec_id.clone(),
                            proxy_ms: outcome.proxy_ms,
                        });
                    } else {
                        let mut rt = runtime_state().write().await;
                        record_event(
                            &mut rt,
                            SmartDetectEvent {
                                timestamp: unix_now_secs(),
                                domain: outcome.domain.clone(),
                                saved_rule: outcome.saved_rule.clone(),
                                section_id: sec_id.clone(),
                                action: "detected_non_persistent".to_string(),
                                detail:
                                    "Домен подтверждён, но постоянная запись в конфиг отключена"
                                        .to_string(),
                            },
                        );
                    }
                }
                let snap = {
                    let mut rt = runtime_state().write().await;
                    record_cooldown_bounded(&mut rt, &host, unix_now_secs());
                    rt.cooldowns.clone()
                };
                persist_cooldowns_tmpfs(&snap);
            }
            Err(_) => {
                let snap = {
                    let mut rt = runtime_state().write().await;
                    record_cooldown_bounded(&mut rt, &host, unix_now_secs());
                    rt.cooldowns.clone()
                };
                persist_cooldowns_tmpfs(&snap);
            }
        }
    }

    if !pending_batch.is_empty() {
        let pairs: Vec<(String, String)> = pending_batch
            .iter()
            .map(|p| (p.section_id.clone(), p.saved_rule.clone()))
            .collect();
        let batch_res = apply_detected_domains_batch(state, core, &pairs).await;
        let mut rt = runtime_state().write().await;
        match batch_res {
            Ok(applied_sections) => {
                let action = if applied_sections > 0 {
                    "added"
                } else {
                    "already_present"
                };
                for item in pending_batch {
                    record_event(
                        &mut rt,
                        SmartDetectEvent {
                            timestamp: unix_now_secs(),
                            domain: item.domain,
                            saved_rule: item.saved_rule,
                            section_id: item.section_id,
                            action: action.to_string(),
                            detail: format!(
                                "Прямой доступ не прошёл; подтверждено ({} мс)",
                                item.proxy_ms.unwrap_or(0)
                            ),
                        },
                    );
                }
            }
            Err(e) => {
                for item in pending_batch {
                    record_event(
                        &mut rt,
                        SmartDetectEvent {
                            timestamp: unix_now_secs(),
                            domain: item.domain,
                            saved_rule: item.saved_rule,
                            section_id: item.section_id,
                            action: "batch_error".to_string(),
                            detail: format!("Ошибка пакетного сохранения домена: {e}"),
                        },
                    );
                }
            }
        }
    }
}

/// Spawn the background Smart Detect 2.0 worker inside the `tachyon` daemon.
pub fn spawn_smart_detect_loop(state: Arc<AppState>, core: Arc<CoreManager>) {
    tokio::spawn(async move {
        // Allow initial daemon startup and first watchdog probe cycle to settle.
        tokio::time::sleep(Duration::from_secs(20)).await;
        let mut interval = tokio::time::interval(Duration::from_secs(LOOP_INTERVAL_SECS));
        interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        loop {
            interval.tick().await;
            Box::pin(run_smart_detect_tick(&state, &core)).await;
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mk_section(id: &str, action: &str, conn_type: &str, source_refs: &[&str]) -> RoutingSection {
        RoutingSection {
            id: id.to_string(),
            enabled: true,
            label: id.to_string(),
            action: action.to_string(),
            connection_type: conn_type.to_string(),
            outbound_source_refs: source_refs.iter().map(|s| s.to_string()).collect(),
            ..Default::default()
        }
    }

    #[test]
    fn smart_detect_probe_plan_deduplicates_outbound_checks() {
        let targets = vec!["main".to_string(), "backup".to_string()];
        let tag_map = HashMap::from([
            ("main".to_string(), "proxy-a".to_string()),
            ("backup".to_string(), "proxy-a".to_string()),
        ]);
        let leaf_map = HashMap::from([("proxy-a".to_string(), "node-a".to_string())]);

        let plan =
            build_smart_detect_probe_plan(&targets, &tag_map, &leaf_map).expect("build probe plan");

        assert_eq!(plan.names, vec!["direct".to_string(), "node-a".to_string()]);
        assert_eq!(plan.probe_pairs.len(), 2);
        assert_eq!(plan.probe_pairs[0].section_id, "main");
        assert_eq!(plan.probe_pairs[1].section_id, "backup");
        assert!(
            plan.probe_pairs
                .iter()
                .all(|pair| pair.probe_tag == "node-a")
        );
    }

    #[tokio::test]
    async fn cooldown_file_loader_discards_expired_entries() {
        let now = unix_now_secs();
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or_default();
        let path = std::env::temp_dir().join(format!(
            "tachyon-smart-detect-cooldowns-{}-{unique}.json",
            std::process::id()
        ));
        let raw = json!({
            "fresh.example": now,
            "expired.example": now.saturating_sub(COOLDOWN_SECS + 1),
        });
        tokio::fs::write(&path, raw.to_string())
            .await
            .expect("write cooldown fixture");

        let loaded = read_cooldowns_from_path(&path, now)
            .await
            .expect("read cooldown fixture");
        let _ = tokio::fs::remove_file(&path).await;

        assert_eq!(loaded.get("fresh.example"), Some(&now));
        assert!(!loaded.contains_key("expired.example"));
    }

    #[test]
    fn smart_detect_tick_snapshot_preserves_target_and_exclusion_inputs() {
        let data = RouterStoreData {
            settings: crate::store::GlobalSettings {
                smart_detect_section: "main".to_string(),
                smart_detect_sections: vec!["main".to_string()],
                smart_detect_exclude: vec!["skip.example".to_string()],
                smart_detect_exclude_lists: vec!["hagezi_pro".to_string()],
                rulesets_dir: "/tmp/tachyon-rulesets".to_string(),
                ..Default::default()
            },
            sections: vec![
                RoutingSection {
                    id: "main".to_string(),
                    enabled: true,
                    action: "connection".to_string(),
                    connection_type: "proxy".to_string(),
                    outbound_source_refs: vec!["source-a".to_string()],
                    condition_refs: vec!["condition-a".to_string()],
                    domains: vec!["section.example".to_string()],
                    user_domains: vec!["learned.example".to_string()],
                    exclude_domains: vec!["section-excluded.example".to_string()],
                    ..Default::default()
                },
                RoutingSection {
                    id: "direct".to_string(),
                    enabled: true,
                    action: "direct".to_string(),
                    connection_type: "direct".to_string(),
                    community_lists: vec!["direct-list".to_string()],
                    condition_refs: vec!["condition-a".to_string()],
                    ..Default::default()
                },
            ],
            conditions: vec![crate::store::TrafficCondition {
                id: "condition-a".to_string(),
                community_lists: vec!["condition-list".to_string()],
                domains: vec!["condition.example".to_string()],
                user_domains: vec!["condition-user.example".to_string()],
                exclude_domains: vec!["condition-excluded.example".to_string()],
                ..Default::default()
            }],
            outbound_sources: vec![OutboundSource {
                id: "source-a".to_string(),
                enabled: true,
                source_type: "vless".to_string(),
                cached_nodes: vec![crate::store::ParsedProxyNode::default()],
                ..Default::default()
            }],
            ..Default::default()
        };

        let snapshot = snapshot_smart_detect_tick_store(&data);
        assert!(snapshot.settings.admin_pass_hash.is_empty());
        assert!(snapshot.settings.admin_pass_salt.is_empty());
        assert!(snapshot.settings.session_secret.is_empty());
        assert!(snapshot.settings.clash_api_secret.is_empty());
        assert!(snapshot.settings.agent_api_token.is_empty());
        assert!(snapshot.settings.server_subscription_token.is_empty());
        assert!(snapshot.settings.source_network_interfaces.is_empty());
        assert_eq!(
            resolve_target_sections(&snapshot),
            resolve_target_sections(&data)
        );
        for host in [
            "skip.example",
            "section.example",
            "learned.example",
            "section-excluded.example",
            "condition.example",
            "condition-user.example",
            "condition-excluded.example",
        ] {
            assert_eq!(
                explain_domain_exclusion(host, &snapshot),
                explain_domain_exclusion(host, &data),
                "domain exclusion mismatch for {host}"
            );
        }
        assert_eq!(
            collect_exclusion_trs_tokens(&snapshot),
            collect_exclusion_trs_tokens(&data)
        );
        assert_eq!(snapshot.settings.rulesets_dir, data.settings.rulesets_dir);
        assert!(snapshot.settings.admin_pass_hash.is_empty());
        assert!(snapshot.settings.admin_pass_salt.is_empty());
        assert!(snapshot.settings.session_secret.is_empty());
        assert!(snapshot.settings.clash_api_secret.is_empty());
        assert!(snapshot.settings.agent_api_token.is_empty());
        assert!(snapshot.settings.source_network_interfaces.is_empty());
        assert_eq!(snapshot.outbound_sources.len(), 1);
        assert!(snapshot.outbound_sources[0].cached_nodes.is_empty());
    }

    #[test]
    fn smart_detect_status_config_preserves_public_fields() {
        let data = RouterStoreData {
            settings: crate::store::GlobalSettings {
                smart_detect: true,
                smart_detect_mode: "plus".to_string(),
                smart_detect_section: "main".to_string(),
                smart_detect_sections: vec!["main".to_string()],
                smart_detect_expand_to_root: true,
                smart_detect_exclude: vec!["skip.example".to_string()],
                smart_detect_exclude_lists: vec!["hagezi_pro".to_string()],
                ai_persistent_smart_detect: true,
                ..Default::default()
            },
            sections: vec![{
                let mut section = mk_section("main", "connection", "connection", &["source-a"]);
                section.label = "Main VPN".to_string();
                section.user_domains = vec!["learned.example".to_string(), " ".to_string()];
                section
            }],
            outbound_sources: vec![OutboundSource {
                id: "source-a".to_string(),
                enabled: true,
                source_type: "vless".to_string(),
                ..Default::default()
            }],
            ..Default::default()
        };

        let status = build_smart_detect_status_config(&data);
        assert_eq!(status["ok"], true);
        assert_eq!(status["enabled"], true);
        assert_eq!(status["mode"], "plus");
        assert_eq!(status["target_section"], "main");
        assert_eq!(status["configured_sections"], json!(["main"]));
        assert_eq!(status["resolved_targets"], json!(["main"]));
        assert_eq!(
            status["eligible_sections"],
            json!([{
                "id": "main",
                "label": "Main VPN",
                "action": "connection",
                "connection_type": "connection"
            }])
        );
        assert_eq!(status["expand_to_root"], true);
        assert_eq!(status["exclude"], json!(["skip.example"]));
        assert_eq!(status["exclude_lists"], json!(["hagezi_pro"]));
        assert_eq!(status["persistent"], true);
        assert_eq!(
            status["detected_domains"],
            json!([{
                "domain": "learned.example",
                "section_id": "main",
                "section_label": "Main VPN"
            }])
        );
    }

    #[test]
    fn target_resolution_never_picks_block_direct_or_desync_and_respects_explicit_target() {
        let mut data = RouterStoreData {
            outbound_sources: vec![
                OutboundSource {
                    id: "desync".to_string(),
                    enabled: true,
                    source_type: "desync".to_string(),
                    ..Default::default()
                },
                OutboundSource {
                    id: "sub_main".to_string(),
                    enabled: true,
                    source_type: "subscription".to_string(),
                    ..Default::default()
                },
                OutboundSource {
                    id: "sub_work".to_string(),
                    enabled: true,
                    source_type: "subscription".to_string(),
                    ..Default::default()
                },
            ],
            sections: vec![
                mk_section("block", "block", "block", &[]),
                mk_section("ByPass", "bypass", "direct", &[]),
                mk_section("Discord", "connection", "desync", &["desync"]),
                mk_section("YouTube", "connection", "connection", &["desync"]),
                mk_section("Main", "connection", "connection", &["sub_main"]),
                mk_section("WorkVPN", "connection", "connection", &["sub_work"]),
            ],
            ..Default::default()
        };

        // Even with block/bypass/desync listed first and no explicit selection, only Main is picked.
        data.settings.smart_detect_section.clear();
        data.settings.smart_detect_sections.clear();
        assert_eq!(resolve_target_sections(&data), vec!["Main".to_string()]);

        // If user explicitly configures Block as smart_detect_section, it is rejected and falls back.
        data.settings.smart_detect_section = "block".to_string();
        assert_eq!(resolve_target_sections(&data), vec!["Main".to_string()]);

        // Explicit valid target overrides the ordered list.
        data.settings.smart_detect_section = "WorkVPN".to_string();
        data.settings.smart_detect_sections = vec!["Main".to_string(), "WorkVPN".to_string()];
        assert_eq!(resolve_target_sections(&data), vec!["WorkVPN".to_string()]);

        // Without explicit target, ordered list is preserved while filtering out ineligible sections.
        data.settings.smart_detect_section.clear();
        data.settings.smart_detect_sections = vec![
            "block".to_string(),
            "Discord".to_string(),
            "WorkVPN".to_string(),
            "Main".to_string(),
        ];
        assert_eq!(
            resolve_target_sections(&data),
            vec!["WorkVPN".to_string(), "Main".to_string()]
        );
    }

    #[test]
    fn source_eligibility_index_preserves_first_enabled_duplicate_id_semantics() {
        let section = mk_section("main", "connection", "connection", &["duplicate"]);

        let first_enabled = vec![
            OutboundSource {
                id: "duplicate".to_string(),
                enabled: true,
                source_type: "desync".to_string(),
                ..Default::default()
            },
            OutboundSource {
                id: "duplicate".to_string(),
                enabled: true,
                source_type: "vless".to_string(),
                ..Default::default()
            },
        ];
        assert!(
            !is_section_eligible(&section, &first_enabled),
            "the first enabled matching source remains authoritative"
        );
        assert_eq!(
            is_section_eligible(&section, &first_enabled),
            is_section_eligible_with_index(
                &section,
                &build_source_eligibility_index(&first_enabled)
            ),
            "indexed and one-off lookup paths must agree"
        );

        let disabled_then_enabled = vec![
            OutboundSource {
                id: "duplicate".to_string(),
                enabled: false,
                source_type: "vless".to_string(),
                ..Default::default()
            },
            OutboundSource {
                id: "duplicate".to_string(),
                enabled: true,
                source_type: "desync".to_string(),
                ..Default::default()
            },
            OutboundSource {
                id: "duplicate".to_string(),
                enabled: true,
                source_type: "vless".to_string(),
                ..Default::default()
            },
        ];
        assert!(
            !is_section_eligible(&section, &disabled_then_enabled),
            "disabled duplicates are skipped, then the first enabled match wins"
        );
        assert_eq!(
            is_section_eligible(&section, &disabled_then_enabled),
            is_section_eligible_with_index(
                &section,
                &build_source_eligibility_index(&disabled_then_enabled)
            ),
            "indexed and one-off lookup paths must agree"
        );

        let disabled_tunnel_then_enabled_proxy = vec![
            OutboundSource {
                id: "duplicate".to_string(),
                enabled: false,
                source_type: "desync".to_string(),
                ..Default::default()
            },
            OutboundSource {
                id: "duplicate".to_string(),
                enabled: true,
                source_type: "vless".to_string(),
                ..Default::default()
            },
        ];
        assert!(
            is_section_eligible(&section, &disabled_tunnel_then_enabled_proxy),
            "disabled duplicate sources must not mask a later enabled tunnel source"
        );
        assert_eq!(
            is_section_eligible(&section, &disabled_tunnel_then_enabled_proxy),
            is_section_eligible_with_index(
                &section,
                &build_source_eligibility_index(&disabled_tunnel_then_enabled_proxy)
            ),
            "indexed and one-off lookup paths must agree"
        );
    }

    #[test]
    fn domain_normalization_expansion_and_exclusion_guards() {
        assert_eq!(
            normalize_candidate_host("Sub.Example.COM:443"),
            Some("sub.example.com".to_string())
        );
        assert_eq!(normalize_candidate_host("192.168.1.1"), None);
        assert_eq!(normalize_candidate_host("router.lan"), None);
        assert_eq!(normalize_candidate_host("localhost"), None);

        assert_eq!(
            expand_to_registrable_domain("cdn.media.example.com", true, &[]),
            "example.com"
        );
        assert_eq!(
            expand_to_registrable_domain("api.service.co.uk", true, &[]),
            "service.co.uk"
        );
        assert_eq!(
            expand_to_registrable_domain("my-app.github.io", true, &[]),
            "my-app.github.io"
        );
        // Do not expand when an exclusion lives under the parent domain.
        assert_eq!(
            expand_to_registrable_domain(
                "blocked.example.com",
                true,
                &["allowed.example.com".to_string()]
            ),
            "blocked.example.com"
        );
        assert_eq!(
            expand_to_registrable_domain("cdn.example.com", false, &[]),
            "cdn.example.com"
        );
    }

    #[test]
    fn extract_candidates_filters_only_direct_failures() {
        let flight = json!({
            "entries": [
                {"host": "direct-fail.example.org", "outbound": "direct", "status": "error", "error_kind": "timeout", "download": 0},
                {"host": "vk.com", "outbound": "direct", "status": "completed", "error_kind": "", "download": 0},
                {"host": "proxy-fail.example.org", "outbound": "bal-Main", "status": "error", "error_kind": "timeout", "download": 0},
                {"host": "direct-ok.example.org", "outbound": "direct", "status": "completed", "error_kind": "", "download": 1024},
                {"host": "1.2.3.4", "outbound": "direct", "status": "error", "error_kind": "timeout", "download": 0}
            ]
        });
        let anomalies = json!({
            "hosts": [
                {"host": "anom-host.example.net", "failures": 3},
                {"host": "single-hit.example.net", "failures": 1}
            ]
        });
        let default_cands =
            extract_direct_failure_candidates(Some(&anomalies), Some(&flight), "default");
        assert_eq!(
            default_cands,
            vec![
                "direct-fail.example.org".to_string(),
                "anom-host.example.net".to_string()
            ]
        );
        let plus_cands = extract_direct_failure_candidates(Some(&anomalies), Some(&flight), "plus");
        assert!(plus_cands.contains(&"single-hit.example.net".to_string()));
    }

    #[test]
    fn exclusion_trs_tokens_collect_and_normalize() {
        let mut store = RouterStoreData::default();
        store.settings.smart_detect_exclude_lists =
            vec!["trs-russia_outside.trs".to_string(), "geo-ru".to_string()];
        store.sections.push(RoutingSection {
            id: "DirectExclude".to_string(),
            enabled: true,
            action: "direct".to_string(),
            ..Default::default()
        });
        store.conditions.push(crate::store::TrafficCondition {
            id: "cond_direct".to_string(),
            enabled: true,
            community_lists: vec![
                "ru-direct".to_string(),
                "trs-russia_outside.trs".to_string(),
            ],
            ..Default::default()
        });
        store
            .sections
            .last_mut()
            .unwrap()
            .condition_refs
            .push("cond_direct".to_string());

        let tokens = collect_exclusion_trs_tokens(&store);
        assert_eq!(
            tokens,
            vec![
                "russia_outside".to_string(),
                "geo-ru".to_string(),
                "ru-direct".to_string(),
            ]
        );
    }

    #[test]
    fn apply_detected_domain_skips_composite_condition() {
        let mut candidate = RouterStoreData::default();
        candidate.outbound_sources.clear();
        candidate.outbound_sources.push(OutboundSource {
            id: "src_vpn".to_string(),
            enabled: true,
            source_type: "urls".to_string(),
            proxy_links: vec![
                "vless://11111111-1111-1111-1111-111111111111@203.0.113.10:443#NL".to_string(),
            ],
            ..Default::default()
        });

        candidate.conditions.push(crate::store::TrafficCondition {
            id: "c_discord".to_string(),
            enabled: true,
            condition_type: "atomic".to_string(),
            user_domains: vec!["discord.com".to_string()],
            ..Default::default()
        });
        candidate.conditions.push(crate::store::TrafficCondition {
            id: "cond_vpn_policy".to_string(),
            enabled: true,
            condition_type: "all".to_string(),
            children: vec!["c_discord".to_string()],
            ..Default::default()
        });
        candidate.conditions.push(crate::store::TrafficCondition {
            id: "cond_atomic".to_string(),
            enabled: true,
            condition_type: "atomic".to_string(),
            ..Default::default()
        });

        candidate.sections.push(RoutingSection {
            id: "vpn".to_string(),
            enabled: true,
            action: "proxy".to_string(),
            outbound_source_refs: vec!["src_vpn".to_string()],
            condition_refs: vec!["cond_vpn_policy".to_string()],
            ..Default::default()
        });
        candidate.sections.push(RoutingSection {
            id: "sec_atomic".to_string(),
            enabled: true,
            action: "proxy".to_string(),
            outbound_source_refs: vec!["src_vpn".to_string()],
            condition_refs: vec!["cond_atomic".to_string()],
            ..Default::default()
        });

        // Composite condition must NOT receive the detected domain
        assert!(
            insert_domain_into_section_and_linked_condition(
                &mut candidate,
                "vpn",
                "detected.example",
            )
            .expect("insert into composite-linked section")
        );
        assert_eq!(
            candidate
                .sections
                .iter()
                .find(|s| s.id == "vpn")
                .unwrap()
                .user_domains,
            vec!["detected.example".to_string()]
        );
        assert!(
            candidate
                .conditions
                .iter()
                .find(|c| c.id == "cond_vpn_policy")
                .unwrap()
                .user_domains
                .is_empty(),
            "composite condition must remain untouched"
        );

        // Plain atomic condition still mirrors the domain
        assert!(
            insert_domain_into_section_and_linked_condition(
                &mut candidate,
                "sec_atomic",
                "atomic.example",
            )
            .expect("insert into atomic-linked section")
        );
        assert_eq!(
            candidate
                .conditions
                .iter()
                .find(|c| c.id == "cond_atomic")
                .unwrap()
                .user_domains,
            vec!["atomic.example".to_string()]
        );

        let batch = stage_detected_domains_batch(
            &mut candidate,
            &[
                ("vpn".to_string(), "one.example".to_string()),
                ("sec_atomic".to_string(), "two.example".to_string()),
                ("vpn".to_string(), "one.example".to_string()),
                ("vpn".to_string(), "three.example".to_string()),
            ],
        )
        .expect("batch staging succeeds");
        assert_eq!(batch, 2);
        assert!(
            candidate
                .sections
                .iter()
                .find(|s| s.id == "vpn")
                .unwrap()
                .user_domains
                .contains(&"one.example".to_string())
        );
        assert!(
            candidate
                .sections
                .iter()
                .find(|s| s.id == "vpn")
                .unwrap()
                .user_domains
                .contains(&"three.example".to_string())
        );
        assert!(
            candidate
                .conditions
                .iter()
                .find(|c| c.id == "cond_atomic")
                .unwrap()
                .user_domains
                .contains(&"two.example".to_string())
        );
    }

    #[test]
    fn normalize_candidate_host_rejects_reserved_test_and_invalid_domains() {
        assert_eq!(normalize_candidate_host("nonexistent.invalid"), None);
        assert_eq!(normalize_candidate_host("probe.test"), None);
        assert_eq!(normalize_candidate_host("demo.example"), None);
        assert_eq!(normalize_candidate_host("router.home.arpa"), None);
        assert_eq!(
            normalize_candidate_host("cdn.discordapp.com"),
            Some("cdn.discordapp.com".to_string())
        );
    }

    #[test]
    fn resolve_leaf_outbound_follows_nested_groups_and_guards_cycles() {
        let proxies = json!({
            "proxies": {
                "sel-vpn": { "type": "Selector", "now": "bal-vpn" },
                "bal-vpn": { "type": "URLTest", "now": "node-de-1" },
                "node-de-1": { "type": "VLESS" },
                "loop-a": { "type": "Selector", "now": "loop-b" },
                "loop-b": { "type": "Fallback", "now": "loop-a" }
            }
        });
        assert_eq!(
            resolve_leaf_outbound_from_proxies_json(&proxies, "sel-vpn"),
            Some("node-de-1".to_string())
        );
        assert_eq!(
            resolve_leaf_outbound_from_proxies_json(&proxies, "node-de-1"),
            Some("node-de-1".to_string())
        );
        assert_eq!(
            resolve_leaf_outbound_from_proxies_json(&proxies, "loop-a"),
            None
        );
    }

    #[test]
    fn explain_domain_exclusion_reports_matching_source() {
        let mut data = RouterStoreData::default();
        data.settings.smart_detect_exclude = vec!["internal.corp".to_string()];
        data.conditions.push(crate::store::TrafficCondition {
            id: "cond_direct".to_string(),
            enabled: true,
            domains: vec!["bank.ru".to_string()],
            ..Default::default()
        });
        data.sections.push(crate::store::RoutingSection {
            id: "sec_direct".to_string(),
            enabled: true,
            condition_refs: vec!["cond_direct".to_string()],
            user_domains: vec!["custom.sec".to_string()],
            ..Default::default()
        });
        assert_eq!(
            explain_domain_exclusion("api.internal.corp", &data).as_deref(),
            Some("smart_detect_exclude:internal.corp")
        );
        assert_eq!(
            explain_domain_exclusion("online.bank.ru", &data).as_deref(),
            Some("condition:cond_direct")
        );
        assert_eq!(
            explain_domain_exclusion("custom.sec", &data).as_deref(),
            Some("section:sec_direct")
        );
        assert_eq!(explain_domain_exclusion("unmatched.org", &data), None);
    }

    #[test]
    fn trs_match_cache_is_bounded_lru_and_invalidates_file_or_matcher_fingerprints() {
        let mut st = SmartDetectRuntimeState::default();
        let list_path = PathBuf::from("/tmp/trs-russia_outside.trs");
        let matcher_path = PathBuf::from("/usr/bin/tachyon-core");
        let file_fp = (100, 0, 512);
        let matcher_fp = (200, 0, 2048);

        for i in 0..MAX_TRS_MATCH_CACHE {
            let host = format!("host-{i}.example");
            insert_trs_match_cache_bounded(
                &mut st,
                &host,
                &list_path,
                file_fp,
                &matcher_path,
                matcher_fp,
                i % 2 == 0,
            );
        }
        assert_eq!(st.trs_match_cache.len(), MAX_TRS_MATCH_CACHE);
        assert_eq!(
            lookup_trs_match_cache(
                &mut st,
                "host-0.example",
                &list_path,
                file_fp,
                &matcher_path,
                matcher_fp,
            ),
            Some(true)
        );
        assert_eq!(
            st.trs_match_cache
                .get(&("host-1.example".to_string(), list_path.clone()))
                .map(|entry| entry.matched),
            Some(false)
        );

        insert_trs_match_cache_bounded(
            &mut st,
            "newcomer.example",
            &list_path,
            file_fp,
            &matcher_path,
            matcher_fp,
            false,
        );
        assert_eq!(st.trs_match_cache.len(), MAX_TRS_MATCH_CACHE);
        assert!(
            st.trs_match_cache
                .contains_key(&("host-0.example".to_string(), list_path.clone()))
        );
        assert!(
            !st.trs_match_cache
                .contains_key(&("host-1.example".to_string(), list_path.clone()))
        );

        assert_eq!(
            lookup_trs_match_cache(
                &mut st,
                "host-0.example",
                &list_path,
                (101, 0, 512),
                &matcher_path,
                matcher_fp,
            ),
            None
        );
        assert!(
            !st.trs_match_cache
                .contains_key(&("host-0.example".to_string(), list_path.clone()))
        );

        insert_trs_match_cache_bounded(
            &mut st,
            "matcher-change.example",
            &list_path,
            file_fp,
            &matcher_path,
            matcher_fp,
            true,
        );
        assert_eq!(
            lookup_trs_match_cache(
                &mut st,
                "matcher-change.example",
                &list_path,
                file_fp,
                &matcher_path,
                (201, 0, 2048),
            ),
            None
        );
    }

    #[test]
    fn collect_exclusion_trs_tokens_walks_enabled_nested_conditions_and_ignores_disabled() {
        let data = crate::store::RouterStoreData {
            settings: crate::store::GlobalSettings {
                smart_detect_exclude_lists: vec!["trs-global.trs".to_string()],
                ..Default::default()
            },
            sections: vec![crate::store::RoutingSection {
                id: "block".to_string(),
                enabled: true,
                action: "block".to_string(),
                community_lists: vec!["trs-section.trs".to_string()],
                condition_refs: vec!["root".to_string(), "root".to_string()],
                ..Default::default()
            }],
            conditions: vec![
                crate::store::TrafficCondition {
                    id: "root".to_string(),
                    enabled: true,
                    community_lists: vec!["root.srs".to_string()],
                    children: vec![
                        "leaf".to_string(),
                        "disabled".to_string(),
                        "root".to_string(),
                    ],
                    ..Default::default()
                },
                crate::store::TrafficCondition {
                    id: "leaf".to_string(),
                    enabled: true,
                    community_lists: vec!["leaf.trs".to_string()],
                    children: vec!["root".to_string()],
                    ..Default::default()
                },
                crate::store::TrafficCondition {
                    id: "disabled".to_string(),
                    enabled: false,
                    community_lists: vec!["disabled.trs".to_string()],
                    ..Default::default()
                },
            ],
            ..Default::default()
        };

        assert_eq!(
            collect_exclusion_trs_tokens(&data),
            vec![
                "global".to_string(),
                "section".to_string(),
                "root".to_string(),
                "leaf".to_string()
            ]
        );
    }

    #[test]
    fn trs_list_path_resolution_rejects_non_filename_tokens() {
        let data = RouterStoreData::default();
        for token in [
            "../outside",
            "/etc/passwd",
            r"..\\outside",
            "nested/list",
            ".",
            "..",
            "",
        ] {
            assert!(
                find_trs_list_paths(&data, token).is_err(),
                "unsafe token was accepted: {token}"
            );
        }
        assert!(
            find_trs_list_paths(&data, "russia_outside")
                .unwrap()
                .is_empty()
        );
    }

    #[tokio::test]
    async fn unsafe_trs_exclusion_token_fails_closed() {
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "tachyon-smart-detect-unsafe-trs-{}-{unique}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).expect("create temporary directory");
        let matcher_path = dir.join("matcher");
        std::fs::write(&matcher_path, b"not executed").expect("create matcher placeholder");
        let data = RouterStoreData {
            settings: crate::store::GlobalSettings {
                rulesets_dir: dir.to_string_lossy().into_owned(),
                smart_detect_exclude_lists: vec!["../outside".to_string()],
                ..Default::default()
            },
            ..Default::default()
        };

        let result = explain_exclusion_trs_match_with_rt(
            &matcher_path,
            "example.com",
            &data,
            &RwLock::new(SmartDetectRuntimeState::default()),
        )
        .await;
        assert!(matches!(result, TrsExclusionResult::Unavailable(_)));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn trs_exclusion_check_distinguishes_no_match_from_unavailable() {
        use std::os::unix::fs::PermissionsExt;

        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "tachyon-smart-detect-trs-outcome-{}-{unique}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).expect("create rulesets directory");
        std::fs::write(dir.join("test.trs"), b"fixture").expect("write TRS fixture");

        let write_matcher = |name: &str, output: &str, exit_code: i32| {
            let path = dir.join(name);
            let script = format!("#!/bin/sh\nprintf '%s\\n' '{output}'\nexit {exit_code}\n");
            std::fs::write(&path, script).expect("write matcher fixture");
            let mut permissions = std::fs::metadata(&path)
                .expect("matcher metadata")
                .permissions();
            permissions.set_mode(0o755);
            std::fs::set_permissions(&path, permissions).expect("make matcher executable");
            path
        };

        let mut data = RouterStoreData::default();
        data.settings.rulesets_dir = dir.to_string_lossy().into_owned();
        data.settings.smart_detect_exclude_lists = vec!["test".to_string()];
        let rt = RwLock::new(SmartDetectRuntimeState::default());

        let no_match = write_matcher("matcher-no-match", "[0] no match", 0);
        assert_eq!(
            explain_exclusion_trs_match_with_rt(&no_match, "example.com", &data, &rt).await,
            TrsExclusionResult::NoMatch
        );

        let matched = write_matcher("matcher-match", "[0] match", 0);
        assert_eq!(
            explain_exclusion_trs_match_with_rt(&matched, "example.com", &data, &rt).await,
            TrsExclusionResult::Matched("excluded_trs:test".to_string())
        );

        let empty = write_matcher("matcher-empty", "", 0);
        assert_eq!(
            explain_exclusion_trs_match_with_rt(&empty, "example.com", &data, &rt).await,
            TrsExclusionResult::NoMatch
        );

        let unknown = write_matcher("matcher-unknown", "unexpected output", 0);
        assert!(matches!(
            explain_exclusion_trs_match_with_rt(&unknown, "example.com", &data, &rt).await,
            TrsExclusionResult::Unavailable(_)
        ));

        let failed = write_matcher("matcher-failed", "", 2);
        assert!(matches!(
            explain_exclusion_trs_match_with_rt(&failed, "example.com", &data, &rt).await,
            TrsExclusionResult::Unavailable(_)
        ));

        let mut missing_list = data.clone();
        missing_list.settings.smart_detect_exclude_lists = vec!["missing".to_string()];
        assert!(matches!(
            explain_exclusion_trs_match_with_rt(&no_match, "example.com", &missing_list, &rt).await,
            TrsExclusionResult::Unavailable(_)
        ));

        let missing_matcher = dir.join("missing-matcher");
        assert!(matches!(
            explain_exclusion_trs_match_with_rt(&missing_matcher, "example.com", &data, &rt).await,
            TrsExclusionResult::Unavailable(_)
        ));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn trs_match_cache_reuses_positive_and_negative_results_and_invalidates_changed_files() {
        use std::os::unix::fs::PermissionsExt;

        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or_default();
        let dir = std::env::temp_dir().join(format!(
            "tachyon-sd-trs-cache-{}-{unique}",
            std::process::id()
        ));
        let rules_dir = dir.join("rulesets");
        std::fs::create_dir_all(&rules_dir).unwrap();
        let trs_path = rules_dir.join("trs-russia_outside.trs");
        std::fs::write(&trs_path, "ru-bank.example\n").unwrap();

        let count_log = dir.join("invocations.log");
        let mock_bin = dir.join("mock-tachyon-core.sh");
        let script = format!(
            "#!/bin/sh\necho 1 >> \"{}\"\nif grep -Fxq \"$4\" \"$5\"; then\n  echo \"[0] match\"\nfi\n",
            count_log.display()
        );
        std::fs::write(&mock_bin, script).unwrap();
        std::fs::set_permissions(&mock_bin, std::fs::Permissions::from_mode(0o755)).unwrap();

        let state = AppState::load_or_create(dir.join("store.json")).expect("load store");
        {
            let mut store = state.data.write().await;
            store.settings.core_bin_path = mock_bin.to_string_lossy().into_owned();
            store.settings.rulesets_dir = rules_dir.to_string_lossy().into_owned();
            store.settings.smart_detect_exclude_lists = vec!["russia_outside".to_string()];
        }
        let rt_lock = RwLock::new(SmartDetectRuntimeState::default());
        let data_snap = {
            let store = state.data.read().await;
            snapshot_smart_detect_tick_store(&store)
        };
        let spawn_count = || {
            std::fs::read_to_string(&count_log)
                .map(|content| content.lines().count())
                .unwrap_or(0)
        };

        assert_eq!(
            explain_exclusion_trs_match_with_rt(
                &mock_bin,
                "ru-bank.example",
                &data_snap,
                &rt_lock,
            )
            .await,
            TrsExclusionResult::Matched("excluded_trs:russia_outside".to_string())
        );
        assert_eq!(spawn_count(), 1);
        assert_eq!(
            explain_exclusion_trs_match_with_rt(
                &mock_bin,
                "ru-bank.example",
                &data_snap,
                &rt_lock,
            )
            .await,
            TrsExclusionResult::Matched("excluded_trs:russia_outside".to_string())
        );
        assert_eq!(spawn_count(), 1);

        assert_eq!(
            explain_exclusion_trs_match_with_rt(&mock_bin, "other.example", &data_snap, &rt_lock,)
                .await,
            TrsExclusionResult::NoMatch
        );
        assert_eq!(spawn_count(), 2);
        assert_eq!(
            explain_exclusion_trs_match_with_rt(&mock_bin, "other.example", &data_snap, &rt_lock,)
                .await,
            TrsExclusionResult::NoMatch
        );
        assert_eq!(spawn_count(), 2);

        // A length change invalidates both positive/negative results for the changed list.
        std::fs::write(&trs_path, "ru-bank.example\nother.example\n").unwrap();
        assert_eq!(
            explain_exclusion_trs_match_with_rt(&mock_bin, "other.example", &data_snap, &rt_lock,)
                .await,
            TrsExclusionResult::Matched("excluded_trs:russia_outside".to_string())
        );
        assert_eq!(spawn_count(), 3);

        let _ = std::fs::remove_dir_all(&dir);
    }
}
