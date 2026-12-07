//! Native `tachyon-rs` configuration snapshots, profile import/export,
//! compact transfer codes (`tachyon://rs2/...`), factory reset, and streaming
//! binary version backup/rollback (`tachyon` & `tachyon-core`).
//!
//! 100% pure Rust, zero C/FFI crates, zero full-binary heap allocations,
//! and flash-wear safe via `crypto_gen::write_file_if_changed`.

use std::collections::{BTreeMap, HashSet};
use std::io::{BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

use base64::Engine as _;
use base64::engine::general_purpose::{STANDARD as B64_STD, URL_SAFE_NO_PAD as B64_URL};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};

use crate::crypto_gen;
use crate::store::{AppState, MirrorSectionsSeed, RouterStoreData, unix_now_secs};
use crate::transaction;

pub const PROFILE_FORMAT: &str = "tachyon-profile-v1";
pub const PROFILE_ENGINE: &str = "tachyon-rs";
pub const MAX_IMPORT_BYTES: usize = 4 * 1024 * 1024;
pub const DEFAULT_MAX_SNAPSHOTS: usize = 10;

static LAST_EXPORT_ASCII_JSON: OnceLock<Mutex<String>> = OnceLock::new();
static IMPORT_STAGING_BYTES: OnceLock<Mutex<Vec<u8>>> = OnceLock::new();

fn export_buffer() -> &'static Mutex<String> {
    LAST_EXPORT_ASCII_JSON.get_or_init(|| Mutex::new(String::new()))
}

fn import_buffer() -> &'static Mutex<Vec<u8>> {
    IMPORT_STAGING_BYTES.get_or_init(|| Mutex::new(Vec::new()))
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct SnapshotCounts {
    pub sections: usize,
    pub servers: usize,
    pub sources: usize,
    pub balancers: usize,
    pub conditions: usize,
    #[serde(default)]
    pub files: usize,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct SnapshotComponent {
    pub id: String,
    pub name: String,
    pub version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TachyonProfileV1 {
    pub format: String,
    #[serde(default = "default_engine")]
    pub engine: String,
    #[serde(default = "default_version")]
    pub version: String,
    #[serde(default = "default_scope")]
    pub scope: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub stamp: String,
    #[serde(default)]
    pub created_at: i64,
    #[serde(default)]
    pub counts: SnapshotCounts,
    #[serde(default)]
    pub section_names: Vec<String>,
    #[serde(default)]
    pub components: Vec<SnapshotComponent>,
    #[serde(default)]
    pub store_data: RouterStoreData,
    #[serde(default)]
    pub config_sections: Map<String, Value>,
    #[serde(default)]
    pub certs: BTreeMap<String, String>,
}

fn default_engine() -> String {
    PROFILE_ENGINE.to_string()
}

fn default_version() -> String {
    crate::store::TACHYON_VERSION.to_string()
}

fn default_scope() -> String {
    "full".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BinaryBackupMeta {
    pub component: String,
    pub version: String,
    pub sha256: String,
    pub size: u64,
    pub backed_up_at: i64,
}

pub fn data_dir_for_state(state: &AppState) -> PathBuf {
    state
        .path
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("/etc/tachyon"))
}

pub fn snapshots_dir(state: &AppState) -> PathBuf {
    data_dir_for_state(state).join("snapshots")
}

pub fn backups_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("backups")
}

fn certs_dir(state: &AppState) -> PathBuf {
    let local = data_dir_for_state(state).join("server-certs");
    if data_dir_for_state(state) != Path::new("/etc/tachyon") || !cfg!(target_os = "linux") {
        local
    } else {
        PathBuf::from("/etc/tachyon/server-certs")
    }
}

fn legacy_certs_dir(state: &AppState) -> PathBuf {
    let local = data_dir_for_state(state).join("certs");
    if local.exists() || !cfg!(target_os = "linux") {
        local
    } else {
        PathBuf::from("/etc/tachyon/certs")
    }
}

/// Convert Unix epoch seconds (UTC) into `YYYYMMDD-HHMMSS` using Howard Hinnant's civil calendar algorithm.
pub fn unix_secs_to_stamp(secs: i64) -> String {
    let t = secs.max(0);
    let days = t.div_euclid(86_400);
    let rem = t.rem_euclid(86_400);
    let hour = rem / 3600;
    let minute = (rem % 3600) / 60;
    let second = rem % 60;

    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if m <= 2 { y + 1 } else { y };

    format!("{year:04}{m:02}{d:02}-{hour:02}{minute:02}{second:02}")
}

fn sanitize_slug(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len().min(48));
    for ch in raw.trim().chars() {
        if out.len() >= 48 {
            break;
        }
        if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' {
            out.push(ch);
        } else if ch.is_whitespace() || ch == '.' {
            out.push('_');
        }
    }
    let trimmed = out.trim_matches('_');
    if trimmed.is_empty() {
        "snapshot".to_string()
    } else {
        trimmed.to_string()
    }
}

fn sanitize_snapshot_filename(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty()
        || trimmed.contains("..")
        || trimmed.contains('/')
        || trimmed.contains('\\')
        || trimmed.contains('\0')
    {
        return None;
    }
    Some(trimmed.to_string())
}

fn compute_counts(
    store_data: &RouterStoreData,
    config_sections: &Map<String, Value>,
    certs_len: usize,
) -> (SnapshotCounts, Vec<String>) {
    let mut section_names: Vec<String> = store_data
        .sections
        .iter()
        .map(|s| {
            if s.label.trim().is_empty() {
                s.id.clone()
            } else {
                s.label.clone()
            }
        })
        .collect();

    let mut sec_cnt = store_data.sections.len();
    let mut srv_cnt = store_data.servers.len();
    let mut src_cnt = store_data.outbound_sources.len();
    let mut bal_cnt = store_data.balancers.len();
    let mut cond_cnt = store_data.conditions.len();

    if !config_sections.is_empty() {
        let mut cs_sec = 0usize;
        let mut cs_srv = 0usize;
        let mut cs_src = 0usize;
        let mut cs_bal = 0usize;
        let mut cs_cond = 0usize;
        let mut cs_names = Vec::new();
        for (k, v) in config_sections {
            let Some(obj) = v.as_object() else {
                continue;
            };
            match obj.get(".type").and_then(Value::as_str).unwrap_or("") {
                "section" => {
                    cs_sec += 1;
                    let label = obj
                        .get("name")
                        .and_then(Value::as_str)
                        .filter(|s| !s.trim().is_empty())
                        .unwrap_or(k.as_str());
                    cs_names.push(label.to_string());
                }
                "server" => cs_srv += 1,
                "outbound_source" => cs_src += 1,
                "balancer" => cs_bal += 1,
                "condition" => cs_cond += 1,
                _ => {}
            }
        }
        sec_cnt = sec_cnt.max(cs_sec);
        srv_cnt = srv_cnt.max(cs_srv);
        src_cnt = src_cnt.max(cs_src);
        bal_cnt = bal_cnt.max(cs_bal);
        cond_cnt = cond_cnt.max(cs_cond);
        if section_names.is_empty() {
            section_names = cs_names;
        }
    }

    (
        SnapshotCounts {
            sections: sec_cnt,
            servers: srv_cnt,
            sources: src_cnt,
            balancers: bal_cnt,
            conditions: cond_cnt,
            files: certs_len,
        },
        section_names,
    )
}

fn read_certs_from_dir(dir: &Path, map: &mut BTreeMap<String, String>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Some(ext) = path.extension().and_then(|e| e.to_str()) else {
            continue;
        };
        if !matches!(ext, "crt" | "key" | "pem") {
            continue;
        }
        let Some(fname) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if map.contains_key(fname) {
            continue;
        }
        if let Ok(meta) = entry.metadata()
            && meta.len() <= 65_536
            && let Ok(content) = std::fs::read_to_string(&path)
        {
            map.insert(fname.to_string(), content);
        }
    }
}

fn collect_certs(state: &AppState) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    read_certs_from_dir(&certs_dir(state), &mut map);
    let legacy = legacy_certs_dir(state);
    if legacy != certs_dir(state) {
        read_certs_from_dir(&legacy, &mut map);
    }
    map
}

pub(crate) fn restore_certs(state: &AppState, certs: &BTreeMap<String, String>) -> usize {
    if certs.is_empty() {
        return 0;
    }
    let dir = certs_dir(state);
    let _ = std::fs::create_dir_all(&dir);
    let mut written = 0usize;
    for (fname, content) in certs {
        let Some(safe_name) = sanitize_snapshot_filename(fname) else {
            continue;
        };
        if !safe_name.ends_with(".crt")
            && !safe_name.ends_with(".key")
            && !safe_name.ends_with(".pem")
        {
            continue;
        }
        let dest = dir.join(&safe_name);
        if crypto_gen::write_file_if_changed(&dest, content.as_bytes()).is_ok() {
            written += 1;
        }
    }
    written
}

fn filter_routes_only_sections(sections: &Map<String, Value>) -> Map<String, Value> {
    let mut out = Map::new();
    for (k, v) in sections {
        let stype = v
            .as_object()
            .and_then(|o| o.get(".type"))
            .and_then(Value::as_str)
            .unwrap_or("");
        if matches!(
            stype,
            "section" | "outbound_source" | "outbound_group" | "balancer" | "condition" | "server"
        ) {
            out.insert(k.clone(), v.clone());
        }
    }
    out
}

fn filter_routes_only_store(store: &RouterStoreData) -> RouterStoreData {
    RouterStoreData {
        sections: store.sections.clone(),
        outbound_sources: store.outbound_sources.clone(),
        outbound_groups: store.outbound_groups.clone(),
        balancers: store.balancers.clone(),
        conditions: store.conditions.clone(),
        servers: store.servers.clone(),
        ..RouterStoreData::empty_base()
    }
}

fn collect_active_components(
    state: &AppState,
    fptn_enabled: bool,
    ts_enabled: bool,
) -> Vec<SnapshotComponent> {
    let mut comps = vec![SnapshotComponent {
        id: "tachyon".to_string(),
        name: "Tachyon".to_string(),
        version: crate::store::TACHYON_VERSION.to_string(),
    }];

    let core_ver =
        std::fs::read_to_string(crate::store::runtime_state_dir().join("tachyon-core-version"))
            .ok()
            .or_else(|| std::fs::read_to_string("/etc/tachyon/tachyon-core-version").ok())
            .map(|s| s.trim().trim_start_matches(['v', 'V']).to_string())
            .filter(|s| !s.is_empty() && s != "unknown" && s != "not installed")
            .or_else(|| {
                state
                    .live
                    .try_read()
                    .ok()
                    .map(|l| {
                        l.core_version
                            .trim()
                            .trim_start_matches(['v', 'V'])
                            .to_string()
                    })
                    .filter(|s| !s.is_empty() && s != "unknown" && s != "not installed")
            })
            .unwrap_or_else(|| crate::store::TACHYON_VERSION.to_string());

    comps.push(SnapshotComponent {
        id: "tachyon-core".to_string(),
        name: "Tachyon Core".to_string(),
        version: core_ver,
    });

    if fptn_enabled {
        let fptn_ver = std::fs::read_to_string("/etc/tachyon/fptn-version")
            .ok()
            .map(|s| s.trim().trim_start_matches(['v', 'V']).to_string())
            .filter(|s| !s.is_empty() && s != "unknown" && s != "not installed")
            .unwrap_or_else(|| "active".to_string());
        comps.push(SnapshotComponent {
            id: "fptn".to_string(),
            name: "FPTN".to_string(),
            version: fptn_ver,
        });
    }

    if ts_enabled {
        let ts_ver = std::fs::read_to_string("/etc/tachyon/tailscale-version")
            .ok()
            .map(|s| s.trim().trim_start_matches(['v', 'V']).to_string())
            .filter(|s| !s.is_empty() && s != "unknown" && s != "not installed")
            .unwrap_or_else(|| "active".to_string());
        comps.push(SnapshotComponent {
            id: "tailscale".to_string(),
            name: "Tailscale".to_string(),
            version: ts_ver,
        });
    }

    comps
}

pub async fn build_active_profile(
    state: &AppState,
    config_sections: &Map<String, Value>,
    name: &str,
    scope: &str,
) -> TachyonProfileV1 {
    let now = unix_now_secs();
    let stamp = unix_secs_to_stamp(now);
    let (store_data, fptn_enabled, ts_enabled) = {
        let store = state.data.read().await;
        let fptn_enabled = store
            .sections
            .iter()
            .any(|section| section.enabled && section.connection_type == "fptn")
            || store
                .outbound_sources
                .iter()
                .any(|source| source.enabled && source.source_type == "fptn");
        let ts_enabled = crate::net_stack::is_tailscale_enabled(&store);
        let store_data = if scope == "routes" {
            filter_routes_only_store(&store)
        } else {
            store.clone()
        };
        (store_data, fptn_enabled, ts_enabled)
    };
    let components = collect_active_components(state, fptn_enabled, ts_enabled);
    let (sec_map, certs) = if scope == "routes" {
        (
            filter_routes_only_sections(config_sections),
            BTreeMap::new(),
        )
    } else {
        (config_sections.clone(), collect_certs(state))
    };
    let (counts, section_names) = compute_counts(&store_data, &sec_map, certs.len());
    TachyonProfileV1 {
        format: PROFILE_FORMAT.to_string(),
        engine: PROFILE_ENGINE.to_string(),
        version: crate::store::TACHYON_VERSION.to_string(),
        scope: scope.to_string(),
        name: if name.trim().is_empty() {
            crypto_gen::generate_hex(4)
        } else {
            name.trim().to_string()
        },
        stamp,
        created_at: now,
        counts,
        section_names,
        components,
        store_data,
        config_sections: sec_map,
        certs,
    }
}

fn resolve_snapshot_path(dir: &Path, file_arg: &str) -> Option<PathBuf> {
    let clean = sanitize_snapshot_filename(file_arg)?;
    let direct = dir.join(&clean);
    if direct.is_file() {
        return Some(direct);
    }
    let with_profile_ext = dir.join(format!("{clean}.tachyon-profile.json"));
    if with_profile_ext.is_file() {
        return Some(with_profile_ext);
    }
    let with_json_ext = dir.join(format!("{clean}.json"));
    if with_json_ext.is_file() {
        return Some(with_json_ext);
    }
    None
}

