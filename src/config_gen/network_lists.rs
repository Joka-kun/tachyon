//! Community-list normalization, ruleset token classification and device CIDR resolution.

use std::collections::HashSet;

pub(crate) fn is_low_ram_device() -> bool {
    #[cfg(target_os = "linux")]
    {
        if let Ok(meminfo) = std::fs::read_to_string("/proc/meminfo") {
            for line in meminfo.lines() {
                if let Some(rest) = line.strip_prefix("MemTotal:") {
                    let kb: u64 = rest
                        .split_whitespace()
                        .next()
                        .and_then(|s| s.parse().ok())
                        .unwrap_or(0);
                    return kb > 0 && kb < 256 * 1024;
                }
            }
        }
    }
    false
}

pub fn resolve_tachyon_list_canonical_name(raw: &str, low_ram: bool) -> String {
    let canonical = canonical_community_subnet_service(raw);
    if low_ram && canonical.eq_ignore_ascii_case("ru_blocked_all") {
        "ru_blocked".to_string()
    } else {
        canonical.to_ascii_lowercase()
    }
}

pub fn canonical_community_subnet_service(service: &str) -> &str {
    let key = service.trim();
    if key.eq_ignore_ascii_case("antifilter_community") {
        "antifilter"
    } else if key.eq_ignore_ascii_case("russia_inside") {
        "russia_inside"
    } else if key.eq_ignore_ascii_case("russia_outside") {
        "russia_outside"
    } else if key.eq_ignore_ascii_case("runetfreedom_blocked") {
        "ru_blocked"
    } else if key.eq_ignore_ascii_case("runetfreedom_blocked_all") {
        "ru_blocked_all"
    } else if key.eq_ignore_ascii_case("roscomvpn_whitelist") {
        "ru_whitelist"
    } else if key.eq_ignore_ascii_case("roscomvpn_ru") {
        "ru_domains"
    } else {
        key
    }
}

pub fn community_service_has_subnet_list(service: &str) -> bool {
    let canonical = canonical_community_subnet_service(service);
    const SUBNET_SERVICES: &[&str] = &[
        "twitter",
        "meta",
        "discord",
        "roblox",
        "telegram",
        "cloudflare",
        "hetzner",
        "ovh",
        "digitalocean",
        "cloudfront",
        "google_meet",
        "zoom_teams",
        "discord_voice",
        "callofduty",
        "game_backends",
        "cs2_dota2",
        "playstation",
        "doh_dot_dns",
        "vps_clouds",
        "et_spamhaus_block",
        "hagezi_tif_ip_block",
        "botnet_attackers_ip_block",
        "antifilter",
        "refilter",
        "ru_blocked",
        "ru_blocked_all",
        "ru_domains",
        "ru_whitelist",
        "fastly",
        "games_all",
        "geoip_cn",
        "geoip_ru",
        "geoip_us",
        "netflix",
        "origin",
        "pubg",
        "tor",
    ];
    SUBNET_SERVICES
        .iter()
        .any(|known| canonical.eq_ignore_ascii_case(known))
}

pub fn community_subnet_url(service: &str) -> Option<String> {
    if !community_service_has_subnet_list(service) {
        return None;
    }
    let canonical = canonical_community_subnet_service(service).to_ascii_lowercase();
    let base = std::env::var("TACHYON_LISTS_SUBNETS_URL")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| {
            "https://raw.githubusercontent.com/Dushnilin/tachyon-lists/main/release/subnets"
                .to_string()
        });
    Some(format!("{}/{canonical}.lst", base.trim_end_matches('/')))
}

pub fn is_remote_ruleset_url(token: &str) -> bool {
    let t = token.trim();
    !t.chars().any(char::is_whitespace)
        && (t
            .get(..7)
            .is_some_and(|prefix| prefix.eq_ignore_ascii_case("http://"))
            || t.get(..8)
                .is_some_and(|prefix| prefix.eq_ignore_ascii_case("https://")))
}

