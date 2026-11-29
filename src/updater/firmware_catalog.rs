//! Read-only OpenWrt image catalog. Metadata is not authorization to flash.
//! Unknown or ambiguous identities fail closed; no firmware bytes are fetched.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use serde_json::{Value, json};

use crate::core_mgr::CoreManager;

static CATALOG_IN_FLIGHT: AtomicBool = AtomicBool::new(false);

fn try_begin_check(in_flight: &AtomicBool) -> Option<super::ResetBoolOnDrop<'_>> {
    in_flight
        .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
        .ok()?;
    Some(super::ResetBoolOnDrop(in_flight))
}

#[derive(Debug, PartialEq, Eq)]
struct FirmwareImage<'a> {
    profile: &'a str,
    revision: &'a str,
    version: &'a str,
    filename: &'a str,
    sha256: &'a str,
    size: u64,
}

fn safe_segment(s: &str) -> bool {
    !s.is_empty()
        && s != "."
        && s != ".."
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
}

fn valid_target(target: &str) -> bool {
    target
        .split_once('/')
        .is_some_and(|(family, subtarget)| safe_segment(family) && safe_segment(subtarget))
}

fn revision_number(revision: &str) -> Option<u64> {
    let (number, hash) = revision.strip_prefix('r')?.split_once('-')?;
    if number.is_empty()
        || !number.bytes().all(|b| b.is_ascii_digit())
        || !(7..=40).contains(&hash.len())
        || !hash.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return None;
    }
    number.parse::<u64>().ok().filter(|n| *n > 0)
}

fn select_image<'a>(
    metadata: &'a Value,
    board: &str,
    target: &str,
    version: &str,
    filesystem: &str,
) -> Option<FirmwareImage<'a>> {
    if board.is_empty()
        || !valid_target(target)
        || !safe_segment(version)
        || !matches!(filesystem, "squashfs" | "ext4" | "ubifs")
        || metadata.get("metadata_version")?.as_u64()? != 1
        || metadata.get("target")?.as_str()? != target
        || metadata.get("version_number")?.as_str()? != version
    {
        return None;
    }
    let revision = metadata.get("version_code")?.as_str()?;
    revision_number(revision)?;
    let profiles = metadata.get("profiles")?.as_object()?;
    let mut matching = profiles.iter().filter(|(_, profile)| {
        profile
            .get("supported_devices")
            .and_then(Value::as_array)
            .is_some_and(|devices| devices.iter().any(|device| device.as_str() == Some(board)))
    });
    let (profile, data) = matching.next()?;
    if matching.next().is_some() || !safe_segment(profile) {
        return None;
    }
    let mut images = data.get("images")?.as_array()?.iter().filter(|image| {
        image.get("type").and_then(Value::as_str) == Some("sysupgrade")
            && image.get("filesystem").and_then(Value::as_str) == Some(filesystem)
    });
    let image = images.next()?;
    if images.next().is_some() {
        return None;
    }
    let filename = image.get("name")?.as_str()?;
    let sha256 = image.get("sha256")?.as_str()?;
    let size = image.get("size")?.as_u64()?;
    if !safe_segment(filename)
        || sha256.len() != 64
        || !sha256.bytes().all(|b| b.is_ascii_hexdigit())
        || size == 0
    {
        return None;
    }
    Some(FirmwareImage {
        profile,
        revision,
        version: metadata.get("version_number")?.as_str()?,
        filename,
        sha256,
        size,
    })
}

fn release_value<'a>(release: &'a str, key: &str) -> Option<&'a str> {
    let mut values = release.lines().filter_map(|line| {
        let (name, value) = line.split_once('=')?;
        (name == key).then(|| value.trim().trim_matches(['\'', '"']))
    });
    let value = values.next()?;
    if values.next().is_some() || value.is_empty() {
        return None;
    }
    Some(value)
}