fn parse_profile_value(
    val: Value,
    fallback_name: &str,
    fallback_ts: i64,
) -> anyhow::Result<TachyonProfileV1> {
    let unwrapped = if let Some(inner) = val.get("profile").filter(|v| v.is_object()) {
        inner.clone()
    } else {
        val
    };

    let Some(obj) = unwrapped.as_object() else {
        anyhow::bail!("Snapshot payload must be a JSON object");
    };

    if obj.get("format").and_then(Value::as_str) == Some(PROFILE_FORMAT) {
        if obj.contains_key("store_data") || obj.contains_key("config_sections") {
            let mut prof: TachyonProfileV1 = serde_json::from_value(unwrapped)?;
            if prof.created_at <= 0 {
                prof.created_at = fallback_ts;
            }
            if prof.stamp.is_empty() {
                prof.stamp = unix_secs_to_stamp(prof.created_at);
            }
            if prof.name.trim().is_empty() {
                prof.name = fallback_name.to_string();
            }
            if prof.store_data.sections.is_empty() && !prof.config_sections.is_empty() {
                prof.store_data
                    .import_from_json_sections(&prof.config_sections);
            }
            let (counts, names) =
                compute_counts(&prof.store_data, &prof.config_sections, prof.certs.len());
            prof.counts = counts;
            if prof.section_names.is_empty() {
                prof.section_names = names;
            }
            return Ok(prof);
        }
        if let Some(cfg_text) = obj.get("config_text").and_then(Value::as_str) {
            let sections = crate::store::parse_uci_text_to_json_sections(cfg_text);
            let mut store_data = RouterStoreData::default();
            store_data.import_from_json_sections(&sections);
            let created_at = obj
                .get("created_at")
                .and_then(Value::as_i64)
                .unwrap_or(fallback_ts);
            let stamp = obj
                .get("stamp")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .map(ToString::to_string)
                .unwrap_or_else(|| unix_secs_to_stamp(created_at));
            let name = obj
                .get("name")
                .and_then(Value::as_str)
                .filter(|s| !s.trim().is_empty())
                .unwrap_or(fallback_name)
                .to_string();
            let (counts, section_names) = compute_counts(&store_data, &sections, 0);
            return Ok(TachyonProfileV1 {
                format: PROFILE_FORMAT.to_string(),
                engine: PROFILE_ENGINE.to_string(),
                version: crate::store::TACHYON_VERSION.to_string(),
                scope: "full".to_string(),
                name,
                stamp,
                created_at,
                counts,
                section_names,
                components: Vec::new(),
                store_data,
                config_sections: sections,
                certs: BTreeMap::new(),
            });
        }
    }

    // Legacy raw `config_sections` map or `{"sections": {...}}` export
    let sections_map = obj
        .get("sections")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_else(|| obj.clone());
    let has_uci_entries = sections_map
        .values()
        .any(|v| v.as_object().and_then(|o| o.get(".type")).is_some());
    if has_uci_entries {
        let mut store_data = RouterStoreData::default();
        store_data.import_from_json_sections(&sections_map);
        let (counts, section_names) = compute_counts(&store_data, &sections_map, 0);
        return Ok(TachyonProfileV1 {
            format: PROFILE_FORMAT.to_string(),
            engine: PROFILE_ENGINE.to_string(),
            version: crate::store::TACHYON_VERSION.to_string(),
            scope: "full".to_string(),
            name: fallback_name.to_string(),
            stamp: unix_secs_to_stamp(fallback_ts),
            created_at: fallback_ts,
            counts,
            section_names,
            components: Vec::new(),
            store_data,
            config_sections: sections_map,
            certs: BTreeMap::new(),
        });
    }

    // Raw `RouterStoreData` JSON
    if obj.contains_key("settings") && obj.contains_key("outbound_sources") {
        let store_data: RouterStoreData = serde_json::from_value(unwrapped)?;
        let (counts, section_names) = compute_counts(&store_data, &Map::new(), 0);
        return Ok(TachyonProfileV1 {
            format: PROFILE_FORMAT.to_string(),
            engine: PROFILE_ENGINE.to_string(),
            version: crate::store::TACHYON_VERSION.to_string(),
            scope: "full".to_string(),
            name: fallback_name.to_string(),
            stamp: unix_secs_to_stamp(fallback_ts),
            created_at: fallback_ts,
            counts,
            section_names,
            components: Vec::new(),
            store_data,
            config_sections: Map::new(),
            certs: BTreeMap::new(),
        });
    }

    anyhow::bail!("Unrecognized snapshot profile format")
}

fn load_snapshot_profile_from_disk(path: &Path) -> anyhow::Result<TachyonProfileV1> {
    let raw = std::fs::read_to_string(path)?;
    let meta_ts = std::fs::metadata(path)
        .ok()
        .and_then(|m| m.modified().ok())
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs() as i64)
        .unwrap_or_else(unix_now_secs);
    let stem = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("snapshot")
        .trim_end_matches(".tachyon-profile.json")
        .trim_end_matches(".json");
    let val: Value = serde_json::from_str(&raw)?;
    parse_profile_value(val, stem, meta_ts)
}

/// Metadata-only view used by snapshot listings and retention.
/// The potentially large store/config/certificate payloads are skipped by Serde.
#[derive(Deserialize)]
struct SnapshotProfileHeader {
    #[serde(default)]
    format: Option<String>,
    #[serde(default = "default_engine")]
    engine: String,
    #[serde(default = "default_version")]
    version: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    stamp: String,
    #[serde(default)]
    created_at: i64,
    #[serde(default)]
    counts: Option<SnapshotCounts>,
    #[serde(default)]
    components: Vec<SnapshotComponent>,
    #[serde(default)]
    store_data: Option<serde::de::IgnoredAny>,
    #[serde(default)]
    config_sections: Option<serde::de::IgnoredAny>,
}

enum SnapshotProfileHeaderEnvelope {
    Wrapped { profile: SnapshotProfileHeader },
    Direct(SnapshotProfileHeader),
}

// Keep this envelope deserializer streaming. Serde's #[serde(untagged)] derive
// first buffers the whole value in ContentVisitor, which defeats IgnoredAny for
// large store/config payloads. Wrapped profiles are parsed with the normal
// struct deserializer; direct profiles collect only their small metadata fields.
impl<'de> Deserialize<'de> for SnapshotProfileHeaderEnvelope {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        struct EnvelopeVisitor;

        impl<'de> serde::de::Visitor<'de> for EnvelopeVisitor {
            type Value = SnapshotProfileHeaderEnvelope;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("a direct snapshot header or a wrapped profile")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: serde::de::MapAccess<'de>,
            {
                let mut direct_fields = Map::new();
                let mut duplicate_direct_field: Option<String> = None;
                let mut saw_profile = false;
                let mut wrapped_profile: Option<SnapshotProfileHeader> = None;

                while let Some(key) = map.next_key::<String>()? {
                    match key.as_str() {
                        "profile" => {
                            if saw_profile {
                                let _: Option<SnapshotProfileHeader> = map.next_value()?;
                                return Err(<M::Error as serde::de::Error>::duplicate_field(
                                    "profile",
                                ));
                            }
                            saw_profile = true;
                            wrapped_profile = map.next_value::<Option<SnapshotProfileHeader>>()?;
                        }
                        "store_data" | "config_sections" => {
                            if direct_fields.contains_key(&key) {
                                duplicate_direct_field.get_or_insert_with(|| key.clone());
                            }
                            let present =
                                map.next_value::<Option<serde::de::IgnoredAny>>()?.is_some();
                            direct_fields.insert(
                                key,
                                if present {
                                    Value::Bool(true)
                                } else {
                                    Value::Null
                                },
                            );
                        }
                        "format" | "engine" | "version" | "name" | "stamp" | "created_at"
                        | "counts" | "components" => {
                            if direct_fields.contains_key(&key) {
                                duplicate_direct_field.get_or_insert_with(|| key.clone());
                            }
                            direct_fields.insert(key, map.next_value::<Value>()?);
                        }
                        _ => {
                            let _: serde::de::IgnoredAny = map.next_value()?;
                        }
                    }
                }

                if let Some(profile) = wrapped_profile {
                    return Ok(SnapshotProfileHeaderEnvelope::Wrapped { profile });
                }

                if let Some(field) = duplicate_direct_field {
                    return Err(<M::Error as serde::de::Error>::custom(format!(
                        "duplicate field `{field}`"
                    )));
                }

                let direct = serde_json::from_value(Value::Object(direct_fields))
                    .map_err(<M::Error as serde::de::Error>::custom)?;
                Ok(SnapshotProfileHeaderEnvelope::Direct(direct))
            }
        }

        serde::Deserializer::deserialize_map(deserializer, EnvelopeVisitor)
    }
}

struct SnapshotListMetadata {
    engine: String,
    version: String,
    name: String,
    stamp: String,
    created_at: i64,
    counts: SnapshotCounts,
    components: Vec<SnapshotComponent>,
}

fn load_snapshot_list_metadata(path: &Path) -> anyhow::Result<SnapshotListMetadata> {
    let fallback_ts = std::fs::metadata(path)
        .ok()
        .and_then(|meta| meta.modified().ok())
        .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|duration| duration.as_secs() as i64)
        .unwrap_or_else(unix_now_secs);
    let fallback_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("snapshot")
        .trim_end_matches(".tachyon-profile.json")
        .trim_end_matches(".json");

    let header_file = std::fs::File::open(path)?;
    let header = match serde_json::from_reader::<_, SnapshotProfileHeaderEnvelope>(BufReader::new(
        header_file,
    ))? {
        SnapshotProfileHeaderEnvelope::Wrapped { profile } => profile,
        SnapshotProfileHeaderEnvelope::Direct(profile) => profile,
    };

    // Current native profiles carry all list metadata and at least one payload field.
    // For legacy/config_text profiles or incomplete headers, retain the full compatibility parser.
    if header.format.as_deref() == Some(PROFILE_FORMAT)
        && (header.store_data.is_some() || header.config_sections.is_some())
        && let Some(counts) = header.counts
    {
        let created_at = if header.created_at > 0 {
            header.created_at
        } else {
            fallback_ts
        };
        let name = if header.name.trim().is_empty() {
            fallback_name.to_string()
        } else {
            header.name
        };
        let stamp = if header.stamp.trim().is_empty() {
            unix_secs_to_stamp(created_at)
        } else {
            header.stamp
        };

        return Ok(SnapshotListMetadata {
            engine: header.engine,
            version: header.version,
            name,
            stamp,
            created_at,
            counts,
            components: header.components,
        });
    }

    let legacy_file = std::fs::File::open(path)?;
    let value: Value = serde_json::from_reader(BufReader::new(legacy_file))?;
    let profile = parse_profile_value(value, fallback_name, fallback_ts)?;
    Ok(SnapshotListMetadata {
        engine: profile.engine,
        version: profile.version,
        name: profile.name,
        stamp: profile.stamp,
        created_at: profile.created_at,
        counts: profile.counts,
        components: profile.components,
    })
}

fn prune_excess_snapshots(dir: &Path, max_keep: usize) {
    let keep = max_keep.max(1);
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut items: Vec<(i64, String, PathBuf)> = Vec::new();
    for entry in entries.flatten() {
        let p = entry.path();
        if !p.is_file() {
            continue;
        }
        let Some(fname) = p.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if !fname.ends_with(".json") {
            continue;
        }
        let mtime = entry
            .metadata()
            .ok()
            .and_then(|m| m.modified().ok())
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        let created = load_snapshot_list_metadata(&p)
            .map(|meta| meta.created_at)
            .unwrap_or(mtime);
        items.push((created, fname.to_string(), p));
    }
    items.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| b.1.cmp(&a.1)));
    for (_, _, old_path) in items.into_iter().skip(keep) {
        let _ = std::fs::remove_file(old_path);
    }
}

pub async fn snapshot_save(
    state: &AppState,
    config_sections: &Map<String, Value>,
    raw_name: &str,
) -> Value {
    let dir = snapshots_dir(state);
    if let Err(e) = std::fs::create_dir_all(&dir) {
        return json!({
            "success": false,
            "message": format!("Не удалось создать каталог снапшотов: {e}")
        });
    }

    let max_keep = {
        let d = state.data.read().await;
        if d.settings.snapshot_max_count > 0 {
            d.settings.snapshot_max_count as usize
        } else {
            DEFAULT_MAX_SNAPSHOTS
        }
    };

    let display_name = if raw_name.trim().is_empty() {
        crypto_gen::generate_hex(4)
    } else {
        raw_name.trim().to_string()
    };
    let prof = build_active_profile(state, config_sections, &display_name, "full").await;
    let slug = sanitize_slug(&display_name);
    let mut filename = format!("{}_{}.tachyon-profile.json", prof.stamp, slug);
    if dir.join(&filename).exists() {
        filename = format!(
            "{}_{}_{}.tachyon-profile.json",
            prof.stamp,
            slug,
            unix_now_secs() % 1000
        );
    }
    let path = dir.join(&filename);
    let raw = match serde_json::to_string_pretty(&prof) {
        Ok(s) => s,
        Err(e) => {
            return json!({
                "success": false,
                "message": format!("Ошибка сериализации снапшота: {e}")
            });
        }
    };
    if let Err(e) = crypto_gen::write_file_if_changed(&path, raw.as_bytes()) {
        return json!({
            "success": false,
            "message": format!("Ошибка записи снапшота: {e}")
        });
    }

    prune_excess_snapshots(&dir, max_keep);

    json!({
        "success": true,
        "file": filename,
        "id": filename,
        "name": prof.name,
        "stamp": prof.stamp,
        "size": raw.len(),
        "created_at": prof.created_at,
        "timestamp": prof.created_at,
        "counts": prof.counts,
        "components": prof.components
    })
}

pub fn snapshot_list(state: &AppState) -> Value {
    let dir = snapshots_dir(state);
    let mut rows: Vec<(i64, String, Value)> = Vec::new();
    if let Ok(entries) = std::fs::read_dir(&dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let Some(fname) = path.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            if !fname.ends_with(".json") {
                continue;
            }
            let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
            if let Ok(meta) = load_snapshot_list_metadata(&path) {
                let components = if meta.components.is_empty() {
                    vec![SnapshotComponent {
                        id: "tachyon".to_string(),
                        name: "Tachyon".to_string(),
                        version: meta.version.clone(),
                    }]
                } else {
                    meta.components
                };
                rows.push((
                    meta.created_at,
                    fname.to_string(),
                    json!({
                        "file": fname,
                        "id": fname,
                        "name": meta.name,
                        "stamp": meta.stamp,
                        "size": size,
                        "created_at": meta.created_at,
                        "timestamp": meta.created_at,
                        "engine": meta.engine,
                        "version": meta.version,
                        "counts": meta.counts,
                        "components": components
                    }),
                ));
            }
        }
    }
    rows.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| b.1.cmp(&a.1)));
    let snapshots: Vec<Value> = rows.into_iter().map(|(_, _, v)| v).collect();
    json!({
        "success": true,
        "snapshots": snapshots
    })
}

pub fn snapshot_delete(state: &AppState, file_arg: &str) -> Value {
    let dir = snapshots_dir(state);
    let Some(path) = resolve_snapshot_path(&dir, file_arg) else {
        return json!({
            "success": false,
            "message": "Снапшот не найден"
        });
    };
    match std::fs::remove_file(&path) {
        Ok(()) => json!({
            "success": true,
            "file": file_arg
        }),
        Err(e) => json!({
            "success": false,
            "message": format!("Не удалось удалить снапшот: {e}")
        }),
    }
}

