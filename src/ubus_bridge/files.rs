//! Filesystem and command bridge helpers for UBUS.
//!
//! Keep path allowlists and command validation together with the handlers that enforce them.

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, UNIX_EPOCH};

use serde_json::{Value, json};
use tokio::process::Command;

use crate::core_mgr::CoreManager;
use crate::crypto_gen;
use crate::store::AppState;

use super::{execute_pure_rust_uci_cli, execute_tachyon_cli, get_json_sections_snapshot};

pub(super) fn resolve_bridge_runtime_path(p: &str) -> std::path::PathBuf {
    let direct = Path::new(p);
    if direct.exists() {
        return direct.to_path_buf();
    }
    if let Some(rel) = p.strip_prefix("/var/run/tachyon/") {
        return crate::store::runtime_state_dir().join(rel);
    }
    if p == "/var/run/tachyon" {
        return crate::store::runtime_state_dir();
    }
    direct.to_path_buf()
}

pub(super) fn virtual_sub_cache_dir() -> std::path::PathBuf {
    #[cfg(target_os = "linux")]
    {
        Path::new("/tmp/tachyon-core/subscriptions").to_path_buf()
    }
    #[cfg(not(target_os = "linux"))]
    {
        std::env::temp_dir()
            .join("tachyon-core")
            .join("subscriptions")
    }
}

fn push_dir_entries_into(
    dir: &Path,
    map: &mut std::collections::BTreeMap<String, Value>,
) -> bool {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return false;
    };
    for entry in rd.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if let Ok(meta) = entry.metadata() {
            let ftype = if meta.is_dir() { "directory" } else { "file" };
            let mtime = meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_secs())
                .unwrap_or(0);
            map.insert(
                name.clone(),
                json!({
                    "name": name,
                    "type": ftype,
                    "size": meta.len(),
                    "mtime": mtime,
                }),
            );
        }
    }
    true
}

pub(super) fn resolve_virtual_sub_cache_file_in(
    path: &str,
    virt_dir: &Path,
    direct_dir: &Path,
) -> Option<std::path::PathBuf> {
    let fname = path.strip_prefix("/etc/tachyon/subscription-cache/")?;
    if fname.is_empty() || fname.contains('/') || fname.contains("..") || fname.contains('\0') {
        return None;
    }
    let virt = virt_dir.join(fname);
    if virt.is_file() {
        return Some(virt);
    }
    let direct = direct_dir.join(fname);
    if direct.is_file() {
        return Some(direct);
    }
    None
}

pub(super) fn resolve_virtual_sub_cache_file(path: &str) -> Option<std::path::PathBuf> {
    resolve_virtual_sub_cache_file_in(
        path,
        &virtual_sub_cache_dir(),
        Path::new("/etc/tachyon/subscription-cache"),
    )
}

pub(super) fn handle_file_list(args: &Value) -> Value {
    let Some(path) = args.get("path").and_then(Value::as_str) else {
        return json!([2]);
    };
    let norm = path.trim_end_matches('/');
    if norm == "/etc/tachyon/subscription-cache" {
        let mut by_name: std::collections::BTreeMap<String, Value> =
            std::collections::BTreeMap::new();
        push_dir_entries_into(Path::new(norm), &mut by_name);
        push_dir_entries_into(&virtual_sub_cache_dir(), &mut by_name);
        let entries: Vec<Value> = by_name.into_values().collect();
        return json!([0, { "entries": entries }]);
    }
    let resolved = resolve_bridge_runtime_path(path);
    let mut by_name: std::collections::BTreeMap<String, Value> = std::collections::BTreeMap::new();
    if !push_dir_entries_into(&resolved, &mut by_name) {
        return json!([4]);
    }
    let entries: Vec<Value> = by_name.into_values().collect();
    json!([0, { "entries": entries }])
}

pub(super) fn handle_file_stat(args: &Value) -> Value {
    let Some(path) = args.get("path").and_then(Value::as_str) else {
        return json!([2]);
    };
    let target =
        resolve_virtual_sub_cache_file(path).unwrap_or_else(|| resolve_bridge_runtime_path(path));
    let Ok(meta) = std::fs::metadata(&target) else {
        return json!([4]);
    };
    let ftype = if meta.is_dir() { "directory" } else { "file" };
    let mtime = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0);
    json!([
        0,
        {
            "path": path,
            "type": ftype,
            "size": meta.len(),
            "mtime": mtime,
            "mode": 0o644
        }
    ])
}

pub(super) fn is_safe_abs_path(p: &str) -> bool {
    p.starts_with('/')
        && !p.contains('\0')
        && !p.contains("//")
        && !p.split('/').any(|seg| seg == ".." || seg == ".")
}

fn path_starts_with_dir(p: &str, dir: &Path) -> bool {
    let base = dir.to_string_lossy();
    let trimmed = base.trim_end_matches('/');
    !trimmed.is_empty()
        && p.strip_prefix(trimmed)
            .is_some_and(|rest| rest.starts_with('/'))
}