fn root_filesystem(mounts: &str) -> Option<&'static str> {
    // On squashfs/UBIFS OpenWrt the root can be overlayfs. Prefer /rom
    // over the writable overlay's filesystem; do not infer from /overlay.
    let mut root = None;
    let mut rom = None;
    let mut root_seen = false;
    let mut root_is_overlay = false;
    let mut rom_seen = false;
    for line in mounts.lines() {
        let mut fields = line.split_whitespace();
        let _device = fields.next();
        let Some(mount) = fields.next() else {
            continue;
        };
        let Some(fs) = fields.next() else {
            continue;
        };
        let known = match fs {
            "squashfs" => Some("squashfs"),
            "ext4" => Some("ext4"),
            "ubifs" => Some("ubifs"),
            _ => None,
        };
        match mount {
            "/" if root_seen => return None,
            "/rom" if rom_seen => return None,
            "/" => {
                root_seen = true;
                root_is_overlay = matches!(fs, "overlay" | "overlayfs");
                root = known;
            }
            "/rom" => {
                rom_seen = true;
                rom = known;
            }
            _ => {}
        }
    }
    if !root_seen || (root.is_none() && !root_is_overlay) || (rom_seen && rom.is_none()) {
        return None;
    }
    match (rom, root) {
        (Some(a), Some(b)) if a != b => None,
        (Some(a), _) | (_, Some(a)) => Some(a),
        _ => None,
    }
}

fn stable_version_parts(version: &str) -> Option<(u64, u64, u64)> {
    let mut parts = version.split('.');
    let parse = |part: &str| {
        if part.is_empty()
            || (part.len() > 1 && part.starts_with('0'))
            || !part.bytes().all(|b| b.is_ascii_digit())
        {
            return None;
        }
        part.parse::<u64>().ok()
    };
    let value = (
        parse(parts.next()?)?,
        parse(parts.next()?)?,
        parse(parts.next()?)?,
    );
    if parts.next().is_some() || value.0 == 0 {
        return None;
    }
    Some(value)
}

// Only the currently advertised stable and oldstable series are eligible.
// Do not guess support from historical versions or jump between series.
fn select_stable_version<'a>(metadata: &'a Value, installed: &str) -> Option<&'a str> {
    let (major, minor, patch) = stable_version_parts(installed)?;
    let versions = metadata.get("versions_list")?.as_array()?;
    let mut selected = None;
    for key in ["stable_version", "oldstable_version"] {
        let Some(version) = metadata.get(key).and_then(Value::as_str) else {
            continue;
        };
        let Some((a, b, c)) = stable_version_parts(version) else {
            continue;
        };
        if (a, b) != (major, minor) {
            continue;
        }
        if selected.is_some()
            || c < patch
            || !versions.iter().any(|entry| entry.as_str() == Some(version))
        {
            return None;
        }
        selected = Some(version);
    }
    selected
}

async fn fetch_metadata(
    core: &Arc<CoreManager>,
    url: &str,
    proxy: Option<&str>,
) -> Result<Value, &'static str> {
    let bytes = core
        .curl_fetch_with_doh_fallback(url, false, 10, proxy)
        .await
        .map_err(|_| "catalog_fetch_failed")?;
    if bytes.len() > 16 * 1024 * 1024 {
        return Err("catalog_too_large");
    }
    serde_json::from_slice::<Value>(&bytes).map_err(|_| "catalog_invalid")
}

fn metadata_directory(version: &str, target: &str) -> Option<String> {
    if !valid_target(target) || !safe_segment(version) {
        return None;
    }
    let base = if version == "SNAPSHOT" {
        "snapshots".to_string()
    } else {
        stable_version_parts(version)?;
        format!("releases/{version}")
    };
    Some(format!(
        "https://downloads.openwrt.org/{base}/targets/{target}"
    ))
}

// Linux reports MemAvailable in KiB. Missing, malformed or contradictory
// observations are unknown, not zero or proof of a safe native handoff.
fn available_memory_bytes(meminfo: &str) -> Option<u64> {
    let field = |key: &str| {
        let mut values = meminfo.lines().filter_map(|line| line.strip_prefix(key));
        let mut fields = values.next()?.split_whitespace();
        let kib = fields.next()?.parse::<u64>().ok()?;
        if fields.next() != Some("kB") || fields.next().is_some() || values.next().is_some() {
            return None;
        }
        kib.checked_mul(1024)
    };
    let total = field("MemTotal:")?;
    let available = field("MemAvailable:")?;
    (total > 0 && available <= total).then_some(available)
}