fn is_secret_key(key: &str) -> bool {
    let k = key.to_ascii_lowercase();
    matches!(
        k.as_str(),
        "password"
            | "admin_pass_hash"
            | "admin_pass_salt"
            | "ai_doctor_api_key"
            | "private_key"
            | "wg_private_key"
            | "preshared_key"
            | "wg_preshared_key"
            | "awg_preshared_key"
            | "awg_header_protection_key"
            | "header_protection_key"
            | "csqtt_vk_cookie"
            | "openconnect_cookie"
            | "mtproto_secret"
            | "reality_short_id"
            | "reality_private_key"
            | "bot_token"
            | "ai_api_key"
            | "clash_api_secret"
            | "agent_api_token"
            | "uuid"
            | "secret"
            | "auth_str"
            | "obfs_password"
            | "ssh_private_key"
            | "tailscale_auth_key"
    ) || k.ends_with("_secret")
        || k.ends_with("_token")
        || k.ends_with("_password")
        || k.ends_with("_private_key")
        || k.ends_with("_api_key")
        || k.ends_with("_preshared_key")
}

fn mask_secrets_value(val: &Value) -> Value {
    match val {
        Value::Object(map) => {
            let mut out = Map::new();
            for (k, v) in map {
                if k == "certs" {
                    if let Some(cm) = v.as_object() {
                        let mut masked_certs = Map::new();
                        for ck in cm.keys() {
                            masked_certs.insert(ck.clone(), Value::String("***".to_string()));
                        }
                        out.insert(k.clone(), Value::Object(masked_certs));
                    }
                    continue;
                }
                if is_secret_key(k) {
                    if let Some(s) = v.as_str() {
                        if s.is_empty() {
                            out.insert(k.clone(), Value::String(String::new()));
                        } else {
                            out.insert(k.clone(), Value::String("***".to_string()));
                        }
                    } else {
                        out.insert(k.clone(), Value::String("***".to_string()));
                    }
                } else {
                    out.insert(k.clone(), mask_secrets_value(v));
                }
            }
            Value::Object(out)
        }
        Value::Array(arr) => Value::Array(arr.iter().map(mask_secrets_value).collect()),
        other => other.clone(),
    }
}

fn build_line_diff(old_text: &str, new_text: &str) -> (usize, usize, String) {
    let old_lines: Vec<&str> = old_text.lines().collect();
    let new_lines: Vec<&str> = new_text.lines().collect();
    if old_lines == new_lines {
        return (0, 0, String::new());
    }

    // Bounded Myers/LCS window when <= 800 lines per side; linear fallback for huge configs.
    let n = old_lines.len();
    let m = new_lines.len();
    let mut ops: Vec<(char, &str)> = Vec::new();

    if n.saturating_mul(m) <= 640_000 {
        let stride = m + 1;
        let mut dp = vec![0u16; (n + 1) * stride];
        for i in (0..n).rev() {
            for j in (0..m).rev() {
                dp[i * stride + j] = if old_lines[i] == new_lines[j] {
                    dp[(i + 1) * stride + j + 1].saturating_add(1)
                } else {
                    dp[(i + 1) * stride + j].max(dp[i * stride + j + 1])
                };
            }
        }
        let (mut i, mut j) = (0usize, 0usize);
        while i < n && j < m {
            if old_lines[i] == new_lines[j] {
                ops.push((' ', old_lines[i]));
                i += 1;
                j += 1;
            } else if dp[(i + 1) * stride + j] >= dp[i * stride + j + 1] {
                ops.push(('-', old_lines[i]));
                i += 1;
            } else {
                ops.push(('+', new_lines[j]));
                j += 1;
            }
        }
        while i < n {
            ops.push(('-', old_lines[i]));
            i += 1;
        }
        while j < m {
            ops.push(('+', new_lines[j]));
            j += 1;
        }
    } else {
        let max_len = n.max(m);
        for idx in 0..max_len {
            match (old_lines.get(idx), new_lines.get(idx)) {
                (Some(a), Some(b)) if a == b => ops.push((' ', a)),
                (Some(a), Some(b)) => {
                    ops.push(('-', a));
                    ops.push(('+', b));
                }
                (Some(a), None) => ops.push(('-', a)),
                (None, Some(b)) => ops.push(('+', b)),
                (None, None) => {}
            }
        }
    }

    let mut added = 0usize;
    let mut removed = 0usize;
    let changed_idx: Vec<bool> = ops
        .iter()
        .map(|(tag, _)| {
            if *tag == '+' {
                added += 1;
                true
            } else if *tag == '-' {
                removed += 1;
                true
            } else {
                false
            }
        })
        .collect();

    let mut out = String::from("--- snapshot\n+++ active\n");
    let context = 2usize;
    let mut last_printed: Option<usize> = None;
    for (idx, (tag, line)) in ops.iter().enumerate() {
        let near_change = (idx.saturating_sub(context)..=(idx + context).min(ops.len() - 1))
            .any(|k| changed_idx[k]);
        if !near_change {
            continue;
        }
        if let Some(prev) = last_printed
            && idx > prev + 1
        {
            out.push_str("@@ ... @@\n");
        }
        out.push(*tag);
        out.push(' ');
        out.push_str(line);
        out.push('\n');
        last_printed = Some(idx);
        if out.len() > 64_000 {
            out.push_str("... (diff truncated)\n");
            break;
        }
    }
    (added, removed, out)
}

pub async fn snapshot_diff(
    state: &AppState,
    current_sections: &Map<String, Value>,
    file_arg: &str,
) -> Value {
    let dir = snapshots_dir(state);
    let Some(path) = resolve_snapshot_path(&dir, file_arg) else {
        return json!({
            "success": false,
            "message": "Снапшот не найден"
        });
    };
    let snap_prof = match load_snapshot_profile_from_disk(&path) {
        Ok(p) => p,
        Err(e) => {
            return json!({
                "success": false,
                "message": format!("Не удалось прочитать снапшот: {e}")
            });
        }
    };
    let active_prof = build_active_profile(state, current_sections, "active", "full").await;

    let snap_cmp = mask_secrets_value(&json!({
        "store_data": snap_prof.store_data,
        "config_sections": snap_prof.config_sections,
    }));
    let active_cmp = mask_secrets_value(&json!({
        "store_data": active_prof.store_data,
        "config_sections": active_prof.config_sections,
    }));

    let snap_str = serde_json::to_string_pretty(&snap_cmp).unwrap_or_default();
    let active_str = serde_json::to_string_pretty(&active_cmp).unwrap_or_default();
    let (added_count, removed_count, diff) = build_line_diff(&snap_str, &active_str);
    let has_changes = added_count > 0 || removed_count > 0;

    json!({
        "success": true,
        "file": file_arg,
        "name": snap_prof.name,
        "has_changes": has_changes,
        "added_count": added_count,
        "removed_count": removed_count,
        "diff": diff
    })
}

pub async fn snapshot_restore(
    state: &std::sync::Arc<AppState>,
    file_arg: &str,
) -> anyhow::Result<TachyonProfileV1> {
    let dir = snapshots_dir(state);
    let path = resolve_snapshot_path(&dir, file_arg)
        .ok_or_else(|| anyhow::anyhow!("Снапшот '{file_arg}' не найден"))?;
    // Capture the optimistic precondition before reading the replacement profile.
    let base_revision = state.data.revision();
    let mut prof = load_snapshot_profile_from_disk(&path)?;
    if prof.store_data.sections.is_empty() && !prof.config_sections.is_empty() {
        prof.store_data
            .import_from_json_sections(&prof.config_sections);
    }
    // Keep UCI edits from interleaving between the extension-field capture and commit.
    let uci_guard = crate::ubus_bridge::lock_uci_transaction().await;
    let sections = crate::ubus_bridge::capture_json_sections_seed_uci_locked(state)
        .await
        .with_sections(prof.config_sections.clone());
    transaction::commit_transaction_replacement_with_mirror_seed(
        state,
        prof.store_data.clone(),
        base_revision,
        "snapshot",
        sections,
    )
    .await?;
    crate::ubus_bridge::sync_app_state_to_json_and_cache_uci_locked(state).await;
    drop(uci_guard);
    restore_certs(state, &prof.certs);
    Ok(prof)
}

/// Escape non-ASCII chars as `\uXXXX` so UTF-8 byte offsets and JS UTF-16 `.length` match 1:1
/// during `read-chunk:<offset>:<step>` streaming in `settings.ts`.
fn to_ascii_safe_json(val: &Value) -> String {
    let raw = serde_json::to_string_pretty(val).unwrap_or_else(|_| "{}".to_string());
    if raw.is_ascii() {
        return raw;
    }
    let mut out = String::with_capacity(raw.len() + 64);
    for ch in raw.chars() {
        if ch.is_ascii() {
            out.push(ch);
        } else {
            let mut utf16 = [0u16; 2];
            for unit in ch.encode_utf16(&mut utf16) {
                out.push_str(&format!("\\u{unit:04x}"));
            }
        }
    }
    out
}

fn cache_export_json(ascii_json: &str) {
    if cfg!(target_os = "linux") {
        let ui_dir = crate::store::runtime_state_dir().join("ui-state");
        let _ = std::fs::create_dir_all(&ui_dir);
        let _ = crypto_gen::write_file_if_changed(
            ui_dir.join("snapshot-export.json"),
            ascii_json.as_bytes(),
        );
        let _ = crypto_gen::write_file_if_changed(
            Path::new("/tmp/tachyon-snapshot-export.json"),
            ascii_json.as_bytes(),
        );
    } else if let Ok(mut guard) = export_buffer().lock() {
        *guard = ascii_json.to_string();
        guard.shrink_to_fit();
    }
}

pub fn encode_transfer_code(prof: &TachyonProfileV1) -> anyhow::Result<String> {
    let scope = if prof.scope == "full" {
        "full"
    } else {
        "routes"
    };
    let compact_bytes = serde_json::to_vec(prof)?;
    let mut hasher = Sha256::new();
    hasher.update(&compact_bytes);
    let full_hex = crypto_gen::bytes_to_hex(&hasher.finalize());
    let short_hash = &full_hex[..8];
    let encoded = B64_URL.encode(&compact_bytes);
    Ok(format!("tachyon://rs2/{scope}/{short_hash}/{encoded}"))
}

pub fn decode_transfer_payload(raw_input: &str) -> anyhow::Result<TachyonProfileV1> {
    let mut text = raw_input.trim().to_string();
    if text.starts_with('{')
        && let Ok(val) = serde_json::from_str::<Value>(&text)
    {
        if let Some(code_str) = val
            .get("code")
            .or_else(|| val.get("transfer_code"))
            .and_then(Value::as_str)
            .filter(|s| !s.trim().is_empty())
        {
            text = code_str.trim().to_string();
        } else {
            return parse_profile_value(val, "transfer", unix_now_secs());
        }
    }

    if let Some(rest) = text.strip_prefix("tachyon://rs2/") {
        let mut parts = rest.splitn(3, '/');
        let scope = parts
            .next()
            .filter(|s| *s == "routes" || *s == "full")
            .ok_or_else(|| anyhow::anyhow!("Некорректный тип кода переноса"))?;
        let expected_hash = parts
            .next()
            .filter(|h| h.len() == 8)
            .ok_or_else(|| anyhow::anyhow!("Отсутствует контрольная сумма кода"))?;
        let b64_payload = parts
            .next()
            .filter(|b| !b.is_empty())
            .ok_or_else(|| anyhow::anyhow!("Пустое тело кода переноса"))?;
        let bytes = B64_URL
            .decode(b64_payload.trim())
            .or_else(|_| B64_STD.decode(b64_payload.trim()))
            .map_err(|_| anyhow::anyhow!("Повреждённые данные Base64 в коде переноса"))?;
        if bytes.len() > MAX_IMPORT_BYTES {
            anyhow::bail!("Превышен допустимый размер кода переноса (4 МБ)");
        }
        let mut hasher = Sha256::new();
        hasher.update(&bytes);
        let actual_hex = crypto_gen::bytes_to_hex(&hasher.finalize());
        if !actual_hex[..8].eq_ignore_ascii_case(expected_hash) {
            anyhow::bail!("Контрольная сумма SHA-256 кода переноса не совпадает");
        }
        let val: Value = serde_json::from_slice(&bytes)?;
        let mut prof = parse_profile_value(val, "transfer", unix_now_secs())?;
        prof.scope = scope.to_string();
        return Ok(prof);
    }

    if let Some(rest) = text.strip_prefix("tachyon://cfg1/") {
        let payload_part = rest.rsplit('/').next().unwrap_or(rest).trim();
        if let Ok(bytes) = B64_URL
            .decode(payload_part)
            .or_else(|_| B64_STD.decode(payload_part))
        {
            if let Ok(val) = serde_json::from_slice::<Value>(&bytes) {
                return parse_profile_value(val, "transfer-cfg1", unix_now_secs());
            }
            // Also support gzip-compressed payload in legacy `tachyon://cfg1/` links via `gzip -dc`
            if let Ok(mut child) = std::process::Command::new("gzip")
                .arg("-dc")
                .stdin(std::process::Stdio::piped())
                .stdout(std::process::Stdio::piped())
                .stderr(std::process::Stdio::null())
                .spawn()
            {
                if let Some(mut sin) = child.stdin.take() {
                    use std::io::Write;
                    let _ = sin.write_all(&bytes);
                }
                if let Ok(out) = child.wait_with_output()
                    && out.status.success()
                    && out.stdout.len() <= MAX_IMPORT_BYTES
                    && let Ok(val) = serde_json::from_slice::<Value>(&out.stdout)
                {
                    return parse_profile_value(val, "transfer-cfg1", unix_now_secs());
                }
            }
        }
        anyhow::bail!(
            "Устаревший формат кода tachyon://cfg1; сгенерируйте новый код tachyon://rs2"
        );
    }

    anyhow::bail!("Неверный формат кода переноса (ожидается tachyon://rs2/...)")
}