pub(super) fn is_allowed_bridge_read_path(p: &str) -> bool {
    if !is_safe_abs_path(p) {
        return false;
    }
    let plat = crate::platform::paths();
    matches!(
        p,
        "/proc/sys/kernel/hostname"
            | "/etc/config/tachyon"
            | "/var/run/tachyon/section-errors.json"
            | "/var/run/tachyon/rule-conflicts.json"
            | "/tmp/tachyon-snapshot-export.json"
            | "/var/run/tachyon/ui-state/snapshot-export.json"
    ) || p.starts_with("/var/run/tachyon/")
        || p.starts_with("/tmp/run/tachyon/")
        || p.starts_with("/tmp/tachyon")
        || p.starts_with("/etc/tachyon/rulesets/")
        || p.starts_with("/etc/tachyon/subscription-cache/")
        || p.starts_with("/etc/tachyon/hosts-lists/")
        || p.starts_with("/etc/tachyon/custom-lists/")
        || p.starts_with("/usr/share/tachyon/rulesets/")
        || path_starts_with_dir(p, &plat.runtime_tmpfs_dir)
        || path_starts_with_dir(p, &plat.rulesets_dir)
        || path_starts_with_dir(p, &plat.data_dir.join("subscription-cache"))
        || path_starts_with_dir(p, &plat.data_dir.join("hosts-lists"))
        || path_starts_with_dir(p, &plat.data_dir.join("custom-lists"))
        || path_starts_with_dir(p, &plat.share_dir.join("rulesets"))
}

pub(super) fn is_allowed_bridge_write_path(p: &str) -> bool {
    if !is_safe_abs_path(p) {
        return false;
    }
    let plat = crate::platform::paths();
    p == "/tmp/tachyon-snapshot-import.json"
        || p.starts_with("/var/run/tachyon/")
        || path_starts_with_dir(p, &plat.runtime_tmpfs_dir)
}

pub(super) fn is_allowed_bridge_remove_path(p: &str) -> bool {
    if !is_safe_abs_path(p) {
        return false;
    }
    let plat = crate::platform::paths();
    p == "/tmp/tachyon-snapshot-import.json"
        || p.starts_with("/var/run/tachyon/section-cache/")
        || p.starts_with("/etc/tachyon/subscription-cache/")
        || path_starts_with_dir(p, &plat.runtime_tmpfs_dir.join("section-cache"))
        || path_starts_with_dir(p, &plat.data_dir.join("subscription-cache"))
}

pub(super) fn is_tachyon_cli_command(cmd: &str) -> bool {
    if matches!(
        cmd,
        "/usr/bin/tachyon" | "/usr/bin/tachyon-read" | "tachyon"
    ) {
        return true;
    }
    let bin_dir = &crate::platform::paths().bin_dir;
    let plat_bin = bin_dir.join("tachyon");
    let plat_read = bin_dir.join("tachyon-read");
    Path::new(cmd) == plat_bin || Path::new(cmd) == plat_read
}

pub(super) fn is_allowed_bridge_exec(bin: &str, args: &[String]) -> bool {
    if args
        .iter()
        .any(|a| a.contains('\0') || a.contains('\n') || a.contains('\r'))
    {
        return false;
    }
    let plat_core_bin = crate::platform::paths().bin_dir.join("tachyon-core");
    if bin == "/usr/bin/tachyon-core"
        || bin == "/usr/sbin/tachyon-core"
        || Path::new(bin) == plat_core_bin
    {
        return matches!(
            args.first().map(String::as_str),
            Some("version" | "check" | "rule-set" | "fptn")
        );
    }
    match bin {
        "/usr/bin/nslookup" | "/bin/nslookup" | "/opt/bin/nslookup" => {
            (1..=4).contains(&args.len())
                && args.iter().all(|a| {
                    !a.is_empty()
                        && (!a.starts_with('-')
                            || a.starts_with("-type=")
                            || a.starts_with("-port="))
                })
        }
        "/bin/cat" => args.len() == 1 && is_allowed_bridge_read_path(&args[0]),
        "/sbin/logread" | "/usr/sbin/logread" => {
            args.len() <= 8
                && args.iter().all(|a| {
                    !a.is_empty()
                        && a != "-f"
                        && a != "--follow"
                        && !(a.starts_with('-') && !a.starts_with("--") && a[1..].contains('f'))
                        && !a.contains(';')
                        && !a.contains('|')
                        && !a.contains('&')
                        && !a.contains('`')
                        && !a.contains('$')
                })
        }
        "/bin/rm" => {
            args.iter().any(|a| a != "-f")
                && args
                    .iter()
                    .all(|a| a == "-f" || is_allowed_bridge_remove_path(a))
        }
        _ => false,
    }
}

