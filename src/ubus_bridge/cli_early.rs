//! execute cli part early command handler extracted from the ubus bridge.

#[cfg(feature = "server-inbounds")]
use super::build_check_inbounds_result;
use super::{
    AppState, CliExecOutput, CoreManager, DAEMON_MODE, NftTableSummary,
    build_core_health_check_payload, check_proc_port_listening, crypto_gen, diagnostics,
    dns_probe_succeeded, handle_service_action_async, is_safe_sub_job_id, net_stack, next_job_seq,
    normalize_entware_dns_mode, parse_nft_table_summary, resolve_dns_bench_target,
    resolve_latency_targets, sanitize_job_slug, sys_info, tachyon_core_binary_installed,
    transaction, url_encode_component,
};
use serde_json::{Map, Value, json};
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;
use tokio::process::Command;

pub(super) async fn execute_cli_part_early(
    method: &str,
    rest: &[String],
    state: &Arc<AppState>,
    core: &Arc<CoreManager>,
    d: &crate::store::RouterStoreData,
    live: &crate::store::LiveTelemetry,
) -> Option<CliExecOutput> {
    match method {
        "check_proxy" => {
            let (code, text) =
                Box::pin(diagnostics::run_proxy_check_cli(d, live.core_running)).await;
            return Some((code, text, String::new()));
        }
        "global_check" => {
            let masked = rest.first().map(String::as_str) == Some("masked");
            let sys = sys_info::collect_host_info();
            let doc = Box::pin(diagnostics::run_local_doctor_with_core(state, core)).await;
            let score = ((doc.checks_passed * 100) / doc.checks_total.max(1)) as u32;
            let mut report = String::new();
            report.push_str("=== Tachyon Diagnostic Report ===\n");
            report.push_str(&format!(
                "Router: {} ({})\n",
                sys.router_model, sys.openwrt_release
            ));
            report.push_str(&format!("Kernel: {} ({})\n", sys.os, sys.arch));
            report.push_str(&format!(
                "Memory: {} MB used / {} MB total\n",
                sys.memory_used_mb, sys.memory_total_mb
            ));
            report.push_str(&format!(
                "Engine: tachyon-core {} (running: {})\n",
                live.core_version, live.core_running
            ));
            report.push_str(&format!(
                "Sections: {} | Outbounds: {} | Conditions: {}\n",
                d.sections.len(),
                d.outbound_sources.len(),
                d.conditions.len()
            ));
            report.push_str(&format!(
                "DNS Type: {} | Servers: {}\n",
                d.settings.dns_type,
                if masked {
                    "[REDACTED]".to_string()
                } else {
                    d.settings.dns_servers.join(", ")
                }
            ));
            report.push_str(&format!("Health Score: {score}/100 ({})\n", doc.summary));
            for f in &doc.findings {
                report.push_str(&format!(
                    " - [{}] {}: {}\n",
                    f.severity.to_uppercase(),
                    f.title,
                    f.detail
                ));
            }
            return Some((0, report, String::new()));
        }
        _ => {}
    }

    let out_val = match method {
        "check_sing_box" | "check_tachyon_core" | "check_core" => {
            let wan6_cache = tokio::task::spawn_blocking(crate::store::probe_wan6_runtime_state)
                .await
                .unwrap_or_default();
            let ipv6_active =
                crate::store::resolve_effective_ipv6_state(&d.settings, wan6_cache.wan6_available)
                    .is_active();
            build_core_health_check_payload(d, live, ipv6_active)
        }
        "check_dns" | "check_dns_available" => {
            let dns_srv = d
                .settings
                .dns_servers
                .first()
                .cloned()
                .unwrap_or_else(|| "1.1.1.1".to_string());
            let boot_srv = d
                .settings
                .bootstrap_dns_servers
                .first()
                .cloned()
                .unwrap_or_else(|| "1.1.1.1".to_string());
            let dns_probe = Box::pin(diagnostics::run_dns_check_with_engine(
                core,
                "www.youtube.com",
            ))
            .await;
            let dns_ok = dns_probe_succeeded(&dns_probe);
            let boot_target = resolve_dns_bench_target(&boot_srv, "udp");
            let boot_ok = tokio::time::timeout(
                Duration::from_millis(800),
                tokio::net::TcpStream::connect(&boot_target),
            )
            .await
            .is_ok_and(|r| r.is_ok())
                || boot_srv.parse::<std::net::IpAddr>().is_ok() && dns_ok;
            let is_entware = crate::platform::is_entware();
            let (dns_on_router, dhcp_config_status, dns_router_label, dhcp_config_label) =
                if is_entware {
                    let mode = normalize_entware_dns_mode(&d.settings.entware_dns_mode);
                    let dns_port = if mode == "override" {
                        53
                    } else if d.settings.entware_dns_port > 0 {
                        d.settings.entware_dns_port
                    } else {
                        1053
                    };
                    let core_listening = check_proc_port_listening("0.0.0.0", dns_port, "udp") == 1
                        || check_proc_port_listening("127.0.0.1", dns_port, "udp") == 1
                        || check_proc_port_listening("127.0.0.42", dns_port, "udp") == 1
                        || live.core_running;
                    let dhcp_ok = match mode {
                        "override" => core_listening,
                        "manual" => true,
                        _ => crate::net_stack_iptables::check_entware_dns_redirect_active().await,
                    };
                    let router_lbl = if mode == "override" {
                        "127.0.0.1:53 (override)".to_string()
                    } else {
                        format!("DNS :53 → 127.0.0.1:{dns_port}")
                    };
                    let dhcp_lbl = match mode {
                        "override" => "opkg dns-override → :53".to_string(),
                        "manual" => "manual (dont_touch_dhcp)".to_string(),
                        _ => format!("iptables TACHYON_DNS_NAT → :{dns_port}"),
                    };
                    (core_listening, dhcp_ok, Some(router_lbl), Some(dhcp_lbl))
                } else {
                    let dnsmasq = sys_info::collect_dnsmasq_status();
                    let dns_on_router = dnsmasq.running
                        || check_proc_port_listening("0.0.0.0", 53, "udp") == 1
                        || live.core_running;
                    (dns_on_router, dnsmasq.running, None, None)
                };
            let mut payload = json!({
                "dns_type": d.settings.dns_type,
                "dns_server": dns_srv,
                "dns_status": i32::from(dns_ok),
                "dns_server_count": d.settings.dns_servers.len().max(1),
                "dns_server_index": 0,
                "bootstrap_dns_server": boot_srv,
                "bootstrap_dns_status": i32::from(boot_ok),
                "bootstrap_dns_server_count": d.settings.bootstrap_dns_servers.len().max(1),
                "bootstrap_dns_server_index": 0,
                "dns_on_router": i32::from(dns_on_router),
                "dhcp_config_status": i32::from(dhcp_config_status),
                "dont_touch_dhcp": i32::from(d.settings.dont_touch_dhcp || (is_entware && normalize_entware_dns_mode(&d.settings.entware_dns_mode) == "manual")),
                "probe": dns_probe,
            });
            if let Some(obj) = payload.as_object_mut() {
                if let Some(lbl) = dns_router_label {
                    obj.insert("dns_router_label".into(), json!(lbl));
                }
                if let Some(lbl) = dhcp_config_label {
                    obj.insert("dhcp_config_label".into(), json!(lbl));
                }
            }
            payload
        }
        "check_fakeip" => {
            let f4 = d.settings.fakeip_inet4_range.clone();
            let f6 = d.settings.fakeip_inet6_range.clone();
            let (_lan_v6, wan_v6, _) =
                tokio::task::spawn_blocking(sys_info::detect_router_ipv6_ips)
                    .await
                    .unwrap_or_default();
            let ipv6_state =
                crate::store::resolve_effective_ipv6_state(&d.settings, !wan_v6.is_empty());
            let dns_addr = diagnostics::local_dns_probe_addr(&d.settings);
            let (v4_ok, v4_ip, v6_ok, v6_ip, aaaa_suppressed) =
                diagnostics::probe_local_fakeip_dns_at(dns_addr, &f4, &f6, ipv6_state.is_active())
                    .await;
            diagnostics::format_fakeip_probe_payload(diagnostics::FakeIpProbePayloadInput {
                d,
                ipv6_state,
                via_proxy: true,
                v4_ok,
                v4_ip: &v4_ip,
                v6_ok,
                v6_ip: &v6_ip,
                aaaa_suppressed,
            })
        }
        "check_nft" | "check_nft_rules" => {
            let table_active = net_stack::check_nft_table_active().await;
            let use_iptables =
                crate::platform::firewall_kind() == crate::platform::FirewallKind::Iptables;
            let nft_installed =
                Path::new("/usr/sbin/nft").exists() || Path::new("/sbin/nft").exists();
            if d.settings.proxy_mode == "tun" || d.settings.proxy_mode == "socks" {
                json!({
                    "not_applicable": 1,
                    "installed": if use_iptables { true } else { nft_installed || table_active },
                    "table_present": table_active,
                    "table_exist": i32::from(table_active),
                    "table_name": if use_iptables { "iptables (TACHYON_*)" } else { "inet TachyonTable" },
                })
            } else if use_iptables {
                let ipt = crate::net_stack_iptables::inspect_iptables_summary().await;
                let rules_mangle_exist =
                    table_active && ipt.has_mangle && ipt.mangle_rules_count > 0;
                let rules_mangle_counters = rules_mangle_exist;
                let rules_mangle_output_exist =
                    table_active && ipt.has_output && ipt.mangle_output_rules_count > 0;
                let output_has_marking =
                    d.settings.fakeip_enabled || d.settings.route_router_traffic;
                let rules_mangle_output_counters =
                    rules_mangle_output_exist || (!output_has_marking && rules_mangle_exist);
                let rules_proxy_exist = table_active && ipt.has_proxy && ipt.proxy_rules_count > 0;
                let rules_proxy_counters = rules_proxy_exist;
                json!({
                    "installed": table_active || ipt.has_mangle,
                    "table_present": table_active,
                    "table_exist": i32::from(table_active),
                    "table_name": "iptables (TACHYON_*)",
                    "rules_mangle_exist": i32::from(rules_mangle_exist),
                    "rules_mangle_counters": i32::from(rules_mangle_counters),
                    "mangle_rules_count": ipt.mangle_rules_count,
                    "mangle_packets": ipt.mangle_packets,
                    "rules_mangle_output_exist": i32::from(rules_mangle_output_exist),
                    "rules_mangle_output_counters": i32::from(rules_mangle_output_counters),
                    "mangle_output_rules_count": ipt.mangle_output_rules_count,
                    "mangle_output_packets": ipt.mangle_output_packets,
                    "rules_proxy_exist": i32::from(rules_proxy_exist),
                    "rules_proxy_counters": i32::from(rules_proxy_counters),
                    "proxy_rules_count": ipt.proxy_rules_count,
                    "proxy_packets": ipt.proxy_packets,
                    "rules_other_mark_exist": 0,
                    "rules": crate::net_stack_iptables::compile_iptables_preview(d),
                })
            } else {
                let mut summary = NftTableSummary::default();
                if let Ok(Ok(out)) = tokio::time::timeout(
                    Duration::from_secs(3),
                    Command::new("nft")
                        .args(["list", "table", "inet", "TachyonTable"])
                        .output(),
                )
                .await
                    && out.status.success()
                {
                    let text = String::from_utf8_lossy(&out.stdout);
                    summary = parse_nft_table_summary(&text);
                }
                let rules_mangle_exist =
                    table_active && summary.has_mangle && summary.mangle_rules_count > 0;
                let rules_mangle_counters = rules_mangle_exist
                    && (summary.mangle_packets > 0 || summary.mangle_counter_rules > 0);
                let rules_mangle_output_exist =
                    table_active && summary.has_output && summary.mangle_output_rules_count > 0;
                let output_has_marking =
                    d.settings.fakeip_enabled || d.settings.route_router_traffic;
                let rules_mangle_output_counters = rules_mangle_output_exist
                    && (summary.mangle_output_packets > 0
                        || summary.mangle_output_counter_rules > 0
                        || !output_has_marking);
                let rules_proxy_exist =
                    table_active && summary.has_proxy && summary.proxy_rules_count > 0;
                let rules_proxy_counters = rules_proxy_exist
                    && (summary.proxy_packets > 0 || summary.proxy_counter_rules > 0);
                json!({
                    "installed": nft_installed || table_active,
                    "table_present": table_active,
                    "table_exist": i32::from(table_active),
                    "table_name": "inet TachyonTable",
                    "rules_mangle_exist": i32::from(rules_mangle_exist),
                    "rules_mangle_counters": i32::from(rules_mangle_counters),
                    "mangle_rules_count": summary.mangle_rules_count,
                    "mangle_packets": summary.mangle_packets,
                    "rules_mangle_output_exist": i32::from(rules_mangle_output_exist),
                    "rules_mangle_output_counters": i32::from(rules_mangle_output_counters),
                    "mangle_output_rules_count": summary.mangle_output_rules_count,
                    "mangle_output_packets": summary.mangle_output_packets,
                    "rules_proxy_exist": i32::from(rules_proxy_exist),
                    "rules_proxy_counters": i32::from(rules_proxy_counters),
                    "proxy_rules_count": summary.proxy_rules_count,
                    "proxy_packets": summary.proxy_packets,
                    "rules_other_mark_exist": 0,
                    "rules": net_stack::compile_nftables_ruleset(d),
                })
            }
        }
        "check_inbounds_config" => json!({
            "success": true,
            "enabled_count": d.preserved_servers_counts().1,
        }),
        "check_inbounds" => {
            #[cfg(not(feature = "server-inbounds"))]
            {
                let _ = d;
                json!({
                    "success": true,
                    "enabled_count": 0,
                    "items": [],
                    "requires_full": true
                })
            }
            #[cfg(feature = "server-inbounds")]
            {
                let d_clone = Box::new(d.clone());
                tokio::task::spawn_blocking(move || build_check_inbounds_result(&d_clone))
                    .await
                    .unwrap_or_else(|e| json!({ "success": false, "error": e.to_string() }))
            }
        }
        "check_zapret_runtime"
        | "check_zapret2_runtime"
        | "check_byedpi_runtime"
        | "get_zapret_status"
        | "get_zapret2_status"
        | "get_byedpi_status" => json!({
            "installed": 0,
            "running": 0,
            "not_applicable": 1,
        }),
        "get_wdtt_status" => {
            let active = d
                .outbound_sources
                .iter()
                .any(|s| s.enabled && matches!(s.source_type.as_str(), "wdtt" | "csqtt" | "qwdtt"));
            json!({
                "installed": 1,
                "native": true,
                "running": i32::from(active && live.core_running),
                "enabled": i32::from(active),
            })
        }
        "get_olcrtc_status" => {
            let active = d
                .outbound_sources
                .iter()
                .any(|s| s.enabled && s.source_type == "olcrtc");
            json!({
                "installed": 1,
                "native": true,
                "running": i32::from(active && live.core_running),
                "enabled": i32::from(active),
            })
        }
        "get_fptn_status" => {
            let active = d
                .outbound_sources
                .iter()
                .any(|s| s.enabled && (s.source_type == "fptn" || s.source_type == "fptnb"))
                || d.sections
                    .iter()
                    .any(|s| s.enabled && s.connection_type == "fptn");
            json!({
                "installed": 1,
                "native": true,
                "running": i32::from(active && live.core_running),
                "enabled": i32::from(active),
            })
        }
        "get_tailscale_peers" | "get_tailscale_status" => {
            let ts = Box::pin(core.get_tailscale_status()).await;
            let enabled = net_stack::is_tailscale_enabled(d);
            json!({
                "success": true,
                "enabled": enabled,
                "native": net_stack::native_tailscale_enabled(d),
                "running": live.core_running && enabled,
                "status": ts,
                "peers": ts.get("peers").cloned().unwrap_or_else(|| json!([])),
            })
        }
        "get_engine_info" | "engine_info" => json!({
            "active": "tachyon-core",
            "installed": tachyon_core_binary_installed(),
            "running": live.core_running,
            "version": live.core_version,
            "engines": [
                {
                    "name": "tachyon-core",
                    "known": true,
                    "installed": tachyon_core_binary_installed(),
                    "active": true
                }
            ]
        }),
        "engine_plan" => {
            let plan = transaction::analyze_config_plan(d);
            json!({
                "success": true,
                "active_engine": "tachyon-core",
                "target_engine": d.settings.engine_variant,
                "switch_required": false,
                "plan": plan,
            })
        }
        "set_engine" => {
            let target = rest.first().map(String::as_str).unwrap_or("tachyon-core");
            if target != "tachyon-core" && target != "native" {
                json!({
                    "success": false,
                    "active": "tachyon-core",
                    "switched": false,
                    "error": format!("Unsupported engine: {target}")
                })
            } else {
                json!({
                    "success": true,
                    "active": "tachyon-core",
                    "switched": true
                })
            }
        }
        "service_action_async" | "service_action_start" => {
            let act = rest.first().map(String::as_str).unwrap_or("reload");
            Box::pin(handle_service_action_async(act, state, core)).await
        }
        "service_action_status" => {
            let job_id = rest.first().map(String::as_str).unwrap_or("");
            let mut found: Option<Value> = None;
            if is_safe_sub_job_id(job_id) {
                let job_path = crate::store::runtime_state_dir()
                    .join("service-jobs")
                    .join(format!("{job_id}.json"));
                if let Ok(raw) = std::fs::read_to_string(&job_path)
                    && let Ok(v) = serde_json::from_str::<Value>(&raw)
                {
                    found = Some(v);
                }
            }
            found.unwrap_or_else(|| {
                json!({
                    "success": false,
                    "job_id": job_id,
                    "kind": "service",
                    "status": "not_found",
                    "running": false,
                    "completed": false,
                    "exit_code": 1,
                    "error": "Service job not found"
                })
            })
        }
        "latency_test_async" | "latency_test_start" => {
            let ltype = rest.first().map(String::as_str).unwrap_or("group");
            let section = rest.get(1).map(String::as_str).unwrap_or("Main");
            let raw_tag = rest.get(2).map(String::as_str).unwrap_or("");
            let timeout_ms: u64 = rest
                .get(3)
                .and_then(|s| s.trim().parse::<u64>().ok())
                .unwrap_or(3000)
                .clamp(1000, 15000);
            let test_url = if d.settings.latency_test_url.trim().is_empty() {
                "https://www.gstatic.com/generate_204".to_string()
            } else {
                d.settings.latency_test_url.trim().to_string()
            };
            let enc_test_url = url_encode_component(&test_url);

            let proxies_val = Box::pin(core.clash_request("GET", "/proxies", None))
                .await
                .ok();
            let proxies_map = proxies_val
                .as_ref()
                .and_then(|v| v.get("proxies"))
                .and_then(Value::as_object);

            let (target_tags, eff_tag) =
                resolve_latency_targets(d, proxies_map, ltype, section, raw_tag);

            let seq = next_job_seq();
            let safe_sec = sanitize_job_slug(section);
            let job_id = format!("rust-lat-{safe_sec}-{}-{seq}", crate::store::unix_now_u64());
            let jobs_dir = crate::store::runtime_state_dir().join("latency-jobs");
            let _ = std::fs::create_dir_all(&jobs_dir);
            let job_path = jobs_dir.join(format!("{job_id}.json"));

            let total = target_tags.len();
            let start_payload = json!({
                "success": true,
                "job_id": job_id,
                "kind": "latency",
                "section": section,
                "latency_type": ltype,
                "tag": eff_tag,
                "status": "running",
                "running": true,
                "completed": false,
                "exit_code": 0,
                "progress": {
                    "completed": 0,
                    "total": total,
                    "succeeded": 0,
                    "failed": 0
                },
                "results": {}
            });
            let _ = crypto_gen::write_json_if_changed(&job_path, &start_payload);

            let core_c = Arc::clone(core);
            let state_c = Arc::clone(state);
            let job_id_bg = job_id.clone();
            let ltype_owned = ltype.to_string();
            let section_owned = section.to_string();
            let eff_tag_owned = eff_tag.clone();
            let job_path_bg = job_path.clone();

            let worker_fut = Box::pin(async move {
                let mut results_map = Map::new();
                let mut completed_cnt = 0usize;
                let mut succeeded_cnt = 0usize;
                let mut failed_cnt = 0usize;
                let mut probe_err: Option<String> = None;

                if !target_tags.is_empty() {
                    let eff_total = target_tags.len();
                    let sem = Arc::new(tokio::sync::Semaphore::new(12));
                    let mut join_set = tokio::task::JoinSet::new();
                    for tag in target_tags {
                        let core_inner = Arc::clone(&core_c);
                        let permit_sem = Arc::clone(&sem);
                        let enc_url = enc_test_url.clone();
                        join_set.spawn(async move {
                            let _permit = permit_sem.acquire().await.ok();
                            let encoded = url_encode_component(&tag);
                            let path = format!(
                                "/proxies/{encoded}/delay?url={enc_url}&timeout={timeout_ms}"
                            );
                            let res = core_inner.clash_request("GET", &path, None).await;
                            (tag, res)
                        });
                    }
                    let mut live_updates: Vec<(String, u32)> = Vec::new();
                    while let Some(joined) = join_set.join_next().await {
                        let Ok((tag, res)) = joined else {
                            continue;
                        };
                        completed_cnt += 1;
                        match res {
                            Ok(v) => {
                                if let Some(ms) = v.get("delay").and_then(Value::as_u64)
                                    && ms > 0
                                {
                                    succeeded_cnt += 1;
                                    results_map.insert(tag.clone(), json!(ms));
                                    live_updates.push((tag, ms as u32));
                                } else {
                                    failed_cnt += 1;
                                    results_map.insert(tag, json!(0));
                                }
                            }
                            Err(_) => {
                                failed_cnt += 1;
                                results_map.insert(tag, json!(0));
                            }
                        }
                        if completed_cnt.is_multiple_of(8) && completed_cnt < eff_total {
                            let progress_payload = json!({
                                "success": true,
                                "job_id": job_id_bg,
                                "kind": "latency",
                                "section": section_owned,
                                "latency_type": ltype_owned,
                                "tag": eff_tag_owned,
                                "status": "running",
                                "running": true,
                                "completed": false,
                                "exit_code": 0,
                                "progress": {
                                    "completed": completed_cnt,
                                    "total": eff_total,
                                    "succeeded": succeeded_cnt,
                                    "failed": failed_cnt
                                },
                                "results": results_map
                            });
                            let _ =
                                crypto_gen::write_json_if_changed(&job_path_bg, &progress_payload);
                        }
                    }
                    if !live_updates.is_empty() {
                        let mut l = state_c.live.write().await;
                        for (t, ms) in live_updates {
                            if l.node_latencies_ms.len() < crate::store::MAX_NODE_LATENCIES {
                                l.node_latencies_ms.insert(t, ms);
                            }
                        }
                    }
                } else if ltype_owned == "group" && !eff_tag_owned.is_empty() {
                    let encoded = url_encode_component(&eff_tag_owned);
                    let path =
                        format!("/group/{encoded}/delay?url={enc_test_url}&timeout={timeout_ms}");
                    match core_c.clash_request("GET", &path, None).await {
                        Ok(v) => {
                            if let Some(obj) = v.as_object() {
                                let mut l = state_c.live.write().await;
                                for (k, dval) in obj {
                                    completed_cnt += 1;
                                    if let Some(ms) = dval.as_u64()
                                        && ms > 0
                                    {
                                        succeeded_cnt += 1;
                                        results_map.insert(k.clone(), json!(ms));
                                        if l.node_latencies_ms.len()
                                            < crate::store::MAX_NODE_LATENCIES
                                        {
                                            l.node_latencies_ms.insert(k.clone(), ms as u32);
                                        }
                                    } else {
                                        failed_cnt += 1;
                                        results_map.insert(k.clone(), json!(0));
                                    }
                                }
                            }
                        }
                        Err(e) => {
                            probe_err = Some(format!("{e:#}"));
                            failed_cnt = 1;
                        }
                    }
                } else {
                    probe_err = Some(format!(
                        "No testable proxy nodes resolved for section '{section_owned}'"
                    ));
                    failed_cnt = 1;
                }

                let final_total = completed_cnt.max(1);
                let ok = probe_err.is_none();
                let mut done_payload = json!({
                    "success": ok,
                    "job_id": job_id_bg,
                    "kind": "latency",
                    "section": section_owned,
                    "latency_type": ltype_owned,
                    "tag": eff_tag_owned,
                    "status": if ok { "completed" } else { "failed" },
                    "running": false,
                    "completed": true,
                    "exit_code": i32::from(!ok),
                    "progress": {
                        "completed": completed_cnt,
                        "total": final_total,
                        "succeeded": succeeded_cnt,
                        "failed": failed_cnt
                    },
                    "results": results_map
                });
                if let Some(err) = probe_err
                    && let Some(obj) = done_payload.as_object_mut()
                {
                    obj.insert("error".to_string(), json!(err));
                    obj.insert("message".to_string(), json!(err));
                }
                let _ = crypto_gen::write_json_if_changed(&job_path_bg, &done_payload);
                done_payload
            });

            if DAEMON_MODE.load(std::sync::atomic::Ordering::Acquire) {
                tokio::spawn(async move {
                    let _ = worker_fut.await;
                });
                start_payload
            } else {
                worker_fut.await
            }
        }
        "latency_test_status" => {
            let job_id = rest.first().map(String::as_str).unwrap_or("rust-lat-Main");
            let mut found: Option<Value> = None;
            if is_safe_sub_job_id(job_id) {
                let job_path = crate::store::runtime_state_dir()
                    .join("latency-jobs")
                    .join(format!("{job_id}.json"));
                if let Ok(raw) = std::fs::read_to_string(&job_path)
                    && let Ok(v) = serde_json::from_str::<Value>(&raw)
                {
                    found = Some(v);
                }
            }
            found.unwrap_or_else(|| {
                json!({
                    "success": false,
                    "job_id": job_id,
                    "kind": "latency",
                    "status": "not_found",
                    "running": false,
                    "completed": false,
                    "exit_code": 1,
                    "error": "Latency job not found"
                })
            })
        }
        "ui_action_ack" | "component_action_ack" => {
            if rest.first().map(String::as_str) == Some("subscription")
                && let Some(job_id) = rest.get(1).map(String::as_str)
                && is_safe_sub_job_id(job_id)
            {
                let job_path = crate::store::runtime_state_dir()
                    .join("subscription-jobs")
                    .join(format!("{job_id}.json"));
                if let Ok(raw) = std::fs::read_to_string(&job_path)
                    && let Ok(val) = serde_json::from_str::<Value>(&raw)
                    && val.get("running").and_then(Value::as_bool) != Some(true)
                {
                    let _ = std::fs::remove_file(&job_path);
                }
            }
            json!({
                "success": true
            })
        }
        _ => return None,
    };
    let s = serde_json::to_string(&out_val).unwrap_or_else(|_| "{}".to_string());
    Some((0, format!("{s}\n"), String::new()))
}