pub async fn snapshot_export(
    state: &AppState,
    current_sections: &Map<String, Value>,
    arg: Option<&str>,
) -> Value {
    let raw_arg = arg.unwrap_or("").trim();

    if let Some(rest) = raw_arg.strip_prefix("read-chunk:") {
        let mut parts = rest.split(':');
        let offset = parts
            .next()
            .and_then(|s| s.parse::<usize>().ok())
            .unwrap_or(0);
        let step = parts
            .next()
            .and_then(|s| s.parse::<usize>().ok())
            .unwrap_or(32_768)
            .clamp(512, 65_536);

        if let Ok(mut guard) = export_buffer().lock()
            && !guard.is_empty()
        {
            if offset >= guard.len() {
                guard.clear();
                guard.shrink_to_fit();
                return json!({
                    "success": true,
                    "chunk": "",
                    "eof": true
                });
            }
            let mut end = (offset + step).min(guard.len());
            while end < guard.len() && !guard.is_char_boundary(end) {
                end += 1;
            }
            let piece = guard[offset..end].to_string();
            let eof = end >= guard.len();
            if eof {
                guard.clear();
                guard.shrink_to_fit();
            }
            return json!({
                "success": true,
                "chunk": piece,
                "eof": eof
            });
        }

        let buf = std::fs::read_to_string("/tmp/tachyon-snapshot-export.json").unwrap_or_default();
        if offset >= buf.len() {
            return json!({
                "success": true,
                "chunk": "",
                "eof": true
            });
        }
        let mut end = (offset + step).min(buf.len());
        while end < buf.len() && !buf.is_char_boundary(end) {
            end += 1;
        }
        let piece = &buf[offset..end];
        let eof = end >= buf.len();
        return json!({
            "success": true,
            "chunk": piece,
            "eof": eof
        });
    }

    if let Some(scope) = raw_arg.strip_prefix("code:") {
        let clean_scope = if scope == "full" { "full" } else { "routes" };
        let prof = build_active_profile(state, current_sections, "transfer", clean_scope).await;
        match encode_transfer_code(&prof) {
            Ok(code) => {
                let fallback_doc = json!({
                    "format": PROFILE_FORMAT,
                    "scope": clean_scope,
                    "code": code,
                    "transfer_code": code,
                    "counts": prof.counts,
                    "section_names": prof.section_names,
                });
                cache_export_json(&to_ascii_safe_json(&fallback_doc));
                if code.len() > 48_000 {
                    return json!({
                        "success": true,
                        "chunked_export": true,
                        "scope": clean_scope,
                        "counts": prof.counts,
                        "section_names": prof.section_names
                    });
                }
                return json!({
                    "success": true,
                    "scope": clean_scope,
                    "code": code,
                    "counts": prof.counts,
                    "section_names": prof.section_names
                });
            }
            Err(e) => {
                return json!({
                    "success": false,
                    "message": format!("Не удалось сформировать код переноса: {e}")
                });
            }
        }
    }

    let prof = if raw_arg.is_empty() || raw_arg == "current" {
        build_active_profile(state, current_sections, "export", "full").await
    } else {
        let dir = snapshots_dir(state);
        match resolve_snapshot_path(&dir, raw_arg)
            .ok_or_else(|| anyhow::anyhow!("Снапшот не найден"))
            .and_then(|p| load_snapshot_profile_from_disk(&p))
        {
            Ok(p) => p,
            Err(e) => {
                return json!({
                    "success": false,
                    "message": format!("{e}")
                });
            }
        }
    };

    let prof_val = serde_json::to_value(&prof).unwrap_or_else(|_| json!({}));
    let ascii_json = to_ascii_safe_json(&prof_val);
    cache_export_json(&ascii_json);

    if ascii_json.len() > 48_000 {
        json!({
            "success": true,
            "chunked_export": true,
            "path": "/tmp/tachyon-snapshot-export.json"
        })
    } else {
        json!({
            "success": true,
            "profile": prof_val,
            "path": "/tmp/tachyon-snapshot-export.json"
        })
    }
}

fn is_allowed_snapshot_import_path(path: &Path) -> bool {
    if path
        .components()
        .any(|c| matches!(c, std::path::Component::ParentDir))
    {
        return false;
    }
    let rt_dir = crate::store::runtime_state_dir();
    let allowed = path == Path::new("/tmp/tachyon-snapshot-import.json")
        || path.starts_with("/tmp/tachyon-snapshots")
        || path.starts_with("/var/run/tachyon")
        || path.starts_with(&rt_dir)
        || path.starts_with("/etc/tachyon/snapshots");
    #[cfg(test)]
    {
        if allowed {
            return true;
        }
        let tmp_dir = std::env::temp_dir();
        path.starts_with(&tmp_dir)
            && path
                .file_name()
                .and_then(|s| s.to_str())
                .is_some_and(|n| n.starts_with("tachyon"))
    }
    #[cfg(not(test))]
    {
        allowed
    }
}

fn looks_like_import_file_path(trimmed: &str) -> bool {
    trimmed.starts_with('/')
        || trimmed.starts_with("./")
        || trimmed.starts_with("../")
        || trimmed.contains('\\')
        || (!trimmed.starts_with('{')
            && !trimmed.contains("://")
            && (trimmed.ends_with(".json")
                || trimmed.ends_with(".tar.gz")
                || trimmed.ends_with(".tgz")))
}

fn read_import_tar_gz_json(path: &Path) -> anyhow::Result<String> {
    let list_out = std::process::Command::new("tar")
        .arg("-tzf")
        .arg(path)
        .output()
        .map_err(|e| anyhow::anyhow!("Не удалось запустить tar для чтения архива: {e}"))?;
    anyhow::ensure!(
        list_out.status.success(),
        "Повреждённый .tar.gz архив снапшота"
    );
    let listing = String::from_utf8_lossy(&list_out.stdout);
    let target_entry = listing
        .lines()
        .map(str::trim)
        .find(|entry| {
            !entry.is_empty()
                && !entry.contains("..")
                && !entry.starts_with('/')
                && entry.ends_with(".json")
        })
        .ok_or_else(|| anyhow::anyhow!("В архиве .tar.gz не найден JSON-файл снапшота"))?;

    let extract_out = std::process::Command::new("tar")
        .arg("-xzOf")
        .arg(path)
        .arg(target_entry)
        .output()
        .map_err(|e| anyhow::anyhow!("Не удалось извлечь JSON из архива: {e}"))?;
    anyhow::ensure!(
        extract_out.status.success(),
        "Ошибка извлечения JSON из архива .tar.gz"
    );
    if extract_out.stdout.len() > MAX_IMPORT_BYTES {
        anyhow::bail!("Распакованный снапшот превышает максимальный размер 4 МБ");
    }
    Ok(String::from_utf8(extract_out.stdout)?)
}

fn read_import_target_text(target: &str) -> anyhow::Result<String> {
    let trimmed = target.trim();
    if trimmed.is_empty() || trimmed == "/tmp/tachyon-snapshot-import.json" {
        if let Ok(guard) = import_buffer().lock()
            && !guard.is_empty()
        {
            return Ok(String::from_utf8(guard.clone())?);
        }
        let content = std::fs::read_to_string("/tmp/tachyon-snapshot-import.json")?;
        if content.len() > MAX_IMPORT_BYTES {
            anyhow::bail!("Превышен лимит импорта (4 МБ)");
        }
        return Ok(content);
    }
    if looks_like_import_file_path(trimmed) {
        let p = Path::new(trimmed);
        if !is_allowed_snapshot_import_path(p) {
            anyhow::bail!("Недопустимый путь для импорта снапшота");
        }
        if !p.is_file() {
            anyhow::bail!("Файл снапшота не найден");
        }
        let meta = std::fs::metadata(p)?;
        if meta.len() as usize > MAX_IMPORT_BYTES {
            anyhow::bail!("Файл превышает максимальный размер 4 МБ");
        }
        let lower = trimmed.to_ascii_lowercase();
        if lower.ends_with(".tar.gz") || lower.ends_with(".tgz") {
            return read_import_tar_gz_json(p);
        }
        return Ok(std::fs::read_to_string(p)?);
    }
    Ok(trimmed.to_string())
}

fn merge_vec_by_id<T, F>(dest: &mut Vec<T>, incoming: Vec<T>, id_fn: F)
where
    F: Fn(&T) -> &str,
{
    for item in incoming {
        let id = id_fn(&item);
        if let Some(existing) = dest.iter_mut().find(|x| id_fn(x) == id) {
            *existing = item;
        } else {
            dest.push(item);
        }
    }
}

fn apply_profile_to_state_data(
    current_store: &RouterStoreData,
    current_sections: &Map<String, Value>,
    incoming: &TachyonProfileV1,
    mode: &str,
) -> (RouterStoreData, Map<String, Value>) {
    let is_merge = mode == "merge";
    let is_full = incoming.scope == "full";

    if !is_merge && is_full {
        let mut next_store = incoming.store_data.clone();
        if next_store.sections.is_empty() && !incoming.config_sections.is_empty() {
            next_store.import_from_json_sections(&incoming.config_sections);
        }
        let existing_opt = if incoming.config_sections.is_empty() {
            None
        } else {
            Some(Value::Object(incoming.config_sections.clone()))
        };
        let next_sections =
            match crate::store::sync_store_to_json_sections(&next_store, existing_opt.as_ref()) {
                Value::Object(map) => map,
                _ => incoming.config_sections.clone(),
            };
        return (next_store, next_sections);
    }

    if !is_merge {
        // Replace routes only, keep global settings / parental / telegram
        let mut next_store = current_store.clone();
        next_store.sections = incoming.store_data.sections.clone();
        next_store.outbound_sources = incoming.store_data.outbound_sources.clone();
        next_store.outbound_groups = incoming.store_data.outbound_groups.clone();
        next_store.balancers = incoming.store_data.balancers.clone();
        next_store.conditions = incoming.store_data.conditions.clone();
        next_store.servers = incoming.store_data.servers.clone();

        let mut next_sections = Map::new();
        for (k, v) in current_sections {
            let stype = v
                .as_object()
                .and_then(|o| o.get(".type"))
                .and_then(Value::as_str)
                .unwrap_or("");
            if !matches!(
                stype,
                "section"
                    | "outbound_source"
                    | "outbound_group"
                    | "balancer"
                    | "condition"
                    | "server"
            ) {
                next_sections.insert(k.clone(), v.clone());
            }
        }
        for (k, v) in &incoming.config_sections {
            next_sections.insert(k.clone(), v.clone());
        }
        return (next_store, next_sections);
    }

    // Merge mode
    let mut next_store = if is_full {
        let mut base = incoming.store_data.clone();
        base.sections = current_store.sections.clone();
        base.outbound_sources = current_store.outbound_sources.clone();
        base.outbound_groups = current_store.outbound_groups.clone();
        base.balancers = current_store.balancers.clone();
        base.conditions = current_store.conditions.clone();
        base.servers = current_store.servers.clone();
        base
    } else {
        current_store.clone()
    };

    merge_vec_by_id(
        &mut next_store.sections,
        incoming.store_data.sections.clone(),
        |s| &s.id,
    );
    merge_vec_by_id(
        &mut next_store.outbound_sources,
        incoming.store_data.outbound_sources.clone(),
        |s| &s.id,
    );
    merge_vec_by_id(
        &mut next_store.outbound_groups,
        incoming.store_data.outbound_groups.clone(),
        |g| &g.id,
    );
    merge_vec_by_id(
        &mut next_store.balancers,
        incoming.store_data.balancers.clone(),
        |b| &b.id,
    );
    merge_vec_by_id(
        &mut next_store.conditions,
        incoming.store_data.conditions.clone(),
        |c| &c.id,
    );
    #[cfg(feature = "server-inbounds")]
    merge_vec_by_id(
        &mut next_store.servers,
        incoming.store_data.servers.clone(),
        |s| &s.id,
    );
    #[cfg(not(feature = "server-inbounds"))]
    merge_vec_by_id(
        &mut next_store.servers,
        incoming.store_data.servers.clone(),
        |s| s.get("id").and_then(Value::as_str).unwrap_or(""),
    );

    let mut next_sections = current_sections.clone();
    for (k, v) in &incoming.config_sections {
        if !is_full && k == "settings" {
            continue;
        }
        next_sections.insert(k.clone(), v.clone());
    }
    (next_store, next_sections)
}

async fn commit_profile_import(
    state: &std::sync::Arc<AppState>,
    current_store: RouterStoreData,
    current_sections: MirrorSectionsSeed,
    profile: &TachyonProfileV1,
    mode: &str,
) -> anyhow::Result<()> {
    let (mut next_store, next_sections) =
        apply_profile_to_state_data(&current_store, &current_sections, profile, mode);
    next_store.base_revision = current_store.base_revision;
    let new_sections = current_sections.with_sections(next_sections);
    transaction::commit_transaction_with_source_and_mirror_seed(
        state,
        next_store,
        "import",
        new_sections,
    )
    .await?;
    Ok(())
}

pub enum ImportOutcome {
    ResponseOnly(Value),
    AppliedState { response: Value },
}

async fn offload_import_blocking<T, F>(f: F) -> anyhow::Result<T>
where
    T: Send + 'static,
    F: FnOnce() -> anyhow::Result<T> + Send + 'static,
{
    match tokio::time::timeout(
        std::time::Duration::from_secs(15),
        tokio::task::spawn_blocking(f),
    )
    .await
    {
        Ok(Ok(res)) => res,
        Ok(Err(join_err)) => Err(anyhow::anyhow!(
            "Фоновая задача импорта прервана: {join_err}"
        )),
        Err(_) => Err(anyhow::anyhow!(
            "Превышен таймаут распаковки/чтения архива снапшота (15s)"
        )),
    }
}