pub(super) async fn handle_file_read(args: &Value, state: &Arc<AppState>) -> Value {
    let Some(path) = args.get("path").and_then(Value::as_str) else {
        return json!([2]);
    };
    if !is_allowed_bridge_read_path(path) {
        return json!([6]);
    }
    if let Some(sub_path) = resolve_virtual_sub_cache_file(path)
        && let Ok(bytes) = std::fs::read(&sub_path)
    {
        let data = String::from_utf8_lossy(&bytes).into_owned();
        return json!([0, { "data": data }]);
    }
    let resolved = resolve_bridge_runtime_path(path);
    if let Ok(bytes) = std::fs::read(&resolved) {
        let data = String::from_utf8_lossy(&bytes).into_owned();
        return json!([0, { "data": data }]);
    }
    if path == "/var/run/tachyon/section-errors.json" {
        let resolved_err = crate::core_mgr::CoreManager::section_errors_path();
        if let Ok(bytes) = std::fs::read(&resolved_err) {
            let data = String::from_utf8_lossy(&bytes).into_owned();
            return json!([0, { "data": data }]);
        }
        return json!([0, { "data": "{}" }]);
    }
    if path == "/var/run/tachyon/rule-conflicts.json" {
        return json!([0, { "data": "{}" }]);
    }
    if path == "/var/run/tachyon/ui-state/snapshot-export.json"
        || path == "/tmp/tachyon-snapshot-export.json"
    {
        let sections = get_json_sections_snapshot();
        let profile =
            crate::snapshots::build_active_profile(state, &sections, "export", "full").await;
        return json!([0, { "data": serde_json::to_string_pretty(&profile).unwrap_or_default() }]);
    }
    json!([4])
}

pub(super) fn handle_file_write(args: &Value) -> Value {
    let Some(path) = args.get("path").and_then(Value::as_str) else {
        return json!([2]);
    };
    if !is_allowed_bridge_write_path(path) {
        return json!([6]);
    }
    let data = args.get("data").and_then(Value::as_str).unwrap_or("");
    let append = args.get("append").and_then(Value::as_bool).unwrap_or(false);
    let target = Path::new(path);
    if let Some(parent) = target.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let ok = if append {
        use std::io::Write;
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(target)
            .and_then(|mut f| f.write_all(data.as_bytes()))
            .is_ok()
    } else {
        crypto_gen::write_file_if_changed(target, data.as_bytes()).is_ok()
    };
    if ok { json!([0]) } else { json!([5]) }
}

pub(super) fn handle_file_remove(args: &Value) -> Value {
    let Some(path) = args.get("path").and_then(Value::as_str) else {
        return json!([2]);
    };
    if !is_allowed_bridge_remove_path(path) {
        return json!([6]);
    }
    if Path::new(path).exists() && std::fs::remove_file(path).is_err() {
        return json!([5]);
    }
    json!([0])
}

pub(super) async fn handle_file_exec(args: &Value, state: &Arc<AppState>, core: &Arc<CoreManager>) -> Value {
    let Some(command) = args.get("command").and_then(Value::as_str) else {
        return json!([2]);
    };
    let params: Vec<String> = args
        .get("params")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str().map(String::from).or_else(|| Some(v.to_string())))
                .collect()
        })
        .unwrap_or_default();

    if is_tachyon_cli_command(command) {
        let (code, stdout, stderr) = execute_tachyon_cli(&params, state, core).await;
        return json!([
            0,
            {
                "code": code,
                "stdout": stdout,
                "stderr": stderr
            }
        ]);
    }

    if command == "/sbin/uci" || command == "/bin/uci" || command == "uci" {
        let (code, stdout, stderr) = execute_pure_rust_uci_cli(&params, state, core).await;
        return json!([
            0,
            {
                "code": code,
                "stdout": stdout,
                "stderr": stderr
            }
        ]);
    }

    if command == "/usr/libexec/luci-peeraddr" {
        return json!([
            0,
            {
                "code": 0,
                "stdout": "{\"inbound_interfaces\":[]}",
                "stderr": ""
            }
        ]);
    }

    if !is_allowed_bridge_exec(command, &params) {
        return json!([6]);
    }

    if (command == "/sbin/logread" || command == "/usr/sbin/logread")
        && !Path::new(command).exists()
    {
        return json!([0, { "code": 0, "stdout": "", "stderr": "" }]);
    }

    let mut cmd = Command::new(command);
    cmd.args(&params).kill_on_drop(true);

    match tokio::time::timeout(Duration::from_secs(60), cmd.output()).await {
        Ok(Ok(out)) => {
            let code = out.status.code().unwrap_or(1);
            let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
            let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
            json!([
                0,
                {
                    "code": code,
                    "stdout": stdout,
                    "stderr": stderr
                }
            ])
        }
        _ => json!([
            0,
            {
                "code": 1,
                "stdout": "",
                "stderr": "Command execution failed or timed out"
            }
        ]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_list_reports_entries_and_missing_directory() {
        let dir = std::env::temp_dir().join(format!(
            "tachyon-file-list-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("create test directory");
        std::fs::write(dir.join("entry.txt"), "test").expect("create test entry");

        let listed = handle_file_list(&json!({ "path": dir.to_string_lossy() }));
        assert_eq!(listed[0], 0);
        assert_eq!(listed[1]["entries"][0]["name"], "entry.txt");

        let missing = dir.join("missing");
        let failed = handle_file_list(&json!({ "path": missing.to_string_lossy() }));
        assert_eq!(failed[0], 4);

        std::fs::remove_dir_all(&dir).expect("remove test directory");
    }
}
