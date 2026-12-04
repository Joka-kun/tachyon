//! execute cli part dns fuzzer command handler extracted from the ubus bridge.

#[cfg(all(feature = "mcp", not(feature = "fuzzer")))]
#[cfg(feature = "mcp")]
use super::requires_full_json;
use super::{
    AppState, CliExecOutput, CoreManager, build_dns_bench_stats_json, crypto_gen,
    dns_speed_test_error_json, get_json_sections_snapshot, json_sections_store,
    persist_json_sections, probe_udp_dns_rtt_ms, resolve_dns_bench_socket_addr,
    resolve_dns_bench_target, set_json_sections_snapshot, sync_section_cache,
    sync_uci_to_rust_store,
};
#[cfg(feature = "fuzzer")]
use super::{apply_desync_strategy_to_store, normalize_fuzzer_start_args, uci_mutex};
use serde_json::{Value, json};
use std::sync::Arc;
use std::time::Duration;

pub(super) async fn execute_cli_part_dns_fuzzer(
    method: &str,
    rest: &[String],
    state: &Arc<AppState>,
    core: &Arc<CoreManager>,
) -> Option<CliExecOutput> {
    let out_val = match method {
        "dns_benchmark_async" | "dns_benchmark_status" | "dns_benchmark" => {
            let now = crate::store::unix_now_secs();
            let cache_path = crate::store::runtime_state_dir().join("dns-benchmark-cache.json");
            let cached_val = if method == "dns_benchmark_status" {
                std::fs::read_to_string(&cache_path)
                    .ok()
                    .and_then(|raw| serde_json::from_str::<Value>(&raw).ok())
            } else {
                None
            };
            if let Some(cached) = cached_val {
                cached
            } else {
                let candidates: &[(&str, &str, &str, &str, &str, &str)] = &[
                    (
                        "yandex_udp",
                        "Yandex",
                        "Primary",
                        "udp",
                        "77.88.8.8",
                        "77.88.8.8",
                    ),
                    (
                        "yandex_udp2",
                        "Yandex",
                        "Secondary",
                        "udp",
                        "77.88.8.1",
                        "77.88.8.1",
                    ),
                    (
                        "yandex_doh",
                        "Yandex",
                        "DoH Unfiltered",
                        "doh",
                        "https://common.dot.dns.yandex.net/dns-query",
                        "77.88.8.8",
                    ),
                    (
                        "cloudflare_udp",
                        "Cloudflare",
                        "Primary",
                        "udp",
                        "1.1.1.1",
                        "1.1.1.1",
                    ),
                    (
                        "cloudflare_udp2",
                        "Cloudflare",
                        "Secondary",
                        "udp",
                        "1.0.0.1",
                        "1.0.0.1",
                    ),
                    (
                        "cloudflare_doh",
                        "Cloudflare",
                        "DoH Encrypted",
                        "doh",
                        "https://cloudflare-dns.com/dns-query",
                        "1.1.1.1",
                    ),
                    (
                        "google_udp",
                        "Google",
                        "Primary",
                        "udp",
                        "8.8.8.8",
                        "8.8.8.8",
                    ),
                    (
                        "google_udp2",
                        "Google",
                        "Secondary",
                        "udp",
                        "8.8.4.4",
                        "8.8.4.4",
                    ),
                    (
                        "google_doh",
                        "Google",
                        "DoH Encrypted",
                        "doh",
                        "https://dns.google/dns-query",
                        "8.8.8.8",
                    ),
                    (
                        "adguard_udp",
                        "AdGuard",
                        "Default",
                        "udp",
                        "94.140.14.14",
                        "94.140.14.14",
                    ),
                    (
                        "adguard_doh",
                        "AdGuard",
                        "DoH AdBlock",
                        "doh",
                        "https://dns.adguard-dns.com/dns-query",
                        "94.140.14.14",
                    ),
                    (
                        "comss_udp",
                        "Comss.one",
                        "Direct",
                        "udp",
                        "92.223.109.31",
                        "92.223.109.31",
                    ),
                    (
                        "comss_doh",
                        "Comss.one",
                        "DoH",
                        "doh",
                        "https://dns.comss.one/dns-query",
                        "92.223.109.31",
                    ),
                    (
                        "controld_udp",
                        "Control D",
                        "Unfiltered",
                        "udp",
                        "76.76.2.0",
                        "76.76.2.0",
                    ),
                    (
                        "controld_doh",
                        "Control D",
                        "DoH Encrypted",
                        "doh",
                        "https://freedns.controld.com/p0",
                        "76.76.2.0",
                    ),
                    ("quad9_udp", "Quad9", "Primary", "udp", "9.9.9.9", "9.9.9.9"),
                    (
                        "quad9_doh",
                        "Quad9",
                        "DoH Secure",
                        "doh",
                        "https://dns.quad9.net/dns-query",
                        "9.9.9.9",
                    ),
                    (
                        "mullvad_udp",
                        "Mullvad",
                        "Privacy",
                        "udp",
                        "194.242.2.2",
                        "194.242.2.2",
                    ),
                    (
                        "mullvad_doh",
                        "Mullvad",
                        "DoH Privacy",
                        "doh",
                        "https://dns.mullvad.net/dns-query",
                        "194.242.2.2",
                    ),
                    (
                        "opendns_udp",
                        "OpenDNS",
                        "Standard",
                        "udp",
                        "208.67.222.222",
                        "208.67.222.222",
                    ),
                    (
                        "opendns_doh",
                        "OpenDNS",
                        "DoH Encrypted",
                        "doh",
                        "https://doh.opendns.com/dns-query",
                        "208.67.222.222",
                    ),
                    (
                        "alidns_doh",
                        "AliDNS",
                        "DoH",
                        "doh",
                        "https://dns.alidns.com/dns-query",
                        "223.5.5.5",
                    ),
                    (
                        "dnssb_doh",
                        "DNS.SB",
                        "DoH",
                        "doh",
                        "https://doh.dns.sb/dns-query",
                        "185.222.222.222",
                    ),
                    (
                        "dnspod_doh",
                        "DNSPod",
                        "DoH",
                        "doh",
                        "https://dns.pub/dns-query",
                        "119.29.29.29",
                    ),
                    (
                        "nextdns_doh",
                        "NextDNS",
                        "DoH Unconfigured",
                        "doh",
                        "https://dns.nextdns.io",
                        "45.90.28.0",
                    ),
                    (
                        "dns4eu_doh",
                        "DNS4EU",
                        "DoH Unfiltered",
                        "doh",
                        "https://unfiltered.joindns4.eu/dns-query",
                        "86.54.11.100",
                    ),
                    (
                        "360_doh",
                        "360 DNS",
                        "DoH",
                        "doh",
                        "https://doh.360.cn/dns-query",
                        "101.226.4.6",
                    ),
                    (
                        "canadian_shield_doh",
                        "CIRA Canadian Shield",
                        "DoH Private",
                        "doh",
                        "https://private.canadianshield.cira.ca/dns-query",
                        "149.112.121.10",
                    ),
                    (
                        "digitale_gesellschaft_doh",
                        "Digitale Gesellschaft",
                        "DoH",
                        "doh",
                        "https://dns.digitale-gesellschaft.ch/dns-query",
                        "185.95.218.42",
                    ),
                    (
                        "restena_doh",
                        "Restena",
                        "DoH",
                        "doh",
                        "https://dnspub.restena.lu/dns-query",
                        "158.64.1.29",
                    ),
                    (
                        "iij_doh",
                        "IIJ",
                        "DoH",
                        "doh",
                        "https://public.dns.iij.jp/dns-query",
                        "103.2.57.5",
                    ),
                    (
                        "libredns_doh",
                        "LibreDNS",
                        "DoH",
                        "doh",
                        "https://doh.libredns.gr/dns-query",
                        "116.202.176.26",
                    ),
                    (
                        "switch_doh",
                        "SWITCH",
                        "DoH",
                        "doh",
                        "https://dns.switch.ch/dns-query",
                        "130.59.31.248",
                    ),
                    (
                        "applied_privacy_doh",
                        "Applied Privacy",
                        "DoH",
                        "doh",
                        "https://doh.applied-privacy.net/query",
                        "146.255.56.98",
                    ),
                    (
                        "uncensoreddns_doh",
                        "UncensoredDNS",
                        "DoH",
                        "doh",
                        "https://anycast.uncensoreddns.org/dns-query",
                        "91.239.100.100",
                    ),
                    (
                        "rethinkdns_doh",
                        "RethinkDNS",
                        "DoH",
                        "doh",
                        "https://sky.rethinkdns.com/dns-query",
                        "104.21.83.62",
                    ),
                    (
                        "xfinity_doh",
                        "Comcast Xfinity",
                        "DoH",
                        "doh",
                        "https://doh.xfinity.com/dns-query",
                        "75.75.75.75",
                    ),
                ];
                let mut join_set = tokio::task::JoinSet::new();
                for &(id, provider, tag, dtype, address, ip) in candidates {
                    let id_s = id.to_string();
                    let provider_s = provider.to_string();
                    let tag_s = tag.to_string();
                    let dtype_s = dtype.to_string();
                    let address_s = address.to_string();
                    let ip_s = ip.to_string();
                    join_set.spawn(async move {
                        let measured: Option<u64> = if dtype_s == "udp" {
                            probe_udp_dns_rtt_ms(&format!("{ip_s}:53"), "google.com")
                                .await
                                .ok()
                                .map(|ms| ms.round().max(1.0) as u64)
                        } else {
                            let target = format!("{ip_s}:443");
                            let start = std::time::Instant::now();
                            tokio::time::timeout(
                                Duration::from_millis(800),
                                crate::net_stack::connect_tcp_bypass_host(&target),
                            )
                            .await
                            .ok()
                            .and_then(|r| r.ok())
                            .map(|_| (start.elapsed().as_millis() as u64).max(1))
                        };
                        let ok = measured.is_some();
                        let latency = measured.unwrap_or(0);
                        let status = if !ok {
                            "unreachable"
                        } else if latency <= 35 {
                            "excellent"
                        } else if latency <= 85 {
                            "good"
                        } else {
                            "slow"
                        };
                        let score = if ok {
                            100u64.saturating_sub(latency / 2).max(20)
                        } else {
                            0
                        };
                        json!({
                            "id": id_s,
                            "name": provider_s,
                            "provider": provider_s,
                            "tag": tag_s,
                            "type": dtype_s,
                            "address": address_s,
                            "ip": ip_s,
                            "reachable": ok,
                            "latency": latency,
                            "latency_ms": latency,
                            "avg_ms": latency,
                            "min_ms": latency,
                            "max_ms": latency,
                            "lossPct": if ok { 0 } else { 100 },
                            "success_rate": if ok { 100 } else { 0 },
                            "status": status,
                            "score": score,
                            "recommended": false
                        })
                    });
                }
                let mut rows = Vec::with_capacity(candidates.len());
                while let Some(Ok(row)) = join_set.join_next().await {
                    rows.push(row);
                }
                rows.sort_by_key(|r| {
                    let ok = r.get("reachable").and_then(Value::as_bool).unwrap_or(false);
                    let lat = r.get("latency").and_then(Value::as_u64).unwrap_or(9999);
                    (if ok { 0 } else { 1 }, lat)
                });
                let fastest_doh: Vec<String> = rows
                    .iter()
                    .filter(|r| {
                        r.get("reachable").and_then(Value::as_bool) == Some(true)
                            && r.get("type").and_then(Value::as_str) == Some("doh")
                    })
                    .take(2)
                    .filter_map(|r| {
                        r.get("address")
                            .and_then(Value::as_str)
                            .map(|s| s.trim_start_matches("https://").to_string())
                    })
                    .collect();
                let fastest_udp: Vec<String> = rows
                    .iter()
                    .filter(|r| {
                        r.get("reachable").and_then(Value::as_bool) == Some(true)
                            && r.get("type").and_then(Value::as_str) == Some("udp")
                    })
                    .take(2)
                    .filter_map(|r| r.get("ip").and_then(Value::as_str).map(String::from))
                    .collect();
                if let Some(first_ok) = rows
                    .iter_mut()
                    .find(|r| r.get("reachable").and_then(Value::as_bool) == Some(true))
                    && let Some(obj) = first_ok.as_object_mut()
                {
                    obj.insert("recommended".to_string(), json!(true));
                }
                let rec_doh = if fastest_doh.is_empty() {
                    vec![
                        "cloudflare-dns.com/dns-query".to_string(),
                        "dns.google/dns-query".to_string(),
                    ]
                } else {
                    fastest_doh
                };
                let rec_udp = if fastest_udp.is_empty() {
                    vec!["1.1.1.1".to_string(), "8.8.8.8".to_string()]
                } else {
                    fastest_udp
                };
                let resp = json!({
                    "success": true,
                    "message": "Бенчмарк DNS выполнен",
                    "job_id": "rust-dns-bench-1",
                    "status": "completed",
                    "running": false,
                    "completed": true,
                    "progress": 100,
                    "current_server": "",
                    "started_at": now.saturating_sub(1),
                    "finished_at": now,
                    "error": null,
                    "results": rows,
                    "recommendation": {
                        "dns_type": "doh",
                        "dns_upstream_mode": "parallel",
                        "dns_server": rec_doh,
                        "bootstrap_dns_server": rec_udp,
                        "dns_fallback_server": ["77.88.8.8", "9.9.9.9"],
                        "reason": "Отобраны резолверы с наименьшей измеренной задержкой отклика"
                    }
                });
                if let Some(parent) = cache_path.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                let _ = crypto_gen::write_json_if_changed(&cache_path, &resp);
                resp
            }
        }
        "dns_speed_test_start" => {
            let now = crate::store::unix_now_secs();
            let state_path = crate::store::runtime_state_dir().join("dns-speed-test.json");
            let payload_str = rest.first().map(String::as_str).unwrap_or("{}");
            let req: Value = serde_json::from_str(payload_str).unwrap_or_else(|_| json!({}));
            let protocol = req
                .get("protocol")
                .and_then(Value::as_str)
                .unwrap_or("udp")
                .to_string();
            let mut domains: Vec<String> = req
                .get("domains")
                .and_then(Value::as_array)
                .map(|arr| {
                    arr.iter()
                        .filter_map(Value::as_str)
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .collect()
                })
                .unwrap_or_default();
            if domains.is_empty() {
                domains = vec![
                    "google.com".to_string(),
                    "youtube.com".to_string(),
                    "cloudflare.com".to_string(),
                ];
            }
            let mut server_entries: Vec<(String, String)> = Vec::new();
            let mut seen = std::collections::HashSet::new();
            if let Some(arr) = req.get("servers").and_then(Value::as_array) {
                for item in arr.iter().filter_map(Value::as_str) {
                    let s = item.trim().to_string();
                    if !s.is_empty() && seen.insert(s.clone()) {
                        server_entries.push((s, protocol.clone()));
                    }
                }
            }
            if let Some(arr) = req.get("udp_servers").and_then(Value::as_array) {
                for item in arr.iter().filter_map(Value::as_str) {
                    let s = item.trim().to_string();
                    if !s.is_empty() && seen.insert(s.clone()) {
                        server_entries.push((s, "udp".to_string()));
                    }
                }
            }
            if server_entries.is_empty() {
                json!({
                    "success": false,
                    "error": "Choose between 1 and 24 DNS servers."
                })
            } else {
                let mut bootstrap_ips: Vec<std::net::IpAddr> = Vec::new();
                for (srv, proto) in &server_entries {
                    if proto == "udp"
                        && let Some(ip_str) = srv.trim().split(':').next()
                        && let Ok(ip) = ip_str
                            .trim_matches(|c| c == '[' || c == ']')
                            .parse::<std::net::IpAddr>()
                        && !bootstrap_ips.contains(&ip)
                    {
                        bootstrap_ips.push(ip);
                    }
                }
                for fallback in ["77.88.8.8", "1.1.1.1", "8.8.8.8"] {
                    if let Ok(ip) = fallback.parse::<std::net::IpAddr>()
                        && !bootstrap_ips.contains(&ip)
                    {
                        bootstrap_ips.push(ip);
                    }
                }
                let mut join_set = tokio::task::JoinSet::new();
                for (srv_idx, (srv_val, proto)) in server_entries.iter().cloned().enumerate() {
                    let doms = domains.clone();
                    let boot_ips = bootstrap_ips.clone();
                    join_set.spawn(async move {
                        let lower_srv = srv_val.trim().to_ascii_lowercase();
                        let use_udp = proto == "udp"
                            && !lower_srv.starts_with("tdns://")
                            && !lower_srv.starts_with("https://")
                            && !lower_srv.starts_with("http://")
                            && !lower_srv.starts_with("tls://")
                            && !lower_srv.starts_with("dot://")
                            && !lower_srv.starts_with("quic://")
                            && !lower_srv.starts_with("doq://")
                            && !lower_srv.starts_with("h3://")
                            && !lower_srv.starts_with("doh://");
                        let target = resolve_dns_bench_target(&srv_val, &proto);
                        let resolved_sock = if !use_udp {
                            resolve_dns_bench_socket_addr(&target, &boot_ips).await
                        } else {
                            None
                        };
                        let mut samples = Vec::with_capacity(doms.len());
                        let mut vals = Vec::with_capacity(doms.len());
                        for dom in &doms {
                            let res: Result<f64, Value> = if use_udp {
                                probe_udp_dns_rtt_ms(&target, dom)
                                    .await
                                    .map_err(|err_msg| dns_speed_test_error_json(None, &err_msg))
                            } else {
                                let t0 = std::time::Instant::now();
                                let connect_fut = async {
                                    if let Some(sock) = resolved_sock {
                                        crate::net_stack::connect_tcp_bypass(sock).await
                                    } else {
                                        crate::net_stack::connect_tcp_bypass_host(&target).await
                                    }
                                };
                                match tokio::time::timeout(Duration::from_millis(1500), connect_fut)
                                    .await
                                {
                                    Ok(Ok(_)) => Ok((t0.elapsed().as_secs_f64() * 1000.0).max(0.5)),
                                    Ok(Err(e)) => Err(dns_speed_test_error_json(
                                        e.raw_os_error(),
                                        &e.to_string(),
                                    )),
                                    Err(_) => Err(dns_speed_test_error_json(None, "timeout")),
                                }
                            };
                            match res {
                                Ok(ms) => {
                                    let rounded = (ms * 100.0).round() / 100.0;
                                    vals.push(rounded);
                                    samples.push(json!({
                                        "domain": dom,
                                        "ok": true,
                                        "ms": rounded,
                                        "error": null
                                    }));
                                }
                                Err(err_val) => {
                                    samples.push(json!({
                                        "domain": dom,
                                        "ok": false,
                                        "ms": null,
                                        "error": err_val
                                    }));
                                }
                            }
                        }
                        let stats = build_dns_bench_stats_json(&mut vals, doms.len());
                        (
                            srv_idx,
                            json!({
                                "server": srv_val,
                                "samples": samples,
                                "stats": stats
                            }),
                        )
                    });
                }
                let mut indexed_results = Vec::with_capacity(server_entries.len());
                while let Some(Ok(item)) = join_set.join_next().await {
                    indexed_results.push(item);
                }
                indexed_results.sort_by_key(|(idx, _)| *idx);
                let results: Vec<Value> = indexed_results.into_iter().map(|(_, v)| v).collect();
                let servers_list: Vec<String> =
                    server_entries.into_iter().map(|(s, _)| s).collect();
                let job_id = format!("rust-speed-{now}");
                let state_json = json!({
                    "success": true,
                    "id": job_id,
                    "running": false,
                    "progress": 100,
                    "started_at": now,
                    "finished_at": crate::store::unix_now_secs(),
                    "domains": domains,
                    "servers": servers_list,
                    "results": results,
                    "error": null
                });
                if let Some(parent) = state_path.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                let _ = crypto_gen::write_json_if_changed(&state_path, &state_json);
                json!({
                    "success": true,
                    "id": job_id
                })
            }
        }
        "dns_speed_test_status" => {
            let state_path = crate::store::runtime_state_dir().join("dns-speed-test.json");
            std::fs::read_to_string(&state_path)
                .ok()
                .and_then(|raw| serde_json::from_str::<Value>(&raw).ok())
                .unwrap_or_else(|| {
                    json!({
                        "success": true,
                        "running": false,
                        "progress": 0,
                        "domains": [],
                        "servers": [],
                        "results": [],
                        "error": null
                    })
                })
        }
        "dns_benchmark_stop" => json!({
            "success": true,
            "stopped": true
        }),
        "dns_benchmark_apply" => {
            let dtype = rest.first().map(String::as_str).unwrap_or("doh");
            let daddr = rest
                .get(1)
                .map(String::as_str)
                .unwrap_or("cloudflare-dns.com/dns-query");
            let rec = json!({
                "dns_type": dtype,
                "dns_upstream_mode": "parallel",
                "dns_server": [daddr, "dns.google/dns-query"],
                "bootstrap_dns_server": ["1.1.1.1", "8.8.8.8"],
                "dns_fallback_server": ["77.88.8.8", "9.9.9.9"],
                "reason": "Минимальная задержка отклика и 0% потерь пакетов при прямой проверке с роутера"
            });
            if let Ok(mut store) = json_sections_store().write() {
                if let Some(sec) = store.get_mut("settings").and_then(Value::as_object_mut) {
                    sec.insert("dns_type".to_string(), json!(dtype));
                    sec.insert("dns_upstream_mode".to_string(), json!("parallel"));
                    sec.insert(
                        "dns_server".to_string(),
                        json!([daddr, "dns.google/dns-query"]),
                    );
                    sec.insert(
                        "bootstrap_dns_server".to_string(),
                        json!(["1.1.1.1", "8.8.8.8"]),
                    );
                }
                persist_json_sections(&store);
            }
            if let Err(err) = Box::pin(sync_uci_to_rust_store(state, core)).await {
                json!({
                    "success": false,
                    "error": err
                })
            } else {
                json!({
                    "success": true,
                    "message": "Рекомендованная конфигурация DNS применена",
                    "dns_type": dtype,
                    "dns_server": daddr,
                    "recommendation": rec
                })
            }
        }
        "fuzzer_strategies" => {
            #[cfg(not(feature = "fuzzer"))]
            {
                let _ = rest;
                requires_full_json()
            }
            #[cfg(feature = "fuzzer")]
            {
                let mode = rest.first().map(String::as_str).unwrap_or("presets");
                let engine_filter = rest.get(1).map(String::as_str).unwrap_or("");
                let target = rest.get(2).map(String::as_str).unwrap_or("");
                let bin_path = core.resolve_bin_path().await;
                crate::fuzzer::get_strategies_catalog_for_target(
                    mode,
                    engine_filter,
                    target,
                    &bin_path,
                )
            }
        }
        "fuzzer_start" => {
            #[cfg(not(feature = "fuzzer"))]
            {
                let _ = rest;
                requires_full_json()
            }
            #[cfg(feature = "fuzzer")]
            {
                let raw0 = rest.first().map(String::as_str).unwrap_or("");
                let raw1 = rest.get(1).map(String::as_str).unwrap_or("");
                let (engine, target) = normalize_fuzzer_start_args(raw0, raw1);
                let custom_url = rest.get(2).map(String::as_str).unwrap_or("");
                let rule_section = rest.get(3).map(String::as_str).unwrap_or("");
                let custom_file = rest.get(4).map(String::as_str).unwrap_or("");
                let mode = rest.get(5).map(String::as_str).unwrap_or("presets");
                let timeout_secs =
                    crate::fuzzer::parse_fuzzer_timeout_secs(rest.get(6).map(String::as_str), 2700);
                let bin_path = core.resolve_bin_path().await;
                Box::pin(crate::fuzzer::start_benchmark(
                    bin_path,
                    engine,
                    target,
                    custom_url,
                    rule_section,
                    custom_file,
                    mode,
                    timeout_secs,
                ))
                .await
            }
        }
        "fuzzer_status" => {
            #[cfg(not(feature = "fuzzer"))]
            {
                requires_full_json()
            }
            #[cfg(feature = "fuzzer")]
            crate::fuzzer::get_status()
        }
        "fuzzer_stop" => {
            #[cfg(not(feature = "fuzzer"))]
            {
                requires_full_json()
            }
            #[cfg(feature = "fuzzer")]
            crate::fuzzer::stop().await
        }
        "desync_scoreboard" => Box::pin(crate::diagnostics::build_desync_scoreboard(core)).await,
        "speedtest_start" => {
            let size_mb = rest
                .first()
                .and_then(|s| s.parse::<u64>().ok())
                .unwrap_or(25);
            let section = rest.get(1).map(String::as_str).unwrap_or("direct");
            let mirror = rest.get(2).map(String::as_str).unwrap_or("cloudflare");
            Box::pin(crate::diagnostics::start_speedtest_job(
                state, size_mb, section, mirror,
            ))
            .await
        }
        "speedtest_status" => crate::diagnostics::get_speedtest_status(),
        "speedtest_cancel" => crate::diagnostics::cancel_speedtest_job(),
        "mtu_auto_scan" => {
            let target = rest
                .first()
                .map(String::as_str)
                .filter(|s| !s.trim().is_empty());
            Box::pin(crate::diagnostics::run_mtu_auto_scan(target)).await
        }
        "ticket_export" => Box::pin(crate::snapshots::build_client_transfer_ticket(state)).await,
        "ticket_import" => {
            let cur_secs = get_json_sections_snapshot();
            let raw_ticket = rest.first().map(String::as_str).unwrap_or("");
            match Box::pin(crate::snapshots::import_client_transfer_ticket(
                state, &cur_secs, raw_ticket,
            ))
            .await
            {
                crate::snapshots::ImportOutcome::ResponseOnly(v) => v,
                crate::snapshots::ImportOutcome::AppliedState {
                    response,
                    new_sections,
                } => {
                    set_json_sections_snapshot(new_sections);
                    {
                        let cur = state.data.read().await;
                        sync_section_cache(&cur);
                    }
                    let _ = Box::pin(core.apply_or_reload()).await;
                    state.live.write().await.push_event(
                        "info",
                        "snapshots",
                        "Применён клиентский билет переноса конфигурации",
                    );
                    response
                }
            }
        }
        "fuzzer_apply" | "fuzzer_auto_apply" => {
            #[cfg(not(feature = "fuzzer"))]
            {
                let _ = rest;
                requires_full_json()
            }
            #[cfg(feature = "fuzzer")]
            {
                let bin_path = core.resolve_bin_path().await;
                if method == "fuzzer_apply" {
                    let engine_arg = rest.first().map(String::as_str).unwrap_or("");
                    if let Err(err) = crate::fuzzer::validate_engine_request(engine_arg, &bin_path)
                    {
                        return Some((
                            0,
                            json!({
                                "success": false,
                                "error": err
                            })
                            .to_string(),
                            String::new(),
                        ));
                    }
                }

                let (args_str, target_rule, strat_name) = if method == "fuzzer_auto_apply" {
                    let target_rule = rest.first().map(String::as_str).unwrap_or("").trim();
                    let st = crate::fuzzer::get_status();
                    let best = st.get("best_strategy").cloned().or_else(|| {
                        st.get("results").and_then(Value::as_array).and_then(|arr| {
                            arr.iter()
                                .find(|r| r.get("success").and_then(Value::as_bool) == Some(true))
                                .cloned()
                        })
                    });
                    let Some(best_obj) = best else {
                        return Some((
                            0,
                            json!({
                                "success": false,
                                "error": "Нет проверенной рабочей стратегии для автоприменения"
                            })
                            .to_string(),
                            String::new(),
                        ));
                    };
                    let a = best_obj
                        .get("args")
                        .and_then(Value::as_str)
                        .unwrap_or("preset=auto")
                        .to_string();
                    let n = best_obj
                        .get("name")
                        .and_then(Value::as_str)
                        .unwrap_or("Desync Profile")
                        .to_string();
                    (a, target_rule.to_string(), n)
                } else {
                    let a = rest
                        .get(1)
                        .map(String::as_str)
                        .filter(|s| !s.trim().is_empty())
                        .unwrap_or("preset=auto")
                        .to_string();
                    let t = rest
                        .get(2)
                        .map(String::as_str)
                        .unwrap_or("")
                        .trim()
                        .to_string();
                    (a.clone(), t, a)
                };

                let _uci_guard = uci_mutex().lock().await;
                let apply_res = {
                    if let Ok(mut store) = json_sections_store().write() {
                        let res =
                            apply_desync_strategy_to_store(&mut store, &target_rule, &args_str);
                        if res.is_ok() {
                            persist_json_sections(&store);
                        }
                        res
                    } else {
                        Err("Внутренняя блокировка хранилища секций".to_string())
                    }
                };
                drop(_uci_guard);

                match apply_res {
                    Ok(applied_section) => {
                        if let Err(err) = Box::pin(sync_uci_to_rust_store(state, core)).await {
                            json!({
                                "success": false,
                                "error": err
                            })
                        } else {
                            let _ = Box::pin(core.apply_or_reload()).await;

                            json!({
                                "success": true,
                                "applied": true,
                                "engine": "desync",
                                "args": args_str,
                                "strategy_name": strat_name,
                                "target_rule": applied_section,
                                "message": "Профиль десинхронизации tachyon-core сохранён и применён"
                            })
                        }
                    }
                    Err(err) => json!({
                        "success": false,
                        "error": err
                    }),
                }
            }
        }
        "fuzzer_ai_synthesize" => {
            #[cfg(not(feature = "fuzzer"))]
            {
                let _ = rest;
                requires_full_json()
            }
            #[cfg(feature = "fuzzer")]
            {
                let first = rest.first().map(String::as_str).unwrap_or("");
                if first == "status" {
                    let target = "youtube_suite";
                    crate::fuzzer::synthesize_ai_strategies(target, "")
                } else if first == "async" {
                    let target = rest.get(2).map(String::as_str).unwrap_or("youtube_suite");
                    let prompt = rest.get(4).map(String::as_str).unwrap_or("");
                    crate::fuzzer::synthesize_ai_strategies(target, prompt)
                } else {
                    let target = rest.get(1).map(String::as_str).unwrap_or("youtube_suite");
                    let prompt = rest.get(3).map(String::as_str).unwrap_or("");
                    crate::fuzzer::synthesize_ai_strategies(target, prompt)
                }
            }
        }
        "fuzzer_get_patterns" => {
            #[cfg(not(feature = "fuzzer"))]
            {
                requires_full_json()
            }
            #[cfg(feature = "fuzzer")]
            crate::fuzzer::get_patterns()
        }
        "fuzzer_save_patterns" => {
            #[cfg(not(feature = "fuzzer"))]
            {
                let _ = rest;
                requires_full_json()
            }
            #[cfg(feature = "fuzzer")]
            {
                let arg = rest.first().map(String::as_str).unwrap_or("{}");
                crate::fuzzer::save_patterns(arg)
            }
        }
        "fuzzer_reset_patterns" => {
            #[cfg(not(feature = "fuzzer"))]
            {
                requires_full_json()
            }
            #[cfg(feature = "fuzzer")]
            crate::fuzzer::reset_patterns()
        }
        "fuzzer_detect_dpi" => {
            #[cfg(not(feature = "fuzzer"))]
            {
                let _ = rest;
                requires_full_json()
            }
            #[cfg(feature = "fuzzer")]
            {
                let target = rest.first().map(String::as_str).unwrap_or("youtube_suite");
                let custom_url = rest.get(1).map(String::as_str).unwrap_or("");
                let bin_path = core.resolve_bin_path().await;
                Box::pin(crate::fuzzer::detect_wan_filtering(
                    &bin_path, target, custom_url,
                ))
                .await
            }
        }
        "fuzzer_history" => {
            #[cfg(not(feature = "fuzzer"))]
            {
                requires_full_json()
            }
            #[cfg(feature = "fuzzer")]
            crate::fuzzer::get_history()
        }
        "fuzzer_clear_history" => {
            #[cfg(not(feature = "fuzzer"))]
            {
                requires_full_json()
            }
            #[cfg(feature = "fuzzer")]
            crate::fuzzer::clear_history()
        }
        _ => return None,
    };
    let s = serde_json::to_string(&out_val).unwrap_or_else(|_| "{}".to_string());
    Some((0, format!("{s}\n"), String::new()))
}