pub async fn snapshot_import(
    state: &std::sync::Arc<AppState>,
    current_sections: Option<MirrorSectionsSeed>,
    arg: Option<&str>,
) -> ImportOutcome {
    let raw_arg = arg.unwrap_or("/tmp/tachyon-snapshot-import.json").trim();

    if raw_arg == "chunk-init" {
        if let Ok(mut guard) = import_buffer().lock() {
            guard.clear();
            guard.shrink_to_fit();
        }
        if cfg!(target_os = "linux") {
            let _ = crypto_gen::write_bytes_with_mode_if_changed(
                Path::new("/tmp/tachyon-snapshot-import.json"),
                b"",
                0o600,
            );
        }
        return ImportOutcome::ResponseOnly(json!({ "success": true }));
    }

    if let Some(b64_chunk) = raw_arg.strip_prefix("chunk-append:") {
        let decoded = match B64_STD
            .decode(b64_chunk.trim())
            .or_else(|_| B64_URL.decode(b64_chunk.trim()))
        {
            Ok(b) => b,
            Err(e) => {
                return ImportOutcome::ResponseOnly(json!({
                    "success": false,
                    "message": format!("Некорректный Base64-фрагмент: {e}")
                }));
            }
        };
        let mut total_len = 0usize;
        if let Ok(mut guard) = import_buffer().lock() {
            if guard.len().saturating_add(decoded.len()) > MAX_IMPORT_BYTES {
                return ImportOutcome::ResponseOnly(json!({
                    "success": false,
                    "message": "Превышен максимальный размер импортируемого профиля (4 МБ)"
                }));
            }
            guard.extend_from_slice(&decoded);
            total_len = guard.len();
            if cfg!(target_os = "linux") {
                let _ = crypto_gen::write_bytes_with_mode_if_changed(
                    Path::new("/tmp/tachyon-snapshot-import.json"),
                    &guard,
                    0o600,
                );
            }
        }
        return ImportOutcome::ResponseOnly(json!({
            "success": true,
            "bytes": total_len
        }));
    }

    if let Some(target) = raw_arg.strip_prefix("code-inspect:") {
        let target_owned = target.to_string();
        let res = offload_import_blocking(move || {
            let txt = read_import_target_text(&target_owned)?;
            decode_transfer_payload(&txt)
        })
        .await;
        return match res {
            Ok(prof) => ImportOutcome::ResponseOnly(json!({
                "success": true,
                "scope": prof.scope,
                "engine": prof.engine,
                "version": prof.version,
                "counts": prof.counts,
                "section_names": prof.section_names
            })),
            Err(e) => ImportOutcome::ResponseOnly(json!({
                "success": false,
                "message": format!("{e}")
            })),
        };
    }

    if let Some(rest) = raw_arg.strip_prefix("code-apply:") {
        let (mode, target) = if let Some(t) = rest.strip_prefix("merge:") {
            ("merge", t)
        } else if let Some(t) = rest.strip_prefix("replace:") {
            ("replace", t)
        } else {
            ("replace", rest)
        };
        let target_owned = target.to_string();
        let prof = match offload_import_blocking(move || {
            let txt = read_import_target_text(&target_owned)?;
            decode_transfer_payload(&txt)
        })
        .await
        {
            Ok(p) => p,
            Err(e) => {
                return ImportOutcome::ResponseOnly(json!({
                    "success": false,
                    "message": format!("{e}")
                }));
            }
        };

        // Keep the UCI gate from the paired Store/mirror capture through commit.
        // This lets a concurrent UCI apply run against the imported revision rather
        // than failing midway with a stale candidate or splitting Store and mirror state.
        let uci_guard = crate::ubus_bridge::lock_uci_transaction().await;
        let (current_store, captured_sections) =
            crate::ubus_bridge::capture_store_and_seed_uci_locked(state, false).await;
        let current_sections = current_sections.unwrap_or(captured_sections);
        // Save automatic pre-transfer snapshot first.
        let _ = snapshot_save(state, &current_sections, "pre-transfer").await;

        if let Ok(mut guard) = import_buffer().lock() {
            guard.clear();
            guard.shrink_to_fit();
        }

        if let Err(e) =
            commit_profile_import(state, current_store, current_sections, &prof, mode).await
        {
            return ImportOutcome::ResponseOnly(json!({
                "success": false,
                "message": format!("Не удалось применить конфигурацию: {e}")
            }));
        }

        crate::ubus_bridge::sync_app_state_to_json_and_cache_uci_locked(state).await;
        drop(uci_guard);
        restore_certs(state, &prof.certs);
        return ImportOutcome::AppliedState {
            response: json!({
                "success": true,
                "mode": mode,
                "scope": prof.scope,
                "counts": prof.counts
            }),
        };
    }

    // Profile JSON import into the snapshots list (used by "Import Profile" button in settings.ts)
    let raw_arg_owned = raw_arg.to_string();
    let raw_text =
        match offload_import_blocking(move || read_import_target_text(&raw_arg_owned)).await {
            Ok(t) => t,
            Err(e) => {
                return ImportOutcome::ResponseOnly(json!({
                    "success": false,
                    "message": format!("Не удалось прочитать профиль: {e}")
                }));
            }
        };
    if let Ok(mut guard) = import_buffer().lock() {
        guard.clear();
        guard.shrink_to_fit();
    }

    let parsed_val: Value = match serde_json::from_str(&raw_text) {
        Ok(v) => v,
        Err(e) => {
            return ImportOutcome::ResponseOnly(json!({
                "success": false,
                "message": format!("Некорректный JSON профиля: {e}")
            }));
        }
    };

    let mut prof = match parse_profile_value(parsed_val, "imported", unix_now_secs()) {
        Ok(p) => p,
        Err(e) => {
            return ImportOutcome::ResponseOnly(json!({
                "success": false,
                "message": format!("{e}")
            }));
        }
    };

    let dir = snapshots_dir(state);
    if let Err(e) = std::fs::create_dir_all(&dir) {
        return ImportOutcome::ResponseOnly(json!({
            "success": false,
            "message": format!("Ошибка создания каталога снапшотов: {e}")
        }));
    }
    let now = unix_now_secs();
    if prof.created_at <= 0 {
        prof.created_at = now;
    }
    if prof.stamp.is_empty() {
        prof.stamp = unix_secs_to_stamp(prof.created_at);
    }
    let slug = sanitize_slug(&prof.name);
    let mut filename = format!("{}_{}.tachyon-profile.json", prof.stamp, slug);
    if dir.join(&filename).exists() {
        filename = format!(
            "{}_{}_{}.tachyon-profile.json",
            prof.stamp,
            slug,
            now % 1000
        );
    }
    let serialized = match serde_json::to_string_pretty(&prof) {
        Ok(s) => s,
        Err(e) => {
            return ImportOutcome::ResponseOnly(json!({
                "success": false,
                "message": format!("{e}")
            }));
        }
    };
    if let Err(e) = crypto_gen::write_file_if_changed(dir.join(&filename), serialized.as_bytes()) {
        return ImportOutcome::ResponseOnly(json!({
            "success": false,
            "message": format!("Ошибка сохранения импортированного профиля: {e}")
        }));
    }
    let max_keep = {
        let d = state.data.read().await;
        if d.settings.snapshot_max_count > 0 {
            d.settings.snapshot_max_count as usize
        } else {
            DEFAULT_MAX_SNAPSHOTS
        }
    };
    prune_excess_snapshots(&dir, max_keep);

    ImportOutcome::ResponseOnly(json!({
        "success": true,
        "file": filename,
        "name": prof.name,
        "stamp": prof.stamp,
        "size": serialized.len(),
        "counts": prof.counts
    }))
}

pub async fn reset_settings_to_defaults(state: &std::sync::Arc<AppState>) -> anyhow::Result<Value> {
    let uci_guard = crate::ubus_bridge::lock_uci_transaction().await;
    let base_revision = state.data.revision();
    let current_sections = crate::ubus_bridge::capture_json_sections_seed_uci_locked(state).await;
    let backup = snapshot_save(state, &current_sections, "pre-reset").await;
    let backup_file = backup
        .get("file")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();

    let default_store = RouterStoreData::factory_defaults();
    let default_sections = current_sections.with_sections(Map::new());
    transaction::commit_transaction_replacement_with_mirror_seed(
        state,
        default_store,
        base_revision,
        "reset",
        default_sections,
    )
    .await?;
    crate::ubus_bridge::sync_app_state_to_json_and_cache_uci_locked(state).await;
    drop(uci_guard);

    let resp = json!({
        "success": true,
        "backup_file": backup_file,
        "message": "Настройки сброшены к заводским значениям"
    });
    Ok(resp)
}

// ---------------------------------------------------------------------------
// Streaming Binary Self-Version Backup & Rollback (`tachyon` & `tachyon-core`)
// ---------------------------------------------------------------------------

pub fn normalize_backup_component(component: &str) -> Option<&'static str> {
    match component.trim() {
        "tachyon" => Some("tachyon"),
        "tachyon-core" | "sing_box" | "sing-box" | "sing-box-lx" | "sing-box-extended" => {
            Some("tachyon-core")
        }
        _ => None,
    }
}

pub fn resolve_tachyon_daemon_bin_path() -> PathBuf {
    if let Ok(exe) = std::env::current_exe()
        && exe.is_file()
    {
        return exe;
    }
    let default_bin = PathBuf::from("/usr/bin/tachyon");
    if default_bin.is_file() {
        return default_bin;
    }
    PathBuf::from("/tmp/tachyon-rs/tachyon")
}

pub(crate) fn sha256_file_streaming(path: &Path) -> anyhow::Result<(String, u64)> {
    let mut file = std::fs::File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 65_536];
    let mut total = 0u64;
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
        total += n as u64;
    }
    Ok((crypto_gen::bytes_to_hex(&hasher.finalize()), total))
}

pub(crate) fn binary_matches(
    path: &Path,
    expected_sha: &str,
    expected_size: u64,
) -> anyhow::Result<bool> {
    let (actual_sha, actual_size) = sha256_file_streaming(path)?;
    Ok(actual_size == expected_size && actual_sha == expected_sha)
}

pub(crate) fn stream_copy_executable(
    src: &Path,
    dst: &Path,
    expected_sha: &str,
    expected_size: u64,
) -> anyhow::Result<()> {
    let mut reader = std::fs::File::open(src)?;
    crate::platform::write_file_durable_with(dst, |writer| {
        let mut hasher = Sha256::new();
        let mut buf = [0u8; 65_536];
        let mut total = 0u64;
        loop {
            let n = reader.read(&mut buf)?;
            if n == 0 {
                break;
            }
            writer.write_all(&buf[..n])?;
            hasher.update(&buf[..n]);
            total += n as u64;
        }
        // Validate the bytes actually staged, not just an earlier read of src.
        if total != expected_size || crypto_gen::bytes_to_hex(&hasher.finalize()) != expected_sha {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "binary changed during copy",
            ));
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            writer.set_permissions(std::fs::Permissions::from_mode(0o755))?;
        }
        Ok(())
    })?;
    Ok(())
}

pub fn read_backup_meta(data_dir: &Path, component: &str) -> Option<BinaryBackupMeta> {
    let norm = normalize_backup_component(component)?;
    let comp_dir = backups_dir(data_dir).join(norm);
    let bin_path = comp_dir.join("binary");
    let meta_path = comp_dir.join("meta.json");
    if !bin_path.is_file() || !meta_path.is_file() {
        return None;
    }
    let raw = std::fs::read_to_string(&meta_path).ok()?;
    let meta: BinaryBackupMeta = serde_json::from_str(&raw).ok()?;
    if meta.version.trim().is_empty() {
        return None;
    }
    Some(meta)
}

pub fn backup_binary(
    data_dir: &Path,
    component: &str,
    src_bin_path: &Path,
    version: &str,
) -> anyhow::Result<BinaryBackupMeta> {
    let norm = normalize_backup_component(component).ok_or_else(|| {
        anyhow::anyhow!("Компонент '{component}' не поддерживает резервное копирование бинарника")
    })?;
    if !src_bin_path.is_file() {
        anyhow::bail!("Бинарный файл '{}' не найден", src_bin_path.display());
    }
    let (sha256, size) = sha256_file_streaming(src_bin_path)?;
    let comp_dir = backups_dir(data_dir).join(norm);
    std::fs::create_dir_all(&comp_dir)?;
    let dst_bin = comp_dir.join("binary");
    let meta_path = comp_dir.join("meta.json");

    // Metadata alone cannot prove that a previously saved binary is intact.
    let existing_matches = read_backup_meta(data_dir, norm)
        .is_some_and(|m| m.sha256 == sha256 && m.size == size)
        && binary_matches(&dst_bin, &sha256, size).unwrap_or(false);

    if !existing_matches {
        stream_copy_executable(src_bin_path, &dst_bin, &sha256, size)?;
    }

    let meta = BinaryBackupMeta {
        component: norm.to_string(),
        version: if version.trim().is_empty() {
            "unknown".to_string()
        } else {
            version.trim().to_string()
        },
        sha256,
        size,
        backed_up_at: unix_now_secs(),
    };
    crypto_gen::write_json_if_changed(&meta_path, &serde_json::to_value(&meta)?)?;
    Ok(meta)
}

pub fn rollback_binary(
    data_dir: &Path,
    component: &str,
    target_bin_path: &Path,
) -> anyhow::Result<BinaryBackupMeta> {
    let norm = normalize_backup_component(component)
        .ok_or_else(|| anyhow::anyhow!("Компонент '{component}' не поддерживает откат версии"))?;
    let meta = read_backup_meta(data_dir, norm)
        .ok_or_else(|| anyhow::anyhow!("Резервная копия для '{norm}' не найдена"))?;
    rollback_binary_from_meta(data_dir, norm, target_bin_path, &meta)?;
    Ok(meta)
}