// Accept only a single POSIX df record for the exact native tmpfs mount.
fn tmpfs_available_bytes(output: &str) -> Option<u64> {
    let mut lines = output.lines().filter(|line| !line.trim().is_empty());
    let header = lines.next()?;
    if !header.starts_with("Filesystem") || !header.contains("1024-blocks") {
        return None;
    }
    let mut fields = lines.next()?.split_whitespace();
    fields.next()?;
    let total = fields.next()?.parse::<u64>().ok()?;
    let used = fields.next()?.parse::<u64>().ok()?;
    let available = fields.next()?.parse::<u64>().ok()?;
    let percentage = fields.next()?.strip_suffix('%')?.parse::<u64>().ok()?;
    if fields.next()? != "/tmp"
        || fields.next().is_some()
        || lines.next().is_some()
        || total == 0
        || used > total
        || available > total - used
        || percentage > 100
    {
        return None;
    }
    available.checked_mul(1024)
}

async fn observe_native_tmpfs() -> Option<u64> {
    let path = std::path::Path::new("/tmp");
    if std::fs::canonicalize(path).ok()?.as_path() != path {
        return None;
    }
    let before = crate::platform::detect_storage_info(path);
    if before.fs_type != "tmpfs" || before.mount_point != "/tmp" {
        return None;
    }
    let output = tokio::time::timeout(
        Duration::from_secs(2),
        tokio::process::Command::new("/bin/df")
            .args(["-Pk", "/tmp"])
            .env("LC_ALL", "C")
            .kill_on_drop(true)
            .output(),
    )
    .await
    .ok()?
    .ok()?;
    if !output.status.success()
        || std::fs::canonicalize(path).ok()?.as_path() != path
        || crate::platform::detect_storage_info(path) != before
    {
        return None;
    }
    tmpfs_available_bytes(std::str::from_utf8(&output.stdout).ok()?)
}

fn memory_observation(
    image_size: u64,
    available: Option<u64>,
    tmpfs_available: Option<u64>,
) -> Value {
    json!({
        "image_size_bytes": image_size,
        "available_memory_bytes": available,
        "image_exceeds_available_ram": available.map(|bytes| image_size >= bytes),
        "tmpfs_available_bytes": tmpfs_available,
        "image_exceeds_tmpfs_capacity": tmpfs_available.map(|bytes| image_size >= bytes),
        "native_handoff_verified": false,
    })
}

fn unavailable(reason: &str) -> Value {
    json!({
        "error": "Compatible OpenWrt image metadata unavailable",
        "reason": reason,
        "experimental": true,
        "check_mode": "manual",
        "installable": false,
    })
}

#[derive(Debug, PartialEq, Eq)]
struct RunningIdentity {
    board: String,
    target: String,
    version: String,
    revision: String,
    filesystem: &'static str,
}

fn parse_running_identity(
    release: &str,
    board: &str,
    mounts: &str,
) -> Result<RunningIdentity, &'static str> {
    if release_value(release, "DISTRIB_ID") != Some("OpenWrt") {
        return Err("unsupported_distribution");
    }
    let (Some(target), Some(version), Some(revision), Some(filesystem)) = (
        release_value(release, "DISTRIB_TARGET"),
        release_value(release, "DISTRIB_RELEASE"),
        release_value(release, "DISTRIB_REVISION"),
        root_filesystem(mounts),
    ) else {
        return Err("identity_unavailable");
    };
    let board = board.trim();
    if board.is_empty()
        || !board
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b',' | b'-' | b'_' | b'.' | b'+'))
        || metadata_directory(version, target).is_none()
        || revision_number(revision).is_none()
    {
        return Err("unsupported_identity");
    }
    Ok(RunningIdentity {
        board: board.to_string(),
        target: target.to_string(),
        version: version.to_string(),
        revision: revision.to_string(),
        filesystem,
    })
}