pub fn is_local_ruleset_path(token: &str) -> bool {
    let t = token.trim();
    if t.is_empty() || is_remote_ruleset_url(t) || t.contains("://") {
        return false;
    }
    let bytes = t.as_bytes();
    let has_win_drive = bytes.len() >= 3
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && (bytes[2] == b'/' || bytes[2] == b'\\');
    if t.starts_with('/')
        || t.starts_with("./")
        || t.starts_with("../")
        || t.starts_with("~/")
        || t.starts_with('\\')
        || t.starts_with(".\\")
        || t.starts_with("..\\")
        || has_win_drive
        || t.contains('/')
        || t.contains('\\')
    {
        return true;
    }
    if t.contains(':') {
        return false;
    }
    let last_seg = t.rsplit(['/', '\\']).next().unwrap_or(t);
    if let Some((stem, ext)) = last_seg.rsplit_once('.')
        && !stem.is_empty()
        && !ext.is_empty()
        && ext.chars().all(|c| c.is_ascii_alphanumeric())
    {
        return !t.chars().any(char::is_whitespace)
            || [
                "json", "srs", "trs", "tsr", "txt", "lst", "adblock", "hosts",
            ]
            .iter()
            .any(|known| ext.eq_ignore_ascii_case(known));
    }
    false
}

pub fn is_community_list_token(token: &str) -> bool {
    let t = token.trim();
    // The ASCII name alphabet already excludes URLs, paths and whitespace.
    !t.is_empty()
        && t.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
}

pub fn parse_valid_cidr_list(raw: &str) -> Vec<String> {
    let mut cidrs = Vec::new();
    for raw_line in raw.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(cidr) = parse_valid_cidr_token(line) {
            cidrs.push(cidr);
        }
    }
    cidrs
}

pub(super) fn parse_valid_cidr_token(raw: &str) -> Option<String> {
    let tok = raw.trim();
    if tok.is_empty() {
        return None;
    }
    if let Some((ip_part, prefix_part)) = tok.split_once('/') {
        let p: u8 = prefix_part.trim().parse().ok()?;
        let ip_clean = ip_part.trim();
        if ip_clean.parse::<std::net::Ipv4Addr>().is_ok() && p <= 32 {
            return Some(format!("{ip_clean}/{p}"));
        }
        if ip_clean.parse::<std::net::Ipv6Addr>().is_ok() && p <= 128 {
            return Some(format!("{ip_clean}/{p}"));
        }
        return None;
    }
    if let Ok(v4) = tok.parse::<std::net::Ipv4Addr>() {
        return Some(format!("{v4}/32"));
    }
    if let Ok(v6) = tok.parse::<std::net::Ipv6Addr>() {
        return Some(format!("{v6}/128"));
    }
    None
}

fn parse_mac_address(raw: &str) -> Option<[u8; 6]> {
    let mut octets = [0u8; 6];
    let mut parts = raw.trim().split(':');
    for octet in &mut octets {
        let part = parts.next()?;
        let bytes = part.as_bytes();
        if bytes.len() != 2 || !bytes.iter().all(u8::is_ascii_hexdigit) {
            return None;
        }
        *octet = u8::from_str_radix(part, 16).ok()?;
    }
    parts.next().is_none().then_some(octets)
}

struct ParsedDeviceTargets {
    macs: HashSet<[u8; 6]>,
    cidrs: HashSet<String>,
}

fn parse_device_targets(items: &[String]) -> ParsedDeviceTargets {
    let mut parsed = ParsedDeviceTargets {
        macs: HashSet::new(),
        cidrs: HashSet::with_capacity(items.len()),
    };
    for raw in items {
        let tok = raw.trim();
        if let Some(mac) = parse_mac_address(tok) {
            parsed.macs.insert(mac);
        } else if let Some(cidr) = parse_valid_cidr_token(tok) {
            parsed.cidrs.insert(cidr);
        }
    }
    parsed
}

fn resolve_parsed_device_targets(
    mut parsed: ParsedDeviceTargets,
    arp_content: &str,
    leases_content: &str,
) -> Vec<String> {
    if !parsed.macs.is_empty() {
        let mut ips = HashSet::new();
        for line in arp_content.lines().skip(1) {
            let mut fields = line.split_whitespace();
            let (Some(ip), Some(_hw_type), Some(flags), Some(mac)) =
                (fields.next(), fields.next(), fields.next(), fields.next())
            else {
                continue;
            };
            if flags == "0x0" {
                continue;
            }
            let Some(mac_key) = parse_mac_address(mac) else {
                continue;
            };
            if mac_key == [0; 6] || !parsed.macs.contains(&mac_key) {
                continue;
            }
            if let Ok(v4) = ip.parse::<std::net::Ipv4Addr>() {
                ips.insert(v4);
            }
        }
        for line in leases_content.lines() {
            let mut fields = line.split_whitespace();
            let (Some(_expires), Some(mac), Some(ip)) =
                (fields.next(), fields.next(), fields.next())
            else {
                continue;
            };
            let Some(mac_key) = parse_mac_address(mac) else {
                continue;
            };
            if !parsed.macs.contains(&mac_key) {
                continue;
            }
            if let Ok(v4) = ip.parse::<std::net::Ipv4Addr>() {
                ips.insert(v4);
            }
        }
        parsed.cidrs.extend(ips.into_iter().map(|ip| format!("{ip}/32")));
    }

    let mut out: Vec<String> = parsed.cidrs.into_iter().collect();
    out.sort();
    out
}