/// Restore only the binary matching the supplied backup identity. Automatic
/// rollback passes the receipt captured before this update, not mutable metadata.
pub(crate) fn rollback_binary_from_meta(
    data_dir: &Path,
    component: &str,
    target_bin_path: &Path,
    meta: &BinaryBackupMeta,
) -> anyhow::Result<()> {
    let norm = normalize_backup_component(component)
        .ok_or_else(|| anyhow::anyhow!("Компонент '{component}' не поддерживает откат версии"))?;
    let src_bin = backups_dir(data_dir).join(norm).join("binary");
    if !binary_matches(&src_bin, &meta.sha256, meta.size)? {
        anyhow::bail!("Контрольная сумма резервной копии '{norm}' повреждена");
    }
    stream_copy_executable(&src_bin, target_bin_path, &meta.sha256, meta.size)
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TransferTicketSub {
    pub name: String,
    pub url: String,
    #[serde(default)]
    pub interval_min: u64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TransferTicketDns {
    #[serde(default)]
    pub upstream: String,
    #[serde(default)]
    pub fakeip: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TransferTicketRouterLan {
    #[serde(default)]
    pub ip: String,
    #[serde(default)]
    pub port: u16,
    #[serde(default)]
    pub ssid: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ClientTransferTicket {
    pub v: u8,
    pub source: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub subscriptions: Vec<TransferTicketSub>,
    #[serde(default)]
    pub nodes: Vec<String>,
    #[serde(default)]
    pub trs_lists: Vec<String>,
    #[serde(default)]
    pub custom_domains: Vec<String>,
    #[serde(default)]
    pub bypass_domains: Vec<String>,
    #[serde(default)]
    pub dns: TransferTicketDns,
    #[serde(default)]
    pub router_lan: TransferTicketRouterLan,
}

fn parse_sub_interval_mins(raw: &str) -> u64 {
    let s = raw.trim().to_ascii_lowercase();
    if let Some(h) = s.strip_suffix('h') {
        return h.trim().parse::<u64>().unwrap_or(6).saturating_mul(60);
    }
    if let Some(m) = s.strip_suffix('m') {
        return m.trim().parse::<u64>().unwrap_or(360);
    }
    360
}

pub fn encode_client_transfer_ticket(ticket: &ClientTransferTicket) -> anyhow::Result<String> {
    let bytes = serde_json::to_vec(ticket)?;
    Ok(format!("tachyon://ticket/{}", B64_URL.encode(bytes)))
}

pub fn decode_client_transfer_ticket(raw: &str) -> anyhow::Result<ClientTransferTicket> {
    let trimmed = raw.trim();
    let payload_bytes = if let Some(b64) = trimmed.strip_prefix("tachyon://ticket/") {
        let token = b64.split(['#', '?']).next().unwrap_or(b64).trim();
        B64_URL
            .decode(token)
            .or_else(|_| B64_STD.decode(token))
            .map_err(|_| anyhow::anyhow!("Некорректный Base64 в билете переноса"))?
    } else if trimmed.starts_with('{') {
        trimmed.as_bytes().to_vec()
    } else {
        anyhow::bail!("Ожидается код формата tachyon://ticket/...");
    };
    if payload_bytes.len() > MAX_IMPORT_BYTES {
        anyhow::bail!("Превышен допустимый размер билета переноса");
    }
    let ticket: ClientTransferTicket = serde_json::from_slice(&payload_bytes)?;
    if ticket.v != 1 {
        anyhow::bail!("Неподдерживаемая версия билета переноса: {}", ticket.v);
    }
    Ok(ticket)
}

pub async fn build_client_transfer_ticket(state: &AppState) -> Value {
    // Capture only ticket inputs. Cloning RouterStoreData here also copies cached
    // subscription nodes, parental state, Telegram credentials and device metadata
    // that are not part of the transfer payload.
    let (
        sources,
        sections,
        conditions,
        tg_router_name,
        server_subscription_title,
        dns_upstream,
        fakeip,
        listen_port,
    ) = {
        let store = state.data.read().await;
        let sources = store
            .outbound_sources
            .iter()
            .filter(|source| source.enabled)
            .map(|source| {
                let subscription = (source.source_type == "subscription").then(|| {
                    (
                        source.name.clone(),
                        parse_sub_interval_mins(&source.subscription_update_interval),
                        source.subscription_urls.clone(),
                    )
                });
                (subscription, source.proxy_links.clone())
            })
            .collect::<Vec<_>>();
        let sections = store
            .sections
            .iter()
            .map(|section| {
                (
                    section.action == "bypass" || section.action == "direct",
                    section.community_lists.clone(),
                    section.domains.clone(),
                    section.user_domains.clone(),
                    section.condition_refs.clone(),
                )
            })
            .collect::<Vec<_>>();
        let conditions = store
            .conditions
            .iter()
            .filter(|condition| condition.enabled)
            .map(|condition| {
                (
                    condition.id.clone(),
                    condition.remote_domain_lists.clone(),
                    condition.community_lists.clone(),
                    condition.domains.clone(),
                    condition.user_domains.clone(),
                )
            })
            .collect::<Vec<_>>();
        (
            sources,
            sections,
            conditions,
            store.preserved_telegram_router_name(),
            store.settings.server_subscription_title.trim().to_string(),
            store
                .settings
                .dns_servers
                .first()
                .cloned()
                .unwrap_or_default(),
            store.settings.fakeip_enabled,
            store.settings.listen_port,
        )
    };

    let mut subscriptions = Vec::new();
    let mut nodes = Vec::new();
    for (subscription, proxy_links) in sources {
        if let Some((name, interval_min, urls)) = subscription {
            for raw_url in &urls {
                let url = raw_url.split(" | ").next().unwrap_or(raw_url).trim();
                if url.starts_with("http://") || url.starts_with("https://") {
                    subscriptions.push(TransferTicketSub {
                        name: name.clone(),
                        url: url.to_string(),
                        interval_min,
                    });
                }
            }
        }
        for link in &proxy_links {
            let trimmed = link.trim();
            if !trimmed.is_empty() {
                nodes.push(trimmed.to_string());
            }
        }
    }

    let mut trs_lists = Vec::new();
    let mut trs_seen = HashSet::new();
    let mut custom_domains = Vec::new();
    let mut custom_seen = HashSet::new();
    let mut bypass_domains = Vec::new();
    let mut bypass_seen = HashSet::new();

    let mut bypass_cond_ids = HashSet::new();
    for (is_bypass, community_lists, domains, user_domains, condition_refs) in &sections {
        for list_id in community_lists {
            let clean = list_id
                .trim()
                .trim_end_matches(".trs")
                .trim_end_matches(".srs");
            let name = clean.rsplit('/').next().unwrap_or(clean).trim().to_string();
            if !name.is_empty() && trs_seen.insert(name.clone()) {
                trs_lists.push(name);
            }
        }
        for domain in domains.iter().chain(user_domains.iter()) {
            let clean = domain.trim().to_string();
            if clean.is_empty() {
                continue;
            }
            if *is_bypass {
                if bypass_seen.insert(clean.clone()) {
                    bypass_domains.push(clean);
                }
            } else if custom_seen.insert(clean.clone()) {
                custom_domains.push(clean);
            }
        }
        if *is_bypass {
            bypass_cond_ids.extend(condition_refs.iter().map(String::as_str));
        }
    }

    for (condition_id, remote_lists, community_lists, domains, user_domains) in &conditions {
        let is_bypass = bypass_cond_ids.contains(condition_id.as_str());
        for list_id in remote_lists.iter().chain(community_lists.iter()) {
            let clean = list_id
                .trim()
                .trim_end_matches(".trs")
                .trim_end_matches(".srs");
            let name = clean.rsplit('/').next().unwrap_or(clean).trim().to_string();
            if !name.is_empty() && trs_seen.insert(name.clone()) {
                trs_lists.push(name);
            }
        }
        for domain in domains.iter().chain(user_domains.iter()) {
            let clean = domain.trim().to_string();
            if clean.is_empty() {
                continue;
            }
            if is_bypass {
                if bypass_seen.insert(clean.clone()) {
                    bypass_domains.push(clean);
                }
            } else if custom_seen.insert(clean.clone()) {
                custom_domains.push(clean);
            }
        }
    }

    let (lan_ip, _) = crate::sys_info::detect_router_ips();
    let router_name = if !tg_router_name.is_empty() {
        tg_router_name
    } else if !server_subscription_title.is_empty() {
        server_subscription_title
    } else {
        "Tachyon Router".to_string()
    };

    let ticket = ClientTransferTicket {
        v: 1,
        source: "router".to_string(),
        name: router_name,
        subscriptions,
        nodes,
        trs_lists,
        custom_domains,
        bypass_domains,
        dns: TransferTicketDns {
            upstream: dns_upstream,
            fakeip,
        },
        router_lan: TransferTicketRouterLan {
            ip: lan_ip,
            port: listen_port,
            ssid: String::new(),
        },
    };

    match encode_client_transfer_ticket(&ticket) {
        Ok(uri) => json!({
            "success": true,
            "ticket": uri,
            "payload": ticket,
            "counts": {
                "subscriptions": ticket.subscriptions.len(),
                "nodes": ticket.nodes.len(),
                "trs_lists": ticket.trs_lists.len(),
                "custom_domains": ticket.custom_domains.len(),
                "bypass_domains": ticket.bypass_domains.len(),
            }
        }),
        Err(e) => json!({
            "success": false,
            "error": e.to_string(),
        }),
    }
}

pub async fn import_client_transfer_ticket(
    state: &std::sync::Arc<AppState>,
    raw_ticket: &str,
) -> ImportOutcome {
    let ticket = match decode_client_transfer_ticket(raw_ticket) {
        Ok(t) => t,
        Err(e) => {
            return ImportOutcome::ResponseOnly(json!({
                "success": false,
                "error": e.to_string(),
            }));
        }
    };

    let uci_guard = crate::ubus_bridge::lock_uci_transaction().await;
    let (mut next_store, mirror_seed) =
        crate::ubus_bridge::capture_store_and_seed_uci_locked(state, false).await;
    let mut added_subs = 0usize;
    let mut added_nodes = 0usize;

    for (i, sub) in ticket.subscriptions.iter().enumerate() {
        let url = sub.url.trim();
        if url.is_empty() {
            continue;
        }
        let exists = next_store.outbound_sources.iter().any(|s| {
            s.subscription_urls
                .iter()
                .any(|u| u.split(" | ").next().unwrap_or(u).trim() == url)
        });
        if !exists {
            let id = format!(
                "ticket_sub_{}_{}",
                unix_now_secs(),
                i + next_store.outbound_sources.len()
            );
            let interval = if sub.interval_min >= 60 {
                format!("{}h", (sub.interval_min / 60).max(1))
            } else {
                format!("{}m", sub.interval_min.max(15))
            };
            let name = if sub.name.trim().is_empty() {
                format!("Ticket Sub {}", i + 1)
            } else {
                sub.name.trim().to_string()
            };
            next_store
                .outbound_sources
                .push(crate::store::OutboundSource {
                    id,
                    enabled: true,
                    name,
                    source_type: "subscription".to_string(),
                    subscription_urls: vec![url.to_string()],
                    subscription_update_enabled: true,
                    subscription_update_interval: interval,
                    auto_user_agent: true,
                    auto_hwid: true,
                    ..Default::default()
                });
            added_subs += 1;
        }
    }

    if !ticket.nodes.is_empty() {
        let links_src_id = "ticket_imported_links".to_string();
        if let Some(existing) = next_store
            .outbound_sources
            .iter_mut()
            .find(|s| s.id == links_src_id)
        {
            for link in &ticket.nodes {
                let clean = link.trim();
                if !clean.is_empty() && !existing.proxy_links.iter().any(|p| p.trim() == clean) {
                    existing.proxy_links.push(clean.to_string());
                    added_nodes += 1;
                }
            }
        } else {
            let clean_links: Vec<String> = ticket
                .nodes
                .iter()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
            added_nodes = clean_links.len();
            if !clean_links.is_empty() {
                next_store
                    .outbound_sources
                    .push(crate::store::OutboundSource {
                        id: links_src_id,
                        enabled: true,
                        name: "Импорт из билета".to_string(),
                        source_type: "proxy_links".to_string(),
                        proxy_links: clean_links,
                        ..Default::default()
                    });
            }
        }
    }

    if !ticket.dns.upstream.trim().is_empty() {
        let up = ticket.dns.upstream.trim().to_string();
        if !next_store.settings.dns_servers.contains(&up) {
            next_store.settings.dns_servers.insert(0, up);
        }
    }

    if let Err(e) = transaction::commit_transaction_with_source_and_mirror_seed(
        state,
        next_store,
        "ticket_import",
        mirror_seed,
    )
    .await
    {
        return ImportOutcome::ResponseOnly(json!({
            "success": false,
            "error": e.to_string(),
        }));
    }

    crate::ubus_bridge::sync_app_state_to_json_and_cache_uci_locked(state).await;
    drop(uci_guard);
    ImportOutcome::AppliedState {
        response: json!({
            "success": true,
            "added_subscriptions": added_subs,
            "added_nodes": added_nodes,
        }),
    }
}

#[cfg(test)]
mod snapshot_test_allocator {
    use std::alloc::{GlobalAlloc, Layout, System};
    use std::cell::Cell;
    use std::sync::atomic::{AtomicUsize, Ordering};

    thread_local! {
        static TRACK_ALLOCATIONS: Cell<bool> = const { Cell::new(false) };
    }

    static ALLOCATED_BYTES: AtomicUsize = AtomicUsize::new(0);

    pub struct CountingAllocator;

    // SAFETY: All allocation operations are forwarded unchanged to the system allocator.
    unsafe impl GlobalAlloc for CountingAllocator {
        unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
            // SAFETY: The caller provides a valid layout for a global allocation.
            let ptr = unsafe { System.alloc(layout) };
            if !ptr.is_null()
                && TRACK_ALLOCATIONS
                    .try_with(|tracking| tracking.get())
                    .unwrap_or(false)
            {
                ALLOCATED_BYTES.fetch_add(layout.size(), Ordering::Relaxed);
            }
            ptr
        }

        unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
            // SAFETY: The caller provides a valid layout for a zeroed global allocation.
            let ptr = unsafe { System.alloc_zeroed(layout) };
            if !ptr.is_null()
                && TRACK_ALLOCATIONS
                    .try_with(|tracking| tracking.get())
                    .unwrap_or(false)
            {
                ALLOCATED_BYTES.fetch_add(layout.size(), Ordering::Relaxed);
            }
            ptr
        }

        unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
            // SAFETY: The pointer and old layout are supplied by the global allocator contract.
            let new_ptr = unsafe { System.realloc(ptr, layout, new_size) };
            if !new_ptr.is_null()
                && TRACK_ALLOCATIONS
                    .try_with(|tracking| tracking.get())
                    .unwrap_or(false)
            {
                ALLOCATED_BYTES.fetch_add(new_size, Ordering::Relaxed);
            }
            new_ptr
        }

        unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
            // SAFETY: The pointer and layout are returned unchanged to the system allocator.
            unsafe { System.dealloc(ptr, layout) };
        }
    }

    #[global_allocator]
    static TEST_ALLOCATOR: CountingAllocator = CountingAllocator;

    struct TrackingGuard;

    impl Drop for TrackingGuard {
        fn drop(&mut self) {
            let _ = TRACK_ALLOCATIONS.try_with(|tracking| tracking.set(false));
        }
    }

    pub fn measure<T>(f: impl FnOnce() -> T) -> (T, usize) {
        TRACK_ALLOCATIONS.with(|tracking| tracking.set(false));
        ALLOCATED_BYTES.store(0, Ordering::Relaxed);
        TRACK_ALLOCATIONS.with(|tracking| tracking.set(true));
        let guard = TrackingGuard;
        let result = f();
        drop(guard);
        (result, ALLOCATED_BYTES.load(Ordering::Relaxed))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_test_state(dir: &Path) -> std::sync::Arc<AppState> {
        let _ = std::fs::create_dir_all(dir);
        let store_path = dir.join("tachyon.json");
        AppState::load_or_create(&store_path).expect("load test AppState")
    }

    #[test]
    fn test_snapshot_list_metadata_skips_payload_and_preserves_legacy_formats() {
        let tmp = std::env::temp_dir().join(format!(
            "tachyon_snapshot_header_test_{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).expect("mkdir");

        let large_store_payload = "x".repeat(4 * 1024 * 1024);
        let large_config_payload = "y".repeat(4 * 1024 * 1024);
        let native_profile = json!({
            "format": PROFILE_FORMAT,
            "engine": PROFILE_ENGINE,
            "version": "2.0.0",
            "scope": "full",
            "name": "Large profile",
            "stamp": "20261205-010203",
            "created_at": 1_798_000_000_i64,
            "counts": {
                "sections": 3,
                "servers": 1,
                "sources": 4,
                "balancers": 2,
                "conditions": 5,
                "files": 1
            },
            "components": [{
                "id": "tachyon",
                "name": "Tachyon",
                "version": "2.0.0"
            }],
            "store_data": { "large_unused_payload": large_store_payload },
            "config_sections": { "large_unused_payload": large_config_payload }
        });
        let direct_path = tmp.join("native.tachyon-profile.json");
        std::fs::write(
            &direct_path,
            serde_json::to_vec(&native_profile).expect("serialize native profile"),
        )
        .expect("write native profile");

        let (direct, direct_allocated_bytes) = snapshot_test_allocator::measure(|| {
            load_snapshot_list_metadata(&direct_path).expect("read native header")
        });
        assert!(
            direct_allocated_bytes < 512 * 1024,
            "direct metadata listing allocated {direct_allocated_bytes} bytes for two 4 MiB ignored payloads"
        );
        assert_eq!(direct.name, "Large profile");
        assert_eq!(direct.stamp, "20261205-010203");
        assert_eq!(direct.created_at, 1_798_000_000);
        assert_eq!(direct.counts.sections, 3);
        assert_eq!(direct.counts.files, 1);
        assert_eq!(direct.components.len(), 1);

        let wrapped_path = tmp.join("wrapped.json");
        std::fs::write(
            &wrapped_path,
            serde_json::to_vec(&json!({
                "created_at": "ignored outer wrapper metadata",
                "store_data": { "outer_unused_payload": "ignored by the envelope probe" },
                "profile": native_profile
            }))
            .expect("serialize wrapped profile"),
        )
        .expect("write wrapped profile");
        let (wrapped, wrapped_allocated_bytes) = snapshot_test_allocator::measure(|| {
            load_snapshot_list_metadata(&wrapped_path).expect("read wrapped header")
        });
        assert!(
            wrapped_allocated_bytes < 512 * 1024,
            "wrapped metadata listing allocated {wrapped_allocated_bytes} bytes for two 4 MiB ignored payloads"
        );
        assert_eq!(wrapped.name, "Large profile");
        assert_eq!(wrapped.counts.sections, 3);

        let legacy_path = tmp.join("legacy.json");
        std::fs::write(
            &legacy_path,
            serde_json::to_vec(&json!({
                "Main": {
                    ".type": "section",
                    ".name": "Main",
                    "name": "Legacy section"
                }
            }))
            .expect("serialize legacy profile"),
        )
        .expect("write legacy profile");
        let legacy = load_snapshot_list_metadata(&legacy_path).expect("read legacy profile");
        assert_eq!(legacy.name, "legacy");
        assert_eq!(legacy.counts.sections, 1);
        assert_eq!(legacy.version, crate::store::TACHYON_VERSION);

        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn test_snapshot_profile_header_envelope_rejects_duplicate_profile_keys() {
        let duplicate_objects = r#"{"profile":{"name":"first"},"profile":{"name":"second"}}"#;
        let null_then_object = r#"{"profile":null,"profile":{"name":"second"}}"#;
        let object_then_null = r#"{"profile":{"name":"first"},"profile":null}"#;

        for input in [duplicate_objects, null_then_object, object_then_null] {
            assert!(
                serde_json::from_str::<SnapshotProfileHeaderEnvelope>(input).is_err(),
                "duplicate profile key must be rejected: {input}"
            );
        }

        let single_wrapped = r#"{"name":"outer","profile":{"name":"inner"}}"#;
        match serde_json::from_str::<SnapshotProfileHeaderEnvelope>(single_wrapped)
            .expect("single wrapped profile")
        {
            SnapshotProfileHeaderEnvelope::Wrapped { profile } => {
                assert_eq!(profile.name, "inner");
            }
            SnapshotProfileHeaderEnvelope::Direct(_) => {
                panic!("single wrapped profile must retain wrapper precedence");
            }
        }
    }

    #[test]
    fn test_snapshot_list_metadata_matches_full_native_profile_counts() {
        let tmp = std::env::temp_dir().join(format!(
            "tachyon_snapshot_metadata_parity_{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).expect("mkdir");

        let mut store_data = RouterStoreData::empty_base();
        let section: crate::store::RoutingSection = serde_json::from_value(json!({
            "id": "main",
            "label": "Main"
        }))
        .expect("deserialize section");
        store_data.sections.push(section);
        let (counts, section_names) = compute_counts(&store_data, &Map::new(), 0);
        let profile = TachyonProfileV1 {
            format: PROFILE_FORMAT.to_string(),
            engine: PROFILE_ENGINE.to_string(),
            version: crate::store::TACHYON_VERSION.to_string(),
            scope: "full".to_string(),
            name: "Parity profile".to_string(),
            stamp: "20261205-020304".to_string(),
            created_at: 1_798_000_000,
            counts,
            section_names,
            components: Vec::new(),
            store_data,
            config_sections: Map::new(),
            certs: BTreeMap::new(),
        };

        let path = tmp.join("native.tachyon-profile.json");
        std::fs::write(
            &path,
            serde_json::to_vec(&profile).expect("serialize native profile"),
        )
        .expect("write native profile");

        let metadata = load_snapshot_list_metadata(&path).expect("read native metadata");
        let full = load_snapshot_profile_from_disk(&path).expect("read full native profile");
        assert_eq!(metadata.counts, full.counts);
        assert_eq!(metadata.name, full.name);
        assert_eq!(metadata.stamp, full.stamp);
        assert_eq!(metadata.created_at, full.created_at);

        let _ = std::fs::remove_dir_all(&tmp);
    }

    // Rejected profiles must not publish certificate changes.
    #[tokio::test]
    async fn test_rejected_snapshot_preserves_existing_certificates() {
        let tmp = std::env::temp_dir().join(format!(
            "tachyon_rejected_restore_{}_{}",
            std::process::id(),
            crate::crypto_gen::generate_hex(4)
        ));
        let state = make_test_state(&tmp);
        let before_store = std::fs::read(&state.path).expect("read original store");
        let cert_dir = certs_dir(&state);
        assert!(cert_dir.starts_with(&tmp));
        std::fs::create_dir_all(&cert_dir).unwrap();
        let existing = cert_dir.join("fixture.crt");
        let new_cert = cert_dir.join("new-fixture.pem");
        std::fs::write(&existing, b"original synthetic certificate").unwrap();

        let mut candidate = state.data.read().await.clone();
        let core_path = tmp.join("tachyon-core-config.json");
        candidate.settings.core_config_path = core_path.to_string_lossy().into_owned();
        candidate.settings.tun_inet4 = "172.19.0.1/30".into();
        candidate.settings.fakeip_inet4_range = "198.18.0.0/15".into();
        candidate.settings.tun_inet6 = "fdfe:dcba:9876::1/126".into();
        candidate.settings.fakeip_inet6_range = "fc00::/18".into();
        candidate.settings.disable_quic_mode = "banana".into();
        let profile = json!({
            "format": PROFILE_FORMAT,
            "store_data": candidate,
            "certs": {
                "fixture.crt": "replacement synthetic certificate",
                "new-fixture.pem": "new synthetic certificate"
            }
        });
        let snapshots = snapshots_dir(&state);
        std::fs::create_dir_all(&snapshots).unwrap();
        std::fs::write(
            snapshots.join("invalid.json"),
            serde_json::to_vec(&profile).unwrap(),
        )
        .unwrap();

        let result = snapshot_restore(&state, "invalid.json").await;
        let disk_unchanged = std::fs::read(&state.path).unwrap() == before_store;
        let live_mode = state.data.read().await.settings.disable_quic_mode.clone();
        let core_absent = !core_path.exists();
        let cert_unchanged = std::fs::read(&existing).unwrap() == b"original synthetic certificate";
        let new_absent = !new_cert.exists();
        eprintln!(
            "RESTORE_EVIDENCE rejected={} store_unchanged={} live_mode={} core_absent={} cert_unchanged={} new_absent={}",
            result.is_err(),
            disk_unchanged,
            live_mode,
            core_absent,
            cert_unchanged,
            new_absent
        );
        let _ = std::fs::remove_dir_all(&tmp);

        let error = match result {
            Err(error) => error,
            Ok(_) => panic!("invalid snapshot must be rejected"),
        };
        assert!(error.to_string().contains("disable_quic_mode"));
        assert!(disk_unchanged);
        assert_eq!(live_mode, "off");
        assert!(core_absent);
        assert!(cert_unchanged, "rejected snapshot overwrote certificate");
        assert!(new_absent, "rejected snapshot published a new certificate");
    }

    #[tokio::test]
    async fn test_snapshot_lifecycle_retention_diff_and_restore() {
        let _test_uci_guard = crate::ubus_bridge::test_uci_snapshot_lock().lock().await;
        let tmp = std::env::temp_dir().join(format!("tachyon_snap_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        let state = make_test_state(&tmp);

        {
            let mut d = state.data.write().await;
            d.settings.snapshot_max_count = 3;
            d.settings.dns_type = "doh".to_string();
            d.settings.clash_api_secret = "top-secret-token".to_string();
        }

        let mut sections = Map::new();
        sections.insert(
            "Main".to_string(),
            json!({ ".type": "section", ".name": "Main", "name": "Основной контур" }),
        );

        for idx in 1..=5 {
            let saved = snapshot_save(&state, &sections, &format!("snap-{idx}")).await;
            assert_eq!(saved.get("success").and_then(Value::as_bool), Some(true));
            let stamp = saved.get("stamp").and_then(Value::as_str).unwrap_or("");
            assert_eq!(stamp.len(), 15, "stamp must match YYYYMMDD-HHMMSS");
            let comps = saved
                .get("components")
                .and_then(Value::as_array)
                .expect("components array");
            assert!(
                comps
                    .iter()
                    .any(|c| c.get("id").and_then(Value::as_str) == Some("tachyon")),
                "components must include tachyon"
            );
        }

        // Empty name auto-generates an 8-char lowercase hex ID
        let auto_saved = snapshot_save(&state, &sections, "").await;
        assert_eq!(
            auto_saved.get("success").and_then(Value::as_bool),
            Some(true)
        );
        let auto_name = auto_saved.get("name").and_then(Value::as_str).unwrap_or("");
        assert_eq!(auto_name.len(), 8);
        assert!(
            auto_name
                .chars()
                .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
        );

        // Pruned to snapshot_max_count = 3
        let listed = snapshot_list(&state);
        let arr = listed
            .get("snapshots")
            .and_then(Value::as_array)
            .expect("snapshots array");
        assert_eq!(arr.len(), 3);
        let newest_file = arr[0]
            .get("file")
            .and_then(Value::as_str)
            .expect("file field")
            .to_string();

        // Mutate active state and verify masked diff
        {
            let mut d = state.data.write().await;
            d.settings.dns_type = "dot".to_string();
            d.settings.clash_api_secret = "rotated-secret-value".to_string();
        }
        let diff_res = snapshot_diff(&state, &sections, &newest_file).await;
        assert_eq!(
            diff_res.get("has_changes").and_then(Value::as_bool),
            Some(true)
        );
        let diff_txt = diff_res.get("diff").and_then(Value::as_str).unwrap_or("");
        assert!(diff_txt.contains("dot"));
        assert!(!diff_txt.contains("top-secret-token"));
        assert!(!diff_txt.contains("rotated-secret-value"));

        // Restore and verify dns_type rolled back
        let _prof = snapshot_restore(&state, &newest_file)
            .await
            .expect("restore ok");
        assert_eq!(state.data.read().await.settings.dns_type, "doh");

        // Delete
        let del = snapshot_delete(&state, &newest_file);
        assert_eq!(del.get("success").and_then(Value::as_bool), Some(true));

        let _ = std::fs::remove_dir_all(&tmp);
    }

    fn transfer_test_lock() -> &'static tokio::sync::Mutex<()> {
        static LOCK: std::sync::OnceLock<tokio::sync::Mutex<()>> = std::sync::OnceLock::new();
        LOCK.get_or_init(|| tokio::sync::Mutex::new(()))
    }

    #[tokio::test]
    async fn test_transfer_code_inspect_apply_merge() {
        let _transfer_guard = transfer_test_lock().lock().await;
        let _test_uci_guard = crate::ubus_bridge::test_uci_snapshot_lock().lock().await;
        struct RestoreJsonSections(Map<String, Value>);
        impl Drop for RestoreJsonSections {
            fn drop(&mut self) {
                crate::ubus_bridge::set_json_sections_snapshot(std::mem::take(&mut self.0));
            }
        }
        let _restore_sections =
            RestoreJsonSections(crate::ubus_bridge::get_json_sections_snapshot());
        let tmp =
            std::env::temp_dir().join(format!("tachyon_xfer_apply_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        let state = make_test_state(&tmp);

        let mut sections = Map::new();
        sections.insert(
            "Gaming".to_string(),
            json!({ ".type": "section", ".name": "Gaming", "name": "Игровой профиль" }),
        );
        // The exported profile must own the section in canonical Store data too.
        {
            let mut source_store = state.data.write().await;
            source_store.sections.push(crate::store::RoutingSection {
                id: "Gaming".to_string(),
                label: "Игровой профиль".to_string(),
                ..Default::default()
            });
        }

        let exp = Box::pin(snapshot_export(&state, &sections, Some("code:routes"))).await;
        assert_eq!(exp.get("success").and_then(Value::as_bool), Some(true));
        let code = exp
            .get("code")
            .and_then(Value::as_str)
            .expect("transfer code")
            .to_string();
        assert!(code.starts_with("tachyon://rs2/routes/"));

        let inspect = match Box::pin(snapshot_import(
            &state,
            None,
            Some(&format!("code-inspect:{code}")),
        ))
        .await
        {
            ImportOutcome::ResponseOnly(v) => v,
            ImportOutcome::AppliedState { response, .. } => response,
        };
        assert_eq!(inspect.get("success").and_then(Value::as_bool), Some(true));
        assert_eq!(inspect.get("scope").and_then(Value::as_str), Some("routes"));

        let mut target_sections = Map::new();
        target_sections.insert(
            "Existing".to_string(),
            json!({ ".type": "section", ".name": "Existing", "name": "Текущий" }),
        );
        // Keep the synthetic seed consistent with the live Store and JSON mirror.
        {
            let mut current_store = state.data.write().await;
            assert_eq!(current_store.import_from_json_sections(&target_sections), 1);
        }
        crate::ubus_bridge::set_json_sections_snapshot(target_sections.clone());
        match Box::pin(snapshot_import(
            &state,
            Some(state.new_mirror_sections_seed(target_sections)),
            Some(&format!("code-apply:merge:{code}")),
        ))
        .await
        {
            ImportOutcome::AppliedState { response } => {
                assert_eq!(response.get("success").and_then(Value::as_bool), Some(true));
                let merged_store = state.data.read().await;
                assert!(
                    merged_store
                        .sections
                        .iter()
                        .any(|section| section.id == "Existing"),
                    "merge must retain the target Store section"
                );
                assert!(
                    merged_store
                        .sections
                        .iter()
                        .any(|section| section.id == "Gaming"),
                    "merge must import the source Store section"
                );
                drop(merged_store);
                assert!(
                    state.pending_mirror_sections_seed().is_none(),
                    "successfully published import seed must be acknowledged"
                );
            }
            ImportOutcome::ResponseOnly(v) => panic!("expected AppliedState, got {v}"),
        }

        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[tokio::test]
    async fn profile_merge_preserves_staged_uci_extension_edits_and_imports_changed_fields() {
        let _test_uci_guard = crate::ubus_bridge::test_uci_snapshot_lock().lock().await;
        let tmp = std::env::temp_dir().join(format!(
            "tachyon-profile-merge-race-{}-{}",
            std::process::id(),
            crate::crypto_gen::generate_hex(4)
        ));
        let _ = std::fs::remove_dir_all(&tmp);
        let state = make_test_state(&tmp);
        let original_sections = crate::ubus_bridge::get_json_sections_snapshot();

        let initial_store = state.data.read().await.clone();
        let mut base_sections =
            match crate::store::sync_store_to_json_sections(&initial_store, None) {
                Value::Object(map) => map,
                _ => Map::new(),
            };
        base_sections
            .get_mut("settings")
            .and_then(Value::as_object_mut)
            .expect("settings section")
            .insert("ui_prefs_json".to_string(), json!(r#"{"theme":"light"}"#));
        crate::ubus_bridge::set_json_sections_snapshot(base_sections);

        // The import captures Store + mirror before a separate UCI edit is staged.
        let (captured_store, captured_sections) =
            crate::ubus_bridge::capture_store_and_json_sections_seed(&state).await;
        let mut imported_store = captured_store.clone();
        let imported_mtu = if imported_store.settings.tun_mtu == 1380 {
            1420
        } else {
            1380
        };
        imported_store.settings.tun_mtu = imported_mtu;
        let imported_config_sections =
            match crate::store::sync_store_to_json_sections(&imported_store, None) {
                Value::Object(map) => map,
                _ => Map::new(),
            };
        let profile = TachyonProfileV1 {
            format: PROFILE_FORMAT.to_string(),
            engine: PROFILE_ENGINE.to_string(),
            version: crate::store::TACHYON_VERSION.to_string(),
            scope: "full".to_string(),
            name: "merge-race".to_string(),
            stamp: String::new(),
            created_at: 0,
            counts: SnapshotCounts {
                sections: 0,
                servers: 0,
                sources: 0,
                balancers: 0,
                conditions: 0,
                files: 0,
            },
            section_names: Vec::new(),
            components: Vec::new(),
            store_data: imported_store,
            config_sections: imported_config_sections,
            certs: std::collections::BTreeMap::new(),
        };

        // Model a UCI edit that lands after capture but before the profile commit.
        let mut staged_sections = crate::ubus_bridge::get_json_sections_snapshot();
        let staged_settings = staged_sections
            .get_mut("settings")
            .and_then(Value::as_object_mut)
            .expect("staged settings section");
        staged_settings.insert("ui_prefs_json".to_string(), json!(r#"{"theme":"dark"}"#));
        staged_settings.insert(
            "frontend_extension".to_string(),
            json!("staged-during-import"),
        );
        crate::ubus_bridge::set_json_sections_snapshot(staged_sections);

        commit_profile_import(&state, captured_store, captured_sections, &profile, "merge")
            .await
            .expect("commit merged profile against its captured revision");
        crate::ubus_bridge::sync_app_state_to_json_and_cache(&state).await;

        let committed_store = state.data.read().await;
        assert_eq!(committed_store.settings.tun_mtu, imported_mtu);
        let expected_sections = crate::store::sync_store_to_json_sections(&committed_store, None);
        let actual_sections = crate::ubus_bridge::get_json_sections_snapshot();
        assert_eq!(
            actual_sections["settings"]["tun_mtu"], expected_sections["settings"]["tun_mtu"],
            "the imported Store-managed field must win over the captured baseline"
        );
        assert_eq!(
            actual_sections["settings"]["ui_prefs_json"],
            json!(r#"{"theme":"dark"}"#),
            "a concurrent frontend extension edit must survive profile publication"
        );
        assert_eq!(
            actual_sections["settings"]["frontend_extension"],
            json!("staged-during-import"),
            "unrelated concurrent extension fields must survive profile publication"
        );

        crate::ubus_bridge::set_json_sections_snapshot(original_sections);
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[tokio::test]
    async fn test_chunked_export_reader_preserves_utf8() {
        let _transfer_guard = transfer_test_lock().lock().await;
        let _test_uci_guard = crate::ubus_bridge::test_uci_snapshot_lock().lock().await;
        let tmp =
            std::env::temp_dir().join(format!("tachyon_xfer_chunk_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        let state = make_test_state(&tmp);

        let mut sections = Map::new();
        sections.insert(
            "Gaming".to_string(),
            json!({ ".type": "section", ".name": "Gaming", "name": "Игровой профиль" }),
        );
        let _ = Box::pin(snapshot_export(&state, &sections, Some("current"))).await;

        let mut assembled = String::new();
        let mut offset = 0usize;
        loop {
            let chunk_res = Box::pin(snapshot_export(
                &state,
                &sections,
                Some(&format!("read-chunk:{offset}:512")),
            ))
            .await;
            let piece = chunk_res.get("chunk").and_then(Value::as_str).unwrap_or("");
            assembled.push_str(piece);
            offset += piece.encode_utf16().count();
            if chunk_res
                .get("eof")
                .and_then(Value::as_bool)
                .unwrap_or(true)
                || piece.is_empty()
            {
                break;
            }
        }
        let parsed: Value = serde_json::from_str(&assembled).expect("valid chunked JSON");
        assert_eq!(
            parsed.get("format").and_then(Value::as_str),
            Some(PROFILE_FORMAT)
        );

        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn test_stream_copy_rejects_changed_source_without_replacing_destination() {
        let tmp =
            std::env::temp_dir().join(format!("tachyon_stream_copy_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        let src = tmp.join("source");
        let dst = tmp.join("destination");
        std::fs::write(&src, b"expected").unwrap();
        std::fs::write(&dst, b"previous").unwrap();
        let (sha, size) = sha256_file_streaming(&src).unwrap();

        // Same length, different contents after computing the expected hash.
        std::fs::write(&src, b"modified").unwrap();
        assert!(stream_copy_executable(&src, &dst, &sha, size).is_err());
        assert_eq!(std::fs::read(&dst).unwrap(), b"previous");
        assert_eq!(std::fs::read_dir(&tmp).unwrap().count(), 2);

        std::fs::write(&src, b"expected").unwrap();
        stream_copy_executable(&src, &dst, &sha, size).unwrap();
        assert_eq!(std::fs::read(&dst).unwrap(), b"expected");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                std::fs::metadata(&dst).unwrap().permissions().mode() & 0o777,
                0o755
            );
        }

        // A failed rename must not fall back to overwriting the destination.
        let blocked = tmp.join("blocked");
        std::fs::create_dir(&blocked).unwrap();
        assert!(stream_copy_executable(&src, &blocked, &sha, size).is_err());
        assert!(blocked.is_dir());
        assert_eq!(std::fs::read_dir(&tmp).unwrap().count(), 3);
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn test_rollback_receipt_rejects_replaced_backup() {
        let tmp =
            std::env::temp_dir().join(format!("tachyon-rollback-receipt-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        let source = tmp.join("source");
        let target = tmp.join("target");
        std::fs::write(&source, b"version1").unwrap();
        std::fs::write(&target, b"installed").unwrap();
        let first = backup_binary(&tmp, "tachyon-core", &source, "1.0.0").unwrap();
        std::fs::write(&source, b"version2").unwrap();
        let second = backup_binary(&tmp, "tachyon-core", &source, "2.0.0").unwrap();

        assert!(rollback_binary_from_meta(&tmp, "tachyon-core", &target, &first).is_err());
        assert_eq!(std::fs::read(&target).unwrap(), b"installed");
        rollback_binary_from_meta(&tmp, "tachyon-core", &target, &second).unwrap();
        assert_eq!(std::fs::read(&target).unwrap(), b"version2");
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn test_binary_backup_and_rollback_streaming() {
        let tmp = std::env::temp_dir().join(format!("tachyon_binbak_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).expect("mkdir");

        let bin_path = tmp.join("tachyon-bin");
        std::fs::write(&bin_path, b"ELF-tachyon-v2.0.0-binary-image").expect("write v1");

        let meta = backup_binary(&tmp, "tachyon", &bin_path, "2.0.0").expect("backup");
        assert_eq!(meta.version, "2.0.0");
        assert_eq!(
            read_backup_meta(&tmp, "tachyon").unwrap().sha256,
            meta.sha256
        );

        // Matching metadata and size must not hide a corrupted backup.
        let saved_bin = backups_dir(&tmp).join("tachyon").join("binary");
        let original = std::fs::read(&bin_path).expect("read source");
        let mut corrupted = original.clone();
        corrupted[0] ^= 1;
        std::fs::write(&saved_bin, &corrupted).expect("corrupt backup");
        assert!(rollback_binary(&tmp, "tachyon", &bin_path).is_err());
        assert_eq!(std::fs::read(&bin_path).unwrap(), original);
        let repaired = backup_binary(&tmp, "tachyon", &bin_path, "2.0.0").expect("repair");
        assert_eq!(repaired.sha256, meta.sha256);
        assert_eq!(std::fs::read(&saved_bin).unwrap(), original);

        // Simulate upgrade to broken v2.0.1 and rollback to v2.0.0
        std::fs::write(&bin_path, b"ELF-tachyon-v2.0.1-broken").expect("write v2");
        let rolled = rollback_binary(&tmp, "tachyon", &bin_path).expect("rollback");
        assert_eq!(rolled.version, "2.0.0");
        assert_eq!(
            std::fs::read(&bin_path).expect("read rolled"),
            b"ELF-tachyon-v2.0.0-binary-image"
        );

        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn test_reset_settings_to_defaults_uses_factory_defaults_not_legacy_uci() {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("rt");
        let tmp = std::env::temp_dir().join(format!("tachyon_reset_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).expect("mkdir");
        let store_path = tmp.join("tachyon.json");

        let mut custom = RouterStoreData::factory_defaults();
        custom.settings.dns_type = "dot".to_string();
        custom.settings.listen_port = 18080;
        let state = AppState::load_or_create(&store_path).expect("state");
        rt.block_on(async {
            {
                let mut w = state.data.write().await;
                *w = custom;
            }
            state.save().await.expect("save custom");
            let resp = reset_settings_to_defaults(&state).await.expect("reset");
            assert_eq!(resp.get("success").and_then(Value::as_bool), Some(true));
            let after = state.data.read().await;
            let expected = RouterStoreData::factory_defaults();
            assert_eq!(after.settings.dns_type, expected.settings.dns_type);
            assert_eq!(after.settings.listen_port, expected.settings.listen_port);
            assert_eq!(after.sections.len(), expected.sections.len());
        });

        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn test_read_import_target_text_allowlist_and_secret_keys() {
        assert!(is_secret_key("admin_pass_hash"));
        assert!(is_secret_key("admin_pass_salt"));
        assert!(is_secret_key("ai_doctor_api_key"));
        assert!(is_secret_key("awg_preshared_key"));
        assert!(is_secret_key("csqtt_vk_cookie"));
        assert!(is_secret_key("awg_header_protection_key"));
        assert!(!is_secret_key("dns_type"));

        assert!(read_import_target_text("/etc/passwd").is_err());
        assert!(read_import_target_text("/tmp/../etc/shadow").is_err());
        assert!(read_import_target_text("../../etc/passwd.json").is_err());
        assert!(is_allowed_snapshot_import_path(Path::new(
            "/etc/tachyon/snapshots/backup.json"
        )));
        assert!(!is_allowed_snapshot_import_path(Path::new("/etc/passwd")));
        assert!(!is_allowed_snapshot_import_path(Path::new(
            "/etc/tachyon/snapshots/../tachyon.json"
        )));
    }

    #[test]
    fn routes_only_store_projection_uses_inert_defaults() {
        let mut store = RouterStoreData::empty_base();
        store.settings.admin_user = "router-admin".to_string();
        store.settings.admin_pass_salt = "private-salt".to_string();
        store.settings.session_secret = "private-session-secret".to_string();
        store.sections.push(crate::store::RoutingSection {
            id: "route-1".to_string(),
            ..Default::default()
        });
        store.device_registry.insert(
            "192.0.2.10".to_string(),
            crate::store::DeviceMeta::default(),
        );
        store
            .applied_migrations
            .push("private-migration-marker".to_string());

        let projected = filter_routes_only_store(&store);

        assert!(projected.settings.admin_user.is_empty());
        assert!(projected.settings.admin_pass_salt.is_empty());
        assert!(projected.settings.session_secret.is_empty());
        assert_eq!(projected.sections.len(), 1);
        assert_eq!(projected.sections[0].id, "route-1");
        assert!(projected.device_registry.is_empty());
        assert!(projected.applied_migrations.is_empty());
    }

    #[tokio::test]
    async fn uci_transaction_gate_serializes_replacement_and_native_writers() {
        let _test_uci_guard = crate::ubus_bridge::test_uci_snapshot_lock().lock().await;
        let uci_guard = crate::ubus_bridge::lock_uci_transaction().await;
        let (attempt_tx, attempt_rx) = tokio::sync::oneshot::channel();
        let (acquired_tx, mut acquired_rx) = tokio::sync::oneshot::channel();

        let writer = tokio::spawn(async move {
            let gate = crate::ubus_bridge::lock_uci_transaction();
            let _ = attempt_tx.send(());
            let _writer_guard = gate.await;
            let _ = acquired_tx.send(());
        });

        attempt_rx.await.expect("competing UCI writer should start");
        assert!(
            acquired_rx.try_recv().is_err(),
            "a native UCI writer must wait while a replacement owns the transaction gate"
        );

        drop(uci_guard);
        tokio::time::timeout(std::time::Duration::from_secs(2), acquired_rx)
            .await
            .expect("waiting UCI writer should acquire the gate")
            .expect("waiting UCI writer should signal acquisition");
        writer.await.expect("UCI writer task should complete");
    }

    #[tokio::test]
    async fn test_client_transfer_ticket_roundtrip_and_import() {
        let tmp = std::env::temp_dir().join(format!("tachyon_ticket_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        let state = make_test_state(&tmp);
        {
            let mut w = state.data.write().await;
            w.outbound_sources.push(crate::store::OutboundSource {
                id: "sub_src".to_string(),
                enabled: true,
                name: "Test Sub".to_string(),
                source_type: "subscription".to_string(),
                subscription_urls: vec!["https://example.invalid/sub".to_string()],
                proxy_links: vec![
                    "vless://11111111-1111-1111-1111-111111111111@1.2.3.4:443#Node1".to_string(),
                ],
                ..Default::default()
            });
            w.settings.dns_servers = vec!["https://1.1.1.1/dns-query".to_string()];
            w.settings.fakeip_enabled = true;
            // Keep the fixture independent of factory-seeded default rule lists.
            w.sections.clear();
            w.conditions.clear();
            w.outbound_sources.push(crate::store::OutboundSource {
                id: "disabled_src".to_string(),
                enabled: false,
                name: "Disabled".to_string(),
                source_type: "subscription".to_string(),
                subscription_urls: vec!["https://disabled.example/sub".to_string()],
                proxy_links: vec!["vless://disabled-node".to_string()],
                ..Default::default()
            });
            w.sections.push(crate::store::RoutingSection {
                id: "bypass_section".to_string(),
                action: "bypass".to_string(),
                community_lists: vec!["/lists/shared.trs".to_string()],
                domains: vec!["bypass.example".to_string()],
                user_domains: vec!["duplicate-bypass.example".to_string()],
                condition_refs: vec!["cond_bypass".to_string()],
                ..Default::default()
            });
            w.sections.push(crate::store::RoutingSection {
                id: "custom_section".to_string(),
                action: "proxy".to_string(),
                domains: vec!["custom.example".to_string()],
                ..Default::default()
            });
            w.conditions.push(crate::store::TrafficCondition {
                id: "cond_bypass".to_string(),
                enabled: true,
                remote_domain_lists: vec![
                    "/lists/shared.srs".to_string(),
                    "/lists/other.trs".to_string(),
                ],
                domains: vec![
                    "bypass.example".to_string(),
                    "condition-bypass.example".to_string(),
                ],
                user_domains: vec!["condition-bypass.example".to_string()],
                ..Default::default()
            });
        }
        let exported = build_client_transfer_ticket(&state).await;
        assert_eq!(exported.get("success").and_then(Value::as_bool), Some(true));
        let ticket_uri = exported["ticket"].as_str().unwrap();
        assert!(ticket_uri.starts_with("tachyon://ticket/"));

        let decoded = decode_client_transfer_ticket(ticket_uri).unwrap();
        assert_eq!(decoded.v, 1);
        assert_eq!(decoded.source, "router");
        assert_eq!(decoded.subscriptions.len(), 1);
        assert_eq!(decoded.nodes.len(), 1);
        assert_eq!(decoded.trs_lists, vec!["shared", "other"]);
        assert_eq!(decoded.custom_domains, vec!["custom.example".to_string()]);
        assert_eq!(
            decoded.bypass_domains,
            vec![
                "bypass.example".to_string(),
                "duplicate-bypass.example".to_string(),
                "condition-bypass.example".to_string(),
            ]
        );

        let tmp2 = std::env::temp_dir().join(format!("tachyon_ticket_dst_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp2);
        let dst_state = make_test_state(&tmp2);
        {
            let mut w = dst_state.data.write().await;
            w.sections.clear();
            w.outbound_sources.clear();
        }
        let outcome = import_client_transfer_ticket(&dst_state, ticket_uri).await;
        match outcome {
            ImportOutcome::AppliedState { response, .. } => {
                assert_eq!(response["success"], true);
                assert_eq!(response["added_subscriptions"], 1);
                assert_eq!(response["added_nodes"], 1);
            }
            ImportOutcome::ResponseOnly(v) => {
                panic!("expected AppliedState, got ResponseOnly: {v}")
            }
        }
        let _ = std::fs::remove_dir_all(&tmp);
        let _ = std::fs::remove_dir_all(&tmp2);
    }
}
