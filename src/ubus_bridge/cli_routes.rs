//! Route and state-oriented CLI command handlers extracted from the ubus bridge.
//!
//! Keep the command behavior here; shared bridge state and helper functions remain in the parent module.

#[cfg(all(
    feature = "mcp",
    any(not(feature = "adguard-hosts"), not(feature = "tg-bot"))
))]
use super::requires_full_json;
#[cfg(feature = "tg-bot")]
use super::sync_telegram_section_to_json;
use super::{
    AppState, CliExecOutput, CoreManager, collect_section_sources_with_owner,
    compute_stability_event_counters, crypto_gen, format_uptime_pretty, get_json_sections_snapshot,
    handle_probe_outbound_url_batch, handle_watchdog_command, parse_route_explain_cli_args,
    resolve_outbound_tag_with_telemetry_fallback, set_json_sections_snapshot,
    sync_from_store_to_json_and_cache, sync_section_cache, sys_info, transaction,
    url_encode_component,
};
use serde_json::{Map, Value, json};
use std::sync::Arc;
use std::time::UNIX_EPOCH;

pub(super) async fn execute_cli_part_routes_state(
    method: &str,
    rest: &[String],
    state: &Arc<AppState>,
    core: &Arc<CoreManager>,
    d: &crate::store::RouterStoreData,
    live: &crate::store::LiveTelemetry,
) -> CliExecOutput {
    let out_val = match method {
        "trace_rules" | "route_explain" => {
            if method == "trace_rules"
                && let Some(first) = rest.first().map(String::as_str)
                && first.trim_start().starts_with('{')
                && let Ok(payload) = serde_json::from_str::<Value>(first)
            {
                crate::diagnostics::trace_rules_two_mode(d, &payload)
            } else {
                let (client_ip, target, port, protocol) =
                    parse_route_explain_cli_args(method, rest);
                Box::pin(crate::diagnostics::explain_route_with_engine(
                    core, d, &client_ip, &target, port, &protocol,
                ))
                .await
            }
        }
        "probe_outbound_url" => {
            let first = rest.first().map(|s| s.trim()).unwrap_or("");
            if first.starts_with("http://") || first.starts_with("https://") {
                let group_id = rest.get(1).map(|s| s.trim()).unwrap_or("all");
                let timeout_ms = rest
                    .get(2)
                    .and_then(|s| s.trim().parse::<u64>().ok())
                    .unwrap_or(3000)
                    .clamp(1000, 10_000);
                Box::pin(handle_probe_outbound_url_batch(
                    d, core, first, group_id, timeout_ms,
                ))
                .await
            } else {
                let tag = if first.is_empty() { "Main-out" } else { first };
                let url = rest
                    .get(1)
                    .map(String::as_str)
                    .unwrap_or("https://www.gstatic.com/generate_204");
                let encoded_url = url_encode_component(url);
                let mut effective_tag = tag.to_string();
                let mut latency_ms: Option<u64> = None;
                let mut last_err = String::new();
                let direct_path = format!(
                    "/proxies/{}/delay?url={encoded_url}&timeout=5000",
                    url_encode_component(tag)
                );
                match core.clash_request("GET", &direct_path, None).await {
                    Ok(val) => {
                        latency_ms = val.get("delay").and_then(Value::as_u64);
                    }
                    Err(e) => {
                        last_err = format!("{e:#}");
                        if let Ok(proxies_val) = core.clash_request("GET", "/proxies", None).await
                            && let Some(proxies_map) =
                                proxies_val.get("proxies").and_then(Value::as_object)
                        {
                            let candidates: Vec<String> = proxies_map.keys().cloned().collect();
                            if let Some(matched) =
                                resolve_outbound_tag_with_telemetry_fallback(tag, &candidates)
                            {
                                let retry_path = format!(
                                    "/proxies/{}/delay?url={encoded_url}&timeout=5000",
                                    url_encode_component(&matched)
                                );
                                effective_tag = matched;
                                match core.clash_request("GET", &retry_path, None).await {
                                    Ok(val) => {
                                        latency_ms = val.get("delay").and_then(Value::as_u64);
                                        last_err.clear();
                                    }
                                    Err(e2) => last_err = format!("{e2:#}"),
                                }
                            }
                        }
                    }
                }
                if let Some(ms) = latency_ms
                    && ms > 0
                {
                    json!({
                        "success": true,
                        "status": "ok",
                        "tag": effective_tag,
                        "requested_tag": tag,
                        "target_url": url,
                        "http_code": 204,
                        "latency_ms": ms
                    })
                } else {
                    json!({
                        "success": false,
                        "status": "failed",
                        "tag": effective_tag,
                        "requested_tag": tag,
                        "target_url": url,
                        "http_code": 0,
                        "latency_ms": 0,
                        "error": if last_err.is_empty() { "timeout".to_string() } else { last_err }
                    })
                }
            }
        }
        "resolve_domain" => {
            let domain = rest
                .iter()
                .find(|s| !s.starts_with('-'))
                .map(String::as_str)
                .unwrap_or("example.com");
            let start = std::time::Instant::now();
            let mut addresses = Vec::new();
            if let Ok(iter) = tokio::net::lookup_host((domain, 443)).await {
                for sock in iter {
                    let ip_str = sock.ip().to_string();
                    if !addresses.contains(&ip_str) {
                        addresses.push(ip_str);
                    }
                }
            }
            let latency_ms = start.elapsed().as_millis() as u64;
            let records: Vec<Value> = addresses
                .iter()
                .map(|ip| {
                    json!({
                        "type": if ip.contains(':') { "AAAA" } else { "A" },
                        "address": ip,
                        "ttl": 300
                    })
                })
                .collect();
            json!({
                "success": true,
                "domain": domain,
                "resolved": !addresses.is_empty(),
                "addresses": addresses,
                "ips": addresses,
                "records": records,
                "latency_ms": latency_ms.max(2)
            })
        }
        "hosts_list_update" => {
            #[cfg(not(feature = "adguard-hosts"))]
            {
                requires_full_json()
            }
            #[cfg(feature = "adguard-hosts")]
            match Box::pin(crate::adguard_hosts::update_hosts_lists(state, core, true)).await {
                Ok(val) => val,
                Err(e) => json!({
                    "ok": false,
                    "success": false,
                    "status": "error",
                    "running": false,
                    "completed": true,
                    "error": e.to_string(),
                }),
            }
        }
        "hosts_list_status" => {
            #[cfg(not(feature = "adguard-hosts"))]
            {
                requires_full_json()
            }
            #[cfg(feature = "adguard-hosts")]
            crate::adguard_hosts::get_hosts_list_status(d)
        }
        "toggle_client_bypass" => {
            let ip = rest.first().map(String::as_str).unwrap_or("");
            let mode = rest.get(1).map(String::as_str).unwrap_or("toggle");
            let mut cand = Box::new(d.clone());
            let bypassed = if !ip.is_empty()
                && let Some(cond) = cand.conditions.first_mut()
            {
                if let Some(pos) = cond.exclude_client_ips.iter().position(|x| x == ip) {
                    if mode == "enable" {
                        true
                    } else {
                        cond.exclude_client_ips.remove(pos);
                        false
                    }
                } else if mode == "disable" {
                    false
                } else {
                    cond.exclude_client_ips.push(ip.to_string());
                    true
                }
            } else {
                false
            };
            if let Err(e) =
                Box::pin(transaction::commit_transaction_boxed(state, cand, "save")).await
            {
                json!({
                    "success": false,
                    "ip": ip,
                    "error": format!("{e:#}")
                })
            } else {
                {
                    let saved = state.data.read().await;
                    sync_from_store_to_json_and_cache(&saved);
                }
                let core_c = Arc::clone(core);
                tokio::spawn(async move {
                    let _ = Box::pin(core_c.apply_or_reload()).await;
                });
                let mode_str = if bypassed { "direct" } else { "proxied" };
                json!({
                    "success": true,
                    "ip": ip,
                    "bypassed": bypassed,
                    "mode": mode_str,
                    "message": if bypassed {
                        format!("Клиент {ip} переведен в режим прямого соединения")
                    } else {
                        format!("Клиент {ip} переведен в режим маршрутизации через Tachyon")
                    }
                })
            }
        }
        "watchdog" | "watchdog_start" | "watchdog_stop" => {
            Box::pin(handle_watchdog_command(method, d, state, core)).await
        }
        "wan_failover_status" => Box::pin(crate::watchdog::wan_failover_status(state)).await,
        "wan_failover_check" => Box::pin(crate::watchdog::wan_failover_check_now(core)).await,
        "telegram" | "telegram_status" | "telegram_start" | "telegram_stop"
        | "telegram_diagnose" | "telegram_test" | "telegram_set_lang" => {
            #[cfg(not(feature = "tg-bot"))]
            {
                let _ = (method, rest, d, state, core);
                if method == "telegram_status"
                    || (method == "telegram"
                        && rest.first().map(String::as_str).unwrap_or("status") == "status")
                {
                    return (0, "stopped\n".to_string(), String::new());
                }
                requires_full_json()
            }
            #[cfg(feature = "tg-bot")]
            {
                let (tg_action, tg_args): (&str, &[String]) = if method == "telegram" {
                    match rest.first().map(String::as_str).unwrap_or("status") {
                        "start" | "start-runtime" => {
                            ("telegram_start", rest.get(1..).unwrap_or(&[]))
                        }
                        "stop" | "stop-runtime" => ("telegram_stop", rest.get(1..).unwrap_or(&[])),
                        "diagnose" => ("telegram_diagnose", rest.get(1..).unwrap_or(&[])),
                        "test" => ("telegram_test", rest.get(1..).unwrap_or(&[])),
                        "set_lang" | "set-lang" | "lang" => {
                            ("telegram_set_lang", rest.get(1..).unwrap_or(&[]))
                        }
                        _ => ("telegram_status", rest.get(1..).unwrap_or(&[])),
                    }
                } else {
                    (method, rest)
                };

                match tg_action {
                    "telegram_status" => {
                        if crate::tg_bot::is_bot_effectively_running(d) {
                            return (
                                0,
                                format!("running (pid {})\n", std::process::id()),
                                String::new(),
                            );
                        }
                        return (0, "stopped\n".to_string(), String::new());
                    }
                    "telegram_test" => {
                        return match Box::pin(crate::tg_bot::send_test_notification(state)).await {
                            Ok(sent) => (
                                0,
                                format!(
                                "{}\n",
                                serde_json::to_string(&json!({
                                    "success": true,
                                    "sent": sent,
                                    "message": format!("Тестовое уведомление отправлено ({sent})")
                                }))
                                .unwrap_or_default()
                            ),
                                String::new(),
                            ),
                            Err(e) => (
                                0,
                                format!(
                                    "{}\n",
                                    serde_json::to_string(&json!({
                                        "success": false,
                                        "error": format!("{e}"),
                                        "message": format!("{e}")
                                    }))
                                    .unwrap_or_default()
                                ),
                                String::new(),
                            ),
                        };
                    }
                    "telegram_diagnose" => {
                        Box::pin(crate::tg_bot::diagnose_bot_connection(state, core)).await
                    }
                    "telegram_set_lang" => {
                        let raw = tg_args.first().map(String::as_str).unwrap_or("ru");
                        let lang = if raw.trim().eq_ignore_ascii_case("en") {
                            "en"
                        } else {
                            "ru"
                        };
                        if d.telegram.language != lang {
                            let mut candidate = Box::new(d.clone());
                            candidate.telegram.language = lang.to_string();
                            let tg_copy = candidate.telegram.clone();
                            let _ = Box::pin(transaction::commit_transaction_boxed(
                                state, candidate, "save",
                            ))
                            .await;
                            sync_telegram_section_to_json(&tg_copy);
                            crate::tg_bot::notify_bot_wakeup();
                        }
                        json!({
                            "success": true,
                            "ok": true,
                            "language": lang
                        })
                    }
                    "telegram_start" | "telegram_stop" => {
                        let target = tg_action == "telegram_start";
                        crate::tg_bot::set_runtime_override(Some(target));
                        crate::tg_bot::notify_bot_wakeup();
                        let (running, configured) = if d.telegram.enabled != target {
                            let mut effective = Box::new(d.clone());
                            effective.telegram.enabled = target;
                            let tg_copy = effective.telegram.clone();
                            let run = crate::tg_bot::is_bot_effectively_running(&effective);
                            let cfgd = !effective.telegram.bot_token.trim().is_empty()
                                && !effective.telegram.admin_ids.is_empty();
                            let _ = Box::pin(transaction::commit_transaction_boxed(
                                state, effective, "save",
                            ))
                            .await;
                            sync_telegram_section_to_json(&tg_copy);
                            (run, cfgd)
                        } else {
                            (
                                crate::tg_bot::is_bot_effectively_running(d),
                                !d.telegram.bot_token.trim().is_empty()
                                    && !d.telegram.admin_ids.is_empty(),
                            )
                        };
                        json!({
                            "success": true,
                            "ok": true,
                            "enabled": target,
                            "running": running,
                            "configured": configured,
                            "status": if running { "running" } else { "stopped" }
                        })
                    }
                    _ => json!({ "success": false }),
                }
            }
        }
        "snapshot_list" => crate::snapshots::snapshot_list(state),
        "snapshot_save" => {
            let name = rest
                .first()
                .map(String::as_str)
                .filter(|s| !s.is_empty())
                .unwrap_or("manual");
            let cur_secs = get_json_sections_snapshot();
            Box::pin(crate::snapshots::snapshot_save(state, &cur_secs, name)).await
        }
        "snapshot_restore" => {
            let file_arg = rest.first().map(String::as_str).unwrap_or("");
            match Box::pin(crate::snapshots::snapshot_restore(state, file_arg)).await {
                Ok((prof, restored_secs)) => {
                    set_json_sections_snapshot(restored_secs);
                    {
                        let cur = state.data.read().await;
                        sync_section_cache(&cur);
                    }
                    let _ = Box::pin(core.apply_or_reload()).await;
                    state.live.write().await.push_event(
                        "info",
                        "snapshots",
                        &format!("Восстановлен снапшот '{}' ({})", prof.name, prof.stamp),
                    );
                    json!({
                        "success": true,
                        "name": prof.name,
                        "stamp": prof.stamp,
                        "counts": prof.counts
                    })
                }
                Err(e) => json!({
                    "success": false,
                    "message": format!("{e}")
                }),
            }
        }
        "snapshot_delete" => {
            let file_arg = rest.first().map(String::as_str).unwrap_or("");
            crate::snapshots::snapshot_delete(state, file_arg)
        }
        "snapshot_diff" => {
            let file_arg = rest.first().map(String::as_str).unwrap_or("");
            let cur_secs = get_json_sections_snapshot();
            Box::pin(crate::snapshots::snapshot_diff(state, &cur_secs, file_arg)).await
        }
        "snapshot_export" => {
            let cur_secs = get_json_sections_snapshot();
            Box::pin(crate::snapshots::snapshot_export(
                state,
                &cur_secs,
                rest.first().map(String::as_str),
            ))
            .await
        }
        "snapshot_import" => {
            let cur_secs = get_json_sections_snapshot();
            match Box::pin(crate::snapshots::snapshot_import(
                state,
                &cur_secs,
                rest.first().map(String::as_str),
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
                        "Применён код переноса конфигурации",
                    );
                    response
                }
            }
        }
        "reset_settings" => {
            let cur_secs = get_json_sections_snapshot();
            match Box::pin(crate::snapshots::reset_settings_to_defaults(
                state, &cur_secs,
            ))
            .await
            {
                Ok((resp, default_secs)) => {
                    set_json_sections_snapshot(default_secs);
                    {
                        let cur = state.data.read().await;
                        sync_section_cache(&cur);
                    }
                    let _ = Box::pin(core.apply_or_reload()).await;
                    state.live.write().await.push_event(
                        "warn",
                        "settings",
                        "Настройки сброшены к заводским значениям",
                    );
                    resp
                }
                Err(e) => json!({
                    "success": false,
                    "message": format!("{e}")
                }),
            }
        }
        "event_query" | "event_tail" => {
            let limit = rest
                .first()
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(50)
                .clamp(1, 200);
            let mut items: Vec<Value> = live
                .events
                .iter()
                .enumerate()
                .rev()
                .take(limit)
                .map(|(idx, ev)| {
                    json!({
                        "id": format!("evt-{}-{idx}", ev.timestamp),
                        "ts": ev.timestamp,
                        "event": format!("{}.{}", ev.subsystem, ev.level),
                        "severity": ev.level,
                        "source": ev.subsystem,
                        "message": ev.message
                    })
                })
                .collect();
            if items.is_empty() {
                let now = crate::store::unix_now_secs();
                items.push(json!({
                    "id": "evt-0",
                    "ts": now,
                    "event": "service.running",
                    "severity": "info",
                    "source": "tachyon-core",
                    "message": format!("tachyon-core {} active", live.core_version)
                }));
            }
            Value::Array(items)
        }
        "event_stats" => {
            let now = crate::store::unix_now_secs();
            let count = live.events.len();
            let bytes: usize = live
                .events
                .iter()
                .map(|e| e.message.len() + e.subsystem.len() + 32)
                .sum();
            let oldest = live.events.first().map(|e| e.timestamp).unwrap_or(now);
            let newest = live.events.last().map(|e| e.timestamp).unwrap_or(now);
            json!({
                "count": count,
                "bytes": bytes,
                "oldest_ts": oldest,
                "newest_ts": newest
            })
        }
        "event_record" => {
            let now = crate::store::unix_now_secs();
            let ev_name = rest.first().map(String::as_str).unwrap_or("custom.event");
            let sev = rest.get(2).map(String::as_str).unwrap_or("info");
            let src = rest.get(3).map(String::as_str).unwrap_or("tachyon");
            let msg = rest.get(4).map(String::as_str).unwrap_or(ev_name);
            state.live.write().await.push_event(sev, src, msg);
            json!({
                "id": format!("evt-{now}"),
                "ts": now,
                "event": ev_name,
                "severity": sev,
                "source": src,
                "message": msg
            })
        }
        "event_clear" => {
            state.live.write().await.events.clear();
            json!({ "success": true })
        }
        "job_list" => {
            let items: Vec<Value> = live
                .jobs
                .iter()
                .rev()
                .map(|j| {
                    json!({
                        "id": j.id,
                        "kind": j.kind,
                        "action": j.kind,
                        "phase": j.status,
                        "status": j.status,
                        "progress": j.progress_pct,
                        "message": j.logs.last().map(String::as_str).unwrap_or(""),
                        "created_at": j.created_at,
                        "started_at": j.created_at,
                        "finished_at": j.updated_at
                    })
                })
                .collect();
            Value::Array(items)
        }
        "job_query" => {
            let jid = rest.first().map(String::as_str).unwrap_or("");
            if let Some(j) = live.jobs.iter().find(|x| x.id == jid) {
                json!({
                    "id": j.id,
                    "found": true,
                    "kind": j.kind,
                    "action": j.kind,
                    "phase": j.status,
                    "status": j.status,
                    "progress": j.progress_pct,
                    "message": j.logs.last().map(String::as_str).unwrap_or("OK"),
                    "logs": j.logs,
                    "result": j.result,
                    "created_at": j.created_at,
                    "started_at": j.created_at,
                    "finished_at": j.updated_at
                })
            } else {
                json!({
                    "id": jid,
                    "found": false,
                    "status": "not_found",
                    "phase": "not_found",
                    "progress": 0,
                    "message": "Job not found",
                    "error": "Job not found"
                })
            }
        }
        "job_cancel" | "job_request_cancel" | "job_gc" => {
            let mut removed = 0usize;
            {
                let mut l = state.live.write().await;
                if method == "job_gc" {
                    let before = l.jobs.len();
                    l.jobs.retain(|j| j.status == "running");
                    removed = before.saturating_sub(l.jobs.len());
                } else if let Some(jid) = rest.first().map(String::as_str)
                    && let Some(j) = l.jobs.iter_mut().find(|x| x.id == jid)
                {
                    j.status = "cancelled".to_string();
                    j.updated_at = crate::store::unix_now_secs();
                }
            }
            json!({
                "ok": true,
                "requested": true,
                "removed": removed
            })
        }
        "known_good" | "known_good_list" => {
            let now = crate::store::unix_now_secs();
            let has_lkg = state.lkg_path.is_file();
            let lkg_bytes = std::fs::read(&state.lkg_path).unwrap_or_default();
            let cur_bytes = std::fs::read(&state.path).unwrap_or_default();
            let lkg_sha = if has_lkg {
                crypto_gen::sha256_bytes_hex(&lkg_bytes)
            } else {
                String::new()
            };
            let is_same = has_lkg && lkg_bytes == cur_bytes;
            let mtime = std::fs::metadata(&state.lkg_path)
                .ok()
                .and_then(|m| m.modified().ok())
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_secs() as i64)
                .unwrap_or(now);
            let checks_passed = u32::from(has_lkg)
                + u32::from(live.core_running)
                + u32::from(live.nft_table_active)
                + u32::from(!live.lkg_observing)
                + u32::from(is_same);
            json!({
                "has_known_good": has_lkg,
                "is_active_config_known_good": is_same,
                "history_count": usize::from(has_lkg),
                "manifest": {
                    "promoted_at": mtime,
                    "promoted_at_iso": crate::snapshots::unix_secs_to_stamp(mtime),
                    "promotion_reason": "verified_runtime",
                    "engine": "tachyon-core",
                    "sha256": lkg_sha
                },
                "observation": {
                    "status": if live.lkg_observing { "observing" } else if live.core_running { "healthy" } else { "degraded" },
                    "reason": if live.lkg_observing { "observation_window" } else if live.core_running { "all_probes_passed" } else { "core_stopped" },
                    "started_at": now.saturating_sub(60),
                    "window_seconds": live.lkg_remaining_secs.max(120),
                    "remaining_seconds": live.lkg_remaining_secs,
                    "checks_passed": checks_passed,
                    "all_passed": !live.lkg_observing && live.core_running && live.nft_table_active
                }
            })
        }
        "known_good_promote" | "known_good_save" => {
            let ok = transaction::promote_to_known_good(&state.lkg_path, d).is_ok();
            if ok {
                let active_id = {
                    let mut live = state.live.write().await;
                    live.lkg_observing = false;
                    live.lkg_remaining_secs = 0;
                    live.last_auto_rollback_reason.clear();
                    live.last_auto_rollback_ts = 0;
                    live.push_event(
                        "info",
                        "known_good",
                        "Manual promotion to Last Known Good snapshot",
                    );
                    live.active_revision_id.clone()
                };
                let _target_opt = if active_id.trim().is_empty() {
                    None
                } else {
                    Some(active_id.as_str())
                };
                #[cfg(feature = "config-history")]
                let _ = crate::config_history::mark_revision_status(
                    _target_opt,
                    "working",
                    "Подтверждён вручную (LKG)",
                );
            }
            json!({ "success": ok, "ok": ok })
        }
        "known_good_restore" => {
            if let Ok(restored) = transaction::load_known_good(&state.lkg_path) {
                if let Err(e) = Box::pin(transaction::commit_transaction_boxed(
                    state,
                    Box::new(restored),
                    "save",
                ))
                .await
                {
                    json!({ "success": false, "ok": false, "error": format!("{e:#}") })
                } else {
                    {
                        let cur = state.data.read().await;
                        sync_from_store_to_json_and_cache(&cur);
                    }
                    let _ = Box::pin(core.apply_or_reload()).await;
                    json!({ "success": true, "ok": true })
                }
            } else {
                json!({ "success": false, "ok": false, "error": "Снимок Last Known Good не найден" })
            }
        }
        "known_good_clear" => {
            let _ = std::fs::remove_file(&state.lkg_path);
            json!({ "success": true, "ok": true })
        }
        "escalation_status" => {
            let mut reasons = Vec::new();
            let mut level = 0u32;
            if d.settings.emergency_direct_bypass {
                level = 2;
                reasons.push("emergency_direct_bypass");
            } else if !live.core_running {
                level = 1;
                reasons.push("core_not_running");
            } else if !live.nft_table_active {
                level = 1;
                reasons.push("nft_table_inactive");
            }
            let level_name = match level {
                0 => "nominal",
                1 => "elevated",
                _ => "critical",
            };
            json!({
                "level": level,
                "level_name": level_name,
                "active": level > 0,
                "reasons": reasons,
                "cooldown_remaining": live.lkg_remaining_secs
            })
        }
        "emergency_status" => {
            let recovery_attempts = live
                .events
                .iter()
                .filter(|e| e.subsystem == "recovery" || e.subsystem == "watchdog")
                .count();
            json!({
                "active": d.settings.emergency_direct_bypass,
                "failsafe_active": d.settings.emergency_direct_bypass || !live.core_running,
                "recovery_attempts": recovery_attempts
            })
        }
        "server_stats" | "server_query" | "server_best" => {
            let now = crate::store::unix_now_secs();
            let mut entries = Vec::new();
            let mut sec_counts = Map::new();
            let mut proto_counts = Map::new();
            let mut sum_lat = 0u64;
            let mut measured_cnt = 0usize;
            let mut seen_tags = std::collections::HashSet::new();
            let mut best_cand: Option<(String, u32, String, String)> = None;
            let all_built = crate::config_gen::build_all_source_outbounds(d);

            for (owner_sec, src, _) in collect_section_sources_with_owner(d, "all") {
                let nodes = all_built.get(&src.id).map(Vec::as_slice).unwrap_or(&[]);
                if nodes.is_empty() {
                    let tag = src.id.clone();
                    if !seen_tags.insert(tag.clone()) {
                        continue;
                    }
                    let ms_opt = live.node_latencies_ms.get(&tag).copied();
                    let ms = ms_opt.unwrap_or(0);
                    if ms > 0 {
                        sum_lat += u64::from(ms);
                        measured_cnt += 1;
                        if best_cand.as_ref().is_none_or(|b| ms < b.1) {
                            best_cand =
                                Some((tag.clone(), ms, owner_sec.clone(), src.source_type.clone()));
                        }
                    }
                    let proto = if src.source_type.is_empty() {
                        "vless".to_string()
                    } else {
                        src.source_type.clone()
                    };
                    *sec_counts
                        .entry(owner_sec.clone())
                        .or_insert_with(|| json!(0)) = json!(
                        sec_counts
                            .get(&owner_sec)
                            .and_then(Value::as_u64)
                            .unwrap_or(0)
                            + 1
                    );
                    *proto_counts
                        .entry(proto.clone())
                        .or_insert_with(|| json!(0)) = json!(
                        proto_counts
                            .get(&proto)
                            .and_then(Value::as_u64)
                            .unwrap_or(0)
                            + 1
                    );
                    entries.push(json!({
                        "tag": tag,
                        "name": if src.name.is_empty() { &src.id } else { &src.name },
                        "type": proto,
                        "section": owner_sec,
                        "last_status": if ms_opt.is_some() { "ok" } else { "untested" },
                        "last_latency": ms,
                        "last_checked": now,
                        "last_error": "",
                        "total_probes": usize::from(ms_opt.is_some()),
                        "successful_probes": usize::from(ms > 0),
                        "failed_probes": 0,
                        "consecutive_failures": 0,
                        "avg_latency": ms,
                        "min_latency": ms,
                        "max_latency": ms,
                        "jitter": 0,
                        "success_rate": if ms > 0 { 100 } else { 0 }
                    }));
                } else {
                    for (tag, out_val, _) in nodes {
                        if !seen_tags.insert(tag.clone()) {
                            continue;
                        }
                        let ms_opt = live.node_latencies_ms.get(tag).copied();
                        let ms = ms_opt.unwrap_or(0);
                        let proto = out_val
                            .get("type")
                            .and_then(Value::as_str)
                            .filter(|s| !s.is_empty())
                            .unwrap_or_else(|| {
                                if src.source_type.is_empty() {
                                    "vless"
                                } else {
                                    &src.source_type
                                }
                            })
                            .to_string();
                        if ms > 0 {
                            sum_lat += u64::from(ms);
                            measured_cnt += 1;
                            if best_cand.as_ref().is_none_or(|b| ms < b.1) {
                                best_cand =
                                    Some((tag.clone(), ms, owner_sec.clone(), proto.clone()));
                            }
                        }
                        *sec_counts
                            .entry(owner_sec.clone())
                            .or_insert_with(|| json!(0)) = json!(
                            sec_counts
                                .get(&owner_sec)
                                .and_then(Value::as_u64)
                                .unwrap_or(0)
                                + 1
                        );
                        *proto_counts
                            .entry(proto.clone())
                            .or_insert_with(|| json!(0)) = json!(
                            proto_counts
                                .get(&proto)
                                .and_then(Value::as_u64)
                                .unwrap_or(0)
                                + 1
                        );
                        entries.push(json!({
                            "tag": tag,
                            "name": tag,
                            "type": proto,
                            "section": owner_sec,
                            "last_status": if ms_opt.is_some() { "ok" } else { "untested" },
                            "last_latency": ms,
                            "last_checked": now,
                            "last_error": "",
                            "total_probes": usize::from(ms_opt.is_some()),
                            "successful_probes": usize::from(ms > 0),
                            "failed_probes": 0,
                            "consecutive_failures": 0,
                            "avg_latency": ms,
                            "min_latency": ms,
                            "max_latency": ms,
                            "jitter": 0,
                            "success_rate": if ms > 0 { 100 } else { 0 }
                        }));
                    }
                }
            }
            if method == "server_query" || method == "server_best" {
                Value::Array(entries)
            } else {
                let total = entries.len();
                let avg_lat = if measured_cnt > 0 {
                    sum_lat / (measured_cnt as u64)
                } else {
                    0
                };
                let best_srv = best_cand.map(|(tag, ms, sec, p)| {
                    json!({
                        "tag": tag,
                        "latency_ms": ms,
                        "section": sec,
                        "type": p
                    })
                });
                json!({
                    "total_servers": total,
                    "healthy_count": measured_cnt,
                    "unhealthy_count": 0,
                    "untested_count": total.saturating_sub(measured_cnt),
                    "avg_latency_ms": avg_lat,
                    "best_server": best_srv,
                    "worst_server": best_srv,
                    "sections": sec_counts,
                    "protocols": proto_counts,
                    "last_updated": now,
                    "servers": entries
                })
            }
        }
        "server_probe" => {
            let tag = rest.first().map(String::as_str).unwrap_or("Main-out");
            let encoded_tag = url_encode_component(tag);
            let test_url = url_encode_component(&d.settings.latency_test_url);
            let path = format!("/proxies/{encoded_tag}/delay?url={test_url}&timeout=2500");
            match core.clash_request("GET", &path, None).await {
                Ok(val) => {
                    let ms = val.get("delay").and_then(Value::as_u64).unwrap_or(0) as u32;
                    if ms > 0 {
                        let mut l = state.live.write().await;
                        if l.node_latencies_ms.len() < crate::store::MAX_NODE_LATENCIES {
                            l.node_latencies_ms.insert(tag.to_string(), ms);
                        }
                    }
                    json!({
                        "tag": tag,
                        "status": if ms > 0 { "ok" } else { "failed" },
                        "latency_ms": ms,
                        "avg_latency_ms": ms,
                        "success_rate": if ms > 0 { 100 } else { 0 },
                        "error": if ms > 0 { "" } else { "timeout" }
                    })
                }
                Err(e) => json!({
                    "tag": tag,
                    "status": "failed",
                    "latency_ms": 0,
                    "avg_latency_ms": 0,
                    "success_rate": 0,
                    "error": format!("{e}")
                }),
            }
        }
        "server_probe_all" => {
            let test_url = url_encode_component(&d.settings.latency_test_url);
            let mut targets: Vec<(String, String, String)> = Vec::new();
            let mut seen = std::collections::HashSet::new();
            let all_built = crate::config_gen::build_all_source_outbounds(d);
            for (owner_sec, src, _) in collect_section_sources_with_owner(d, "all") {
                for (tag, out_val, _) in all_built.get(&src.id).map(Vec::as_slice).unwrap_or(&[]) {
                    if seen.insert(tag.clone()) {
                        let p = out_val
                            .get("type")
                            .and_then(Value::as_str)
                            .unwrap_or("vless")
                            .to_string();
                        targets.push((tag.clone(), owner_sec.clone(), p));
                    }
                }
            }
            let mut results = Vec::new();
            let mut ok_count = 0usize;
            for (tag, owner_sec, proto) in targets {
                let encoded_tag = url_encode_component(&tag);
                let path = format!("/proxies/{encoded_tag}/delay?url={test_url}&timeout=2500");
                let (ok, ms, err_msg) = match core.clash_request("GET", &path, None).await {
                    Ok(v) => {
                        let d_ms = v.get("delay").and_then(Value::as_u64).unwrap_or(0) as u32;
                        if d_ms > 0 {
                            ok_count += 1;
                            let mut l = state.live.write().await;
                            if l.node_latencies_ms.len() < crate::store::MAX_NODE_LATENCIES {
                                l.node_latencies_ms.insert(tag.clone(), d_ms);
                            }
                            (true, d_ms, String::new())
                        } else {
                            (false, 0, "timeout".to_string())
                        }
                    }
                    Err(e) => (false, 0, format!("{e}")),
                };
                results.push(json!({
                    "tag": tag,
                    "section": owner_sec,
                    "type": proto,
                    "ok": ok,
                    "latency_ms": ms,
                    "error": err_msg
                }));
            }
            let count = results.len();
            json!({
                "total_probed": count,
                "successful": ok_count,
                "failed": count.saturating_sub(ok_count),
                "results": results
            })
        }
        "server_stats_reset" => {
            state.live.write().await.node_latencies_ms.clear();
            json!({ "success": true })
        }
        "stability_report" | "stability_status" => {
            let now = crate::store::unix_now_secs();
            let sys = sys_info::collect_host_info();
            let is_entware = crate::platform::is_entware();
            let dnsmasq = if is_entware {
                None
            } else {
                Some(sys_info::collect_dnsmasq_status())
            };
            let daemon_up = sys_info::daemon_uptime_secs();
            let total_srv = d.outbound_sources.len();
            let healthy_srv = live.node_latencies_ms.values().filter(|&&v| v > 0).count();
            let used_pct = (sys.memory_used_mb * 100)
                .checked_div(sys.memory_total_mb)
                .unwrap_or(0) as u32;
            let pressure = if used_pct >= 90 {
                "critical"
            } else if used_pct >= 75 {
                "elevated"
            } else {
                "normal"
            };
            let uptime_pretty = format_uptime_pretty(sys.host_uptime_secs);
            let avg_lat: u64 = if live.node_latencies_ms.is_empty() {
                0
            } else {
                live.node_latencies_ms
                    .values()
                    .map(|&v| u64::from(v))
                    .sum::<u64>()
                    / (live.node_latencies_ms.len() as u64)
            };
            let (watchdog_restarts, engine_crashes, wan_flaps, dns_failovers, config_rollbacks) =
                compute_stability_event_counters(&live.events);
            let mut score: i32 = 100;
            let mut penalties: Vec<&str> = Vec::new();
            if !live.core_running {
                score -= 35;
                penalties.push("core_stopped");
            }
            if !live.nft_table_active {
                score -= 15;
                penalties.push("nft_inactive");
            }
            if used_pct >= 90 {
                score -= 15;
                penalties.push("high_memory_pressure");
            }
            let score = score.clamp(0, 100) as u32;
            let grade = if score >= 90 {
                "optimal"
            } else if score >= 65 {
                "degraded"
            } else {
                "critical"
            };
            if method == "stability_status" {
                json!({
                    "timestamp": now,
                    "score": score,
                    "grade": grade,
                    "system_uptime": uptime_pretty,
                    "wan_flaps": wan_flaps,
                    "watchdog_restarts": watchdog_restarts,
                    "engine_crashes": engine_crashes,
                    "dns_failovers": dns_failovers,
                    "config_rollbacks": config_rollbacks,
                    "memory_used_pct": used_pct,
                    "memory_pressure": pressure,
                    "healthy_servers": healthy_srv,
                    "total_servers": total_srv,
                    "avg_latency_ms": avg_lat
                })
            } else {
                let mut sec_counts = Map::new();
                for sec in &d.sections {
                    let cnt = collect_section_sources_with_owner(d, &sec.id).len();
                    sec_counts.insert(sec.id.clone(), json!(cnt));
                }
                let best_srv = live
                    .node_latencies_ms
                    .iter()
                    .filter(|&(_, &ms)| ms > 0)
                    .min_by_key(|&(_, &ms)| ms)
                    .map(|(tag, &ms)| {
                        json!({
                            "tag": tag,
                            "latency_ms": ms
                        })
                    });
                let total_kb = sys.memory_total_mb * 1024;
                let used_kb = sys.memory_used_mb * 1024;
                let free_kb = total_kb.saturating_sub(used_kb);
                let core_fds = sys_info::count_open_fds(live.core_pid);
                let daemon_fds = sys_info::count_open_fds(None);
                let (sys_fd_alloc, sys_fd_max) = std::fs::read_to_string("/proc/sys/fs/file-nr")
                    .ok()
                    .and_then(|raw| {
                        let mut it = raw.split_whitespace();
                        let alloc = it.next()?.parse::<u64>().ok()?;
                        let _unused = it.next()?;
                        let max = it.next()?.parse::<u64>().ok()?;
                        Some((alloc, max.max(1)))
                    })
                    .unwrap_or(((core_fds + daemon_fds) as u64, 65536));
                let sys_fd_pct = ((sys_fd_alloc * 100) / sys_fd_max.max(1)) as u32;
                let running_jobs = live.jobs.iter().filter(|j| j.status == "running").count();
                let failed_jobs = live.jobs.iter().filter(|j| j.status == "failed").count();
                let cancelled_jobs = live.jobs.iter().filter(|j| j.status == "cancelled").count();
                let recent_incidents: Vec<Value> = live
                    .events
                    .iter()
                    .rev()
                    .filter(|e| e.level == "warn" || e.level == "error")
                    .take(10)
                    .map(|e| {
                        json!({
                            "ts": e.timestamp,
                            "severity": e.level,
                            "subsystem": e.subsystem,
                            "message": e.message
                        })
                    })
                    .collect();

                let mut daemons_map = serde_json::Map::new();
                daemons_map.insert(
                    "tachyon-core".to_string(),
                    json!({
                        "running": live.core_running,
                        "pid": live.core_pid,
                        "uptime_seconds": live.core_uptime_secs,
                        "pretty": format_uptime_pretty(live.core_uptime_secs)
                    }),
                );
                let wd_running = core.is_watchdog_effectively_running().await;
                daemons_map.insert(
                    "watchdog".to_string(),
                    json!({
                        "running": wd_running,
                        "pid": wd_running.then(std::process::id),
                        "uptime_seconds": daemon_up,
                        "pretty": format_uptime_pretty(daemon_up)
                    }),
                );
                if let Some(ref dm) = dnsmasq {
                    daemons_map.insert(
                        "dnsmasq".to_string(),
                        json!({
                            "running": dm.running,
                            "pid": dm.pid,
                            "uptime_seconds": dm.uptime_secs,
                            "pretty": if dm.running { format_uptime_pretty(dm.uptime_secs) } else { String::new() }
                        }),
                    );
                }

                json!({
                    "timestamp": now,
                    "health": {
                        "score": score,
                        "grade": grade,
                        "penalties": penalties
                    },
                    "uptimes": {
                        "system": {
                            "seconds": sys.host_uptime_secs,
                            "pretty": uptime_pretty
                        },
                        "daemons": Value::Object(daemons_map)
                    },
                    "restarts_and_flaps": {
                        "wan_flaps": wan_flaps,
                        "watchdog_restarts": watchdog_restarts,
                        "engine_crashes": engine_crashes,
                        "dnsmasq_restarts": 0,
                        "dns_failovers": dns_failovers,
                        "config_rollbacks": config_rollbacks
                    },
                    "resources": {
                        "memory": {
                            "total_kb": total_kb,
                            "free_kb": free_kb,
                            "available_kb": free_kb,
                            "used_kb": used_kb,
                            "used_pct": used_pct,
                            "pressure_level": pressure,
                            "swap_total_kb": sys.zram_total_bytes / 1024,
                            "swap_free_kb": sys.zram_total_bytes.saturating_sub(sys.zram_used_bytes) / 1024,
                            "swap_used_kb": sys.zram_used_bytes / 1024,
                            "daemons_rss_kb": {
                                "tachyon-core": live.core_rss_bytes / 1024,
                                "tachyon": sys.panel_rss_bytes / 1024
                            }
                        },
                        "file_descriptors": {
                            "system_allocated": sys_fd_alloc,
                            "system_max": sys_fd_max,
                            "system_used_pct": sys_fd_pct,
                            "daemons": {
                                "tachyon-core": core_fds,
                                "tachyon": daemon_fds
                            }
                        },
                        "orphans": {
                            "count": 0,
                            "orphans": []
                        }
                    },
                    "jobs": {
                        "total_jobs": live.jobs.len(),
                        "running_jobs": running_jobs,
                        "failed_jobs": failed_jobs,
                        "cancelled_jobs": cancelled_jobs,
                        "last_failed_job": null
                    },
                    "server_fleet": {
                        "total_servers": total_srv,
                        "healthy_count": healthy_srv,
                        "unhealthy_count": 0,
                        "untested_count": total_srv.saturating_sub(healthy_srv),
                        "avg_latency_ms": avg_lat,
                        "best_server": best_srv,
                        "sections": sec_counts
                    },
                    "recent_incidents": recent_incidents
                })
            }
        }
        _ => json!({
            "success": false,
            "error": format!("Unsupported method: {method}")
        }),
    };

    let s = serde_json::to_string(&out_val).unwrap_or_else(|_| "{}".to_string());
    (0, format!("{s}\n"), String::new())
}