fn parse_device_targets(items: &[String]) -> (HashSet<[u8; 6]>, HashSet<String>) {
    let mut macs = HashSet::new();
    let mut cidrs = HashSet::with_capacity(items.len());
    for raw in items {
        let token = raw.trim();
        if let Some(mac) = parse_mac_address(token) {
            macs.insert(mac);
        } else if let Some(cidr) = parse_valid_cidr_token(token) {
            cidrs.insert(cidr);
        }
    }
    (macs, cidrs)
}

fn finish_device_target_cidrs(cidrs: HashSet<String>) -> Vec<String> {
    let mut out: Vec<String> = cidrs.into_iter().collect();
    out.sort();
    out
}

fn resolve_device_targets_from_tables(
    macs: HashSet<[u8; 6]>,
    mut cidrs: HashSet<String>,
    arp_content: &str,
    leases_content: &str,
) -> Vec<String> {
    if !macs.is_empty() {
        let mut ips = HashSet::new();
        for line in arp_content.lines().skip(1) {
            let mut fields = line.split_whitespace();
            let (Some(ip), Some(_hw_type), Some(flags), Some(mac)) =
                (fields.next(), fields.next(), fields.next(), fields.next())
            else {
                continue;
            };
            if flags == "0x0" {
                continue;
            }
            let Some(mac_key) = parse_mac_address(mac) else {
                continue;
            };
            if mac_key == [0; 6] || !macs.contains(&mac_key) {
                continue;
            }
            if let Ok(v4) = ip.parse::<std::net::Ipv4Addr>() {
                ips.insert(v4);
            }
        }
        for line in leases_content.lines() {
            let mut fields = line.split_whitespace();
            let (Some(_expires), Some(mac), Some(ip)) =
                (fields.next(), fields.next(), fields.next())
            else {
                continue;
            };
            let Some(mac_key) = parse_mac_address(mac) else {
                continue;
            };
            if !macs.contains(&mac_key) {
                continue;
            }
            if let Ok(v4) = ip.parse::<std::net::Ipv4Addr>() {
                ips.insert(v4);
            }
        }
        cidrs.extend(ips.into_iter().map(|ip| format!("{ip}/32")));
    }

    finish_device_target_cidrs(cidrs)
}

pub(super) fn resolve_device_targets_with_tables(
    items: &[String],
    arp_content: &str,
    leases_content: &str,
) -> Vec<String> {
    let (macs, cidrs) = parse_device_targets(items);
    resolve_device_targets_from_tables(macs, cidrs, arp_content, leases_content)
}