fn read_running_identity() -> Result<RunningIdentity, &'static str> {
    let release =
        std::fs::read_to_string("/etc/openwrt_release").map_err(|_| "identity_unavailable")?;
    let board =
        std::fs::read_to_string("/tmp/sysinfo/board_name").map_err(|_| "identity_unavailable")?;
    let mounts = std::fs::read_to_string("/proc/mounts").map_err(|_| "identity_unavailable")?;
    parse_running_identity(&release, &board, &mounts)
}

fn identity_still_current(
    original: &RunningIdentity,
    observed: Result<RunningIdentity, &'static str>,
) -> bool {
    observed.as_ref() == Ok(original)
}

pub(super) async fn list_current_channel(core: &Arc<CoreManager>, page: usize) -> Value {
    if !crate::platform::detect_platform().is_openwrt() {
        return unavailable("unsupported_platform");
    }
    if page > 1 {
        return json!([]);
    }
    // Scope the guard to the existing daemon; release it on every return or cancellation.
    let Some(_guard) = try_begin_check(&CATALOG_IN_FLIGHT) else {
        return unavailable("catalog_busy");
    };
    let identity = match read_running_identity() {
        Ok(identity) => identity,
        Err(reason) => return unavailable(reason),
    };
    let target = identity.target.as_str();
    let version = identity.version.as_str();
    let installed = identity.revision.as_str();
    let filesystem = identity.filesystem;
    let Some(installed_number) = revision_number(installed) else {
        return unavailable("unsupported_identity");
    };
    let proxy = super::resolve_component_proxy(core).await;
    // One deadline for both metadata requests. Never fetch firmware bytes.
    let response = tokio::time::timeout(Duration::from_secs(12), async {
        let candidate_version = if version == "SNAPSHOT" {
            version.to_string()
        } else {
            let versions = fetch_metadata(
                core,
                "https://downloads.openwrt.org/.versions.json",
                proxy.as_deref(),
            )
            .await?;
            select_stable_version(&versions, version)
                .ok_or("unsupported_stable_series")?
                .to_string()
        };
        let directory =
            metadata_directory(&candidate_version, target).ok_or("unsupported_identity")?;
        let url = format!("{directory}/profiles.json");
        let metadata = fetch_metadata(core, &url, proxy.as_deref()).await?;
        Ok::<_, &'static str>((candidate_version, directory, metadata))
    })
    .await;
    let (candidate_version, directory, metadata) = match response {
        Ok(Ok(value)) => value,
        Ok(Err(reason)) => return unavailable(reason),
        Err(_) => return unavailable("catalog_fetch_failed"),
    };
    let Some(image) = select_image(
        &metadata,
        &identity.board,
        target,
        &candidate_version,
        filesystem,
    ) else {
        return unavailable("no_compatible_image");
    };
    let Some(candidate_number) = revision_number(image.revision) else {
        return unavailable("revision_invalid");
    };
    let newer_stable = version != "SNAPSHOT" && candidate_version != version;
    if candidate_number < installed_number
        || (candidate_number == installed_number && image.revision != installed)
        || (version != "SNAPSHOT" && !newer_stable && image.revision != installed)
        || (newer_stable && candidate_number <= installed_number)
    {
        return unavailable("revision_mismatch");
    }
    let tmpfs_available = observe_native_tmpfs().await;
    let available = std::fs::read_to_string("/proc/meminfo")
        .ok()
        .and_then(|raw| available_memory_bytes(&raw));
    // Recheck identity after all network and local observations.
    // These measurements are not a flash permit.
    if !identity_still_current(&identity, read_running_identity()) {
        return unavailable("identity_unavailable");
    }
    json!([{
        "tag": image.revision,
        "name": image.revision,
        "body": "",
        "html_url": directory,
        "prerelease": version == "SNAPSHOT",
        "installed_revision": installed,
        "installed_version": version,
        "candidate_version": candidate_version,
        "update_available": (version == "SNAPSHOT" && candidate_number > installed_number) || newer_stable,
        "catalog_scope": if version == "SNAPSHOT" { "current_snapshot" } else { "stable_series" },
        "metadata_checked_at": crate::store::unix_now_secs(),
        "experimental": true,
        "check_mode": "manual",
        "installable": false,
        "install_block_reason": "native_upgrade_not_qualified",
        "memory_observation": memory_observation(image.size, available, tmpfs_available),
        "compatible_image": {
            "profile": image.profile,
            "board": identity.board,
            "target": target,
            "version": image.version,
            "filesystem": filesystem,
            "name": image.filename,
            "sha256": image.sha256,
            "size": image.size,
            "url": format!("{directory}/{}", image.filename),
        }
    }])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(board: &str, target: &str, version: &str, filesystem: &str) -> Value {
        json!({
            "metadata_version": 1,
            "target": target,
            "version_number": version,
            "version_code": "r38616-8bd00e04f3",
            "profiles": {
                "example_profile": {
                    "supported_devices": [board],
                    "images": [{
                        "type": "sysupgrade",
                        "filesystem": filesystem,
                        "name": "example-sysupgrade.bin",
                        "sha256": "a".repeat(64),
                        "size": 1024
                    }]
                }
            }
        })
    }

    #[test]
    fn unavailable_catalog_cannot_be_treated_as_an_installable_image() {
        let response = unavailable("no_compatible_image");
        assert_eq!(response["reason"], "no_compatible_image");
        assert_eq!(response["experimental"], true);
        assert_eq!(response["check_mode"], "manual");
        assert_eq!(response["installable"], false);
        assert!(response.get("compatible_image").is_none());
    }

    #[test]
    fn only_one_catalogue_check_per_daemon_and_guard_releases() {
        let in_flight = AtomicBool::new(false);
        let guard = try_begin_check(&in_flight).unwrap();
        assert!(try_begin_check(&in_flight).is_none());
        drop(guard);
        assert!(try_begin_check(&in_flight).is_some());
        assert!(!in_flight.load(Ordering::SeqCst));
    }

    #[test]
    fn unknown_root_or_rom_does_not_inherit_valid_firmware_identity() {
        for mounts in [
            "/dev/root /rom squashfs ro 0 0\ntmpfs / tmpfs rw 0 0",
            "/dev/root / ext4 rw 0 0\ntmpfs /rom tmpfs rw 0 0",
            "/dev/root /rom squashfs ro 0 0\nother / unknown rw 0 0",
        ] {
            assert_eq!(root_filesystem(mounts), None);
        }
        assert_eq!(
            root_filesystem("/dev/root /rom squashfs ro 0 0\noverlay / overlayfs rw 0 0"),
            Some("squashfs")
        );
    }

    #[test]
    fn identity_change_during_catalogue_check_invalidates_result() {
        let release = "DISTRIB_ID='OpenWrt'\nDISTRIB_TARGET='test/generic'\nDISTRIB_RELEASE='SNAPSHOT'\nDISTRIB_REVISION='r38526-1234567'";
        let mounts = "/dev/root / ext4 rw 0 0";
        let original = parse_running_identity(release, "vendor,board", mounts).unwrap();
        assert!(identity_still_current(
            &original,
            parse_running_identity(release, "vendor,board", mounts),
        ));
        assert!(!identity_still_current(
            &original,
            parse_running_identity(release, "vendor,other", mounts),
        ));
        assert!(!identity_still_current(
            &original,
            parse_running_identity(
                &release.replace("r38526-1234567", "r38527-1234568"),
                "vendor,board",
                mounts,
            ),
        ));
        assert!(!identity_still_current(
            &original,
            parse_running_identity(release, "vendor,board", "/dev/root / squashfs ro 0 0",),
        ));
        assert!(!identity_still_current(
            &original,
            Err("identity_unavailable")
        ));
        assert!(parse_running_identity(release, "", mounts).is_err());
        assert!(parse_running_identity(release, "vendor,board\nother", mounts).is_err());
    }

    #[test]
    fn ambiguous_mounts_are_not_accepted_as_firmware_identity() {
        assert_eq!(
            root_filesystem("/dev/root / ext4 rw 0 0\noverlay / overlay rw 0 0"),
            None
        );
        assert_eq!(
            root_filesystem(
                "/dev/root /rom squashfs ro 0 0\n/dev/other /rom squashfs ro 0 0\noverlay / overlay rw 0 0"
            ),
            None
        );
        assert_eq!(root_filesystem("/dev/root /rom squashfs ro 0 0"), None);
    }

    #[test]
    fn firmware_memory_observation_is_not_install_authorization() {
        let meminfo = "MemTotal: 256000 kB\nMemAvailable: 100000 kB\n";
        assert_eq!(available_memory_bytes(meminfo), Some(102400000));
        for invalid in [
            "",
            "MemTotal: 100 kB\n",
            "MemTotal: 100 kB\nMemAvailable: 101 kB",
            "MemTotal: 100 kB\nMemAvailable: 10 MB",
            "MemTotal: 100 kB\nMemAvailable: 10 kB\nMemAvailable: 20 kB",
            "MemTotal: 18446744073709551615 kB\nMemAvailable: 1 kB",
        ] {
            assert_eq!(available_memory_bytes(invalid), None);
        }
        let unknown = memory_observation(1024, None, None);
        assert!(unknown["image_exceeds_available_ram"].is_null());
        assert!(unknown["image_exceeds_tmpfs_capacity"].is_null());
        for (available, exceeds) in [(0, true), (1024, true), (1025, false)] {
            let observation = memory_observation(1024, Some(available), Some(available));
            assert_eq!(observation["image_exceeds_available_ram"], exceeds);
            assert_eq!(observation["image_exceeds_tmpfs_capacity"], exceeds);
            assert_eq!(observation["native_handoff_verified"], false);
        }
        let mixed = memory_observation(1024, Some(2048), Some(512));
        assert_eq!(mixed["image_exceeds_available_ram"], false);
        assert_eq!(mixed["image_exceeds_tmpfs_capacity"], true);
        assert_eq!(mixed["native_handoff_verified"], false);
    }

    #[test]
    fn native_tmpfs_capacity_requires_exact_unambiguous_df_record() {
        let header = "Filesystem 1024-blocks Used Available Capacity Mounted on";
        let record = |row: &str| format!("{header}\n{row}\n");
        assert_eq!(
            tmpfs_available_bytes(&record("tmpfs 1024 256 768 25% /tmp")),
            Some(786432)
        );
        assert_eq!(
            tmpfs_available_bytes(&record("tmpfs 1024 1024 0 100% /tmp")),
            Some(0)
        );
        for row in [
            "tmpfs 1024 256 768 25% /",
            "tmpfs 1024 256 768 25% /tmp/other",
            "tmpfs 1024 256 1025 25% /tmp",
            "tmpfs 1024 256 900 25% /tmp",
            "tmpfs 1024 1025 0 100% /tmp",
            "tmpfs 1024 256 -1 25% /tmp",
            "tmpfs 0 0 0 0% /tmp",
            "tmpfs 1024 256 768 101% /tmp",
            "tmpfs 18446744073709551615 0 18446744073709551615 0% /tmp",
            "tmpfs 1024 256 768 25% /tmp\nother 1024 0 1024 0% /tmp",
        ] {
            assert_eq!(tmpfs_available_bytes(&record(row)), None);
        }
        assert_eq!(tmpfs_available_bytes(""), None);
    }

    #[test]
    fn stable_series_uses_only_advertised_supported_versions() {
        let mut versions = json!({
            "stable_version": "25.12.6",
            "oldstable_version": "24.10.8",
            "upcoming_version": "26.01.0-rc1",
            "versions_list": ["25.12.6", "25.12.5", "24.10.8", "23.05.6", "26.01.0-rc1"]
        });
        assert_eq!(select_stable_version(&versions, "25.12.5"), Some("25.12.6"));
        assert_eq!(select_stable_version(&versions, "25.12.6"), Some("25.12.6"));
        assert_eq!(select_stable_version(&versions, "24.10.1"), Some("24.10.8"));
        for installed in ["25.12.7", "23.05.6", "26.01.0", "25.12.0-rc1", "025.12.5"] {
            assert_eq!(select_stable_version(&versions, installed), None);
        }
        versions["stable_version"] = json!("25.12.10");
        assert_eq!(select_stable_version(&versions, "25.12.5"), None);
        versions["versions_list"]
            .as_array_mut()
            .unwrap()
            .push(json!("25.12.10"));
        assert_eq!(
            select_stable_version(&versions, "25.12.9"),
            Some("25.12.10")
        );
        versions["oldstable_version"] = json!("25.12.6");
        assert_eq!(select_stable_version(&versions, "25.12.5"), None);
    }

    #[test]
    fn exact_identity_is_not_board_specific() {
        for (board, target, version, filesystem) in [
            (
                "netcraze,nc-1012",
                "mediatek/filogic",
                "SNAPSHOT",
                "squashfs",
            ),
            (
                "bananapi,bpi-r3",
                "mediatek/filogic",
                "SNAPSHOT",
                "squashfs",
            ),
            (
                "tplink,archer-c7-v5",
                "ath79/generic",
                "25.12.6",
                "squashfs",
            ),
        ] {
            let metadata = fixture(board, target, version, filesystem);
            let image = select_image(&metadata, board, target, version, filesystem).unwrap();
            assert_eq!(image.profile, "example_profile");
            assert_eq!(image.size, 1024);
            assert_eq!(image.version, version);
        }
    }

    #[test]
    fn rejects_wrong_board_target_channel_and_filesystem() {
        let metadata = fixture("vendor,board", "test/generic", "SNAPSHOT", "squashfs");
        for (board, target, version, fs) in [
            ("vendor,board-other", "test/generic", "SNAPSHOT", "squashfs"),
            ("vendor,board", "test/other", "SNAPSHOT", "squashfs"),
            ("vendor,board", "test/generic", "25.12.6", "squashfs"),
            ("vendor,board", "test/generic", "SNAPSHOT", "ext4"),
        ] {
            assert!(select_image(&metadata, board, target, version, fs).is_none());
        }
    }

    #[test]
    fn rejects_ambiguous_profiles_images_and_missing_digest() {
        let original = fixture("vendor,board", "test/generic", "SNAPSHOT", "squashfs");
        let select = |value: &Value| {
            select_image(
                value,
                "vendor,board",
                "test/generic",
                "SNAPSHOT",
                "squashfs",
            )
            .is_some()
        };
        let mut metadata = original.clone();
        let profile = metadata["profiles"]["example_profile"].clone();
        metadata["profiles"]["other_profile"] = profile;
        assert!(!select(&metadata));
        let mut metadata = original.clone();
        let image = metadata["profiles"]["example_profile"]["images"][0].clone();
        metadata["profiles"]["example_profile"]["images"]
            .as_array_mut()
            .unwrap()
            .push(image);
        assert!(!select(&metadata));
        let mut metadata = original.clone();
        metadata["profiles"]["example_profile"]["images"][0]["sha256"] = Value::Null;
        assert!(!select(&metadata));
        let mut metadata = original;
        metadata["profiles"]["example_profile"]["images"][0]["name"] = json!("../bad.bin");
        assert!(!select(&metadata));
    }

    #[test]
    fn native_identity_uses_root_not_overlay_and_rejects_bad_paths() {
        assert_eq!(
            root_filesystem(
                "/dev/root /rom squashfs ro 0 0\n/dev/overlay /overlay ext4 rw 0 0\noverlay / overlay rw 0 0"
            ),
            Some("squashfs")
        );
        assert_eq!(root_filesystem("/dev/root / ext4 rw 0 0"), Some("ext4"));
        assert_eq!(root_filesystem("overlay / overlay rw 0 0"), None);
        assert!(metadata_directory("SNAPSHOT", "mediatek/filogic").is_some());
        assert!(metadata_directory("25.12.6", "ath79/generic").is_some());
        assert!(metadata_directory("SNAPSHOT", "../filogic").is_none());
        assert!(metadata_directory("../SNAPSHOT", "mediatek/filogic").is_none());
        assert_eq!(revision_number("r38616-8bd00e04f3"), Some(38616));
        assert_eq!(revision_number("r38616-invalid"), None);
    }
}