pub(super) fn resolve_device_targets_to_cidrs(items: &[String]) -> Vec<String> {
    // Parse once: the same normalized MAC/CIDR sets drive both the table-read decision
    // and the final lookup, avoiding a preliminary scan followed by a full reparse.
    let (macs, cidrs) = parse_device_targets(items);
    if macs.is_empty() {
        return finish_device_target_cidrs(cidrs);
    }
    let arp = std::fs::read_to_string("/proc/net/arp").unwrap_or_default();
    let leases = std::fs::read_to_string("/tmp/dhcp.leases").unwrap_or_default();
    resolve_device_targets_from_tables(macs, cidrs, &arp, &leases)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mac_parser_matches_existing_validation_and_normalizes_case() {
        for value in [
            "AA:BB:CC:DD:EE:FF",
            " aa:bb:cc:dd:ee:ff ",
            "00:11:22:33:44:55",
        ] {
            assert_eq!(
                parse_mac_address(value).is_some(),
                crate::store::is_mac_address(value),
                "{value:?}"
            );
        }
        assert_eq!(
            parse_mac_address(" AA:bb:CC:dd:EE:fF "),
            Some([0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff])
        );
        for value in [
            "",
            "AA-BB-CC-DD-EE-FF",
            "AA:BB:CC:DD:EE",
            "AA:BB:CC:DD:EE:FG",
            "AA:BB:CC:DD:EE:+F",
            "AA:BB:CC:DD:EE:FFF",
        ] {
            assert!(parse_mac_address(value).is_none(), "{value:?}");
        }
    }

    #[test]
    fn device_target_inputs_are_parsed_and_deduplicated_in_one_pass() {
        let items = [
            " AA:BB:CC:DD:EE:FF ",
            "aa:bb:cc:dd:ee:ff",
            "192.0.2.7",
            "192.0.2.7/32",
            "2001:db8::1",
        ]
        .map(str::to_string);

        let parsed = parse_device_targets(&items);
        assert_eq!(parsed.macs.len(), 1);
        assert!(parsed.macs.contains(&[0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff]));
        assert_eq!(parsed.cidrs.len(), 2);
        assert!(parsed.cidrs.contains("192.0.2.7/32"));
        assert!(parsed.cidrs.contains("2001:db8::1/128"));
    }

    #[test]
    fn device_target_parser_deduplicates_mac_and_cidr_inputs() {
        let items = [
            " AA:BB:CC:DD:EE:FF ".to_string(),
            "aa:bb:cc:dd:ee:ff".to_string(),
            "192.0.2.2".to_string(),
            "2001:db8::1".to_string(),
            "invalid".to_string(),
        ];
        let (macs, cidrs) = parse_device_targets(&items);
        assert_eq!(macs, HashSet::from([[0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff]]));
        assert_eq!(
            cidrs,
            HashSet::from([
                "192.0.2.2/32".to_string(),
                "2001:db8::1/128".to_string()
            ])
        );
    }

    #[test]
    fn device_targets_collect_only_requested_macs_and_unique_addresses() {
        let items = [
            " AA:BB:CC:DD:EE:FF ".to_string(),
            "aa:bb:cc:dd:ee:ff".to_string(),
            "11:22:33:44:55:66".to_string(),
            "192.0.2.2".to_string(),
            "2001:db8::1".to_string(),
        ];
        let arp = concat!(
            "IP address HW type Flags HW address Mask Device\n",
            "192.0.2.2 0x1 0x2 aa:bb:cc:dd:ee:ff * br-lan\n",
            "192.0.2.3 0x1 0x0 aa:bb:cc:dd:ee:ff * br-lan\n",
            "192.0.2.4 0x1 0x2 00:11:22:33:44:55 * br-lan\n",
            "192.0.2.2 0x1 0x2 11:22:33:44:55:66 * br-lan\n",
        );
        let leases = concat!(
            "0 AA:BB:CC:DD:EE:FF 192.0.2.5 host *\n",
            "0 aa:bb:cc:dd:ee:ff 192.0.2.2 host *\n",
            "0 00:11:22:33:44:55 192.0.2.6 host *\n",
            "0 aa:bb:cc:dd:ee:ff invalid host *\n",
        );
        assert_eq!(
            resolve_device_targets_with_tables(&items, arp, leases),
            vec!["192.0.2.2/32", "192.0.2.5/32", "2001:db8::1/128"]
        );
    }

    #[test]
    fn community_list_name_accepts_only_the_existing_ascii_alphabet() {
        for token in ["ru_blocked", "GOOGLE-AI", "123", " _- ", "aB9"] {
            assert!(is_community_list_token(token), "{token:?}");
        }
        for token in [
            "",
            "  ",
            "a b",
            "a.b",
            "/tmp/list",
            "a\\b",
            "https://example.com",
            "C:foo",
            "список",
            "a\u{2003}b",
        ] {
            assert!(!is_community_list_token(token), "{token:?}");
        }
    }

    #[test]
    fn canonical_list_aliases_preserve_low_ram_and_ascii_case_rules() {
        for (alias, canonical) in [
            (" RUSSIA_INSIDE ", "russia_inside"),
            ("RUSSIA_OUTSIDE", "russia_outside"),
            ("ROSCOMVPN_RU", "ru_domains"),
            ("RUNETFREEDOM_BLOCKED", "ru_blocked"),
            ("ANTIFILTER_COMMUNITY", "antifilter"),
            ("ROSCOMVPN_WHITELIST", "ru_whitelist"),
            (" Custom_List ", "custom_list"),
            ("ÉXAMPLE", "Éxample"),
        ] {
            assert_eq!(resolve_tachyon_list_canonical_name(alias, false), canonical);
            assert_eq!(resolve_tachyon_list_canonical_name(alias, true), canonical);
        }
        for alias in ["RUNETFREEDOM_BLOCKED_ALL", " RU_BLOCKED_ALL "] {
            assert_eq!(
                resolve_tachyon_list_canonical_name(alias, false),
                "ru_blocked_all"
            );
            assert_eq!(
                resolve_tachyon_list_canonical_name(alias, true),
                "ru_blocked"
            );
        }
    }
}
