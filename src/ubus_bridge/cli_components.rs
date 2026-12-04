//! execute cli part components command handler extracted from the ubus bridge.

use super::{
    AppState, CliExecOutput, CoreManager, DAEMON_MODE, build_service_health_targets,
    build_ubus_ai_doctor_payload, crypto_gen, diagnostics, handle_reload_with_disk_sync,
    is_safe_sub_job_id,
    infer_domain_route_type, json_sections_store, next_job_seq, persist_json_sections,
    probe_service_target, resolve_subscription_cli_target, run_full_ubus_leak_check,
    sanitize_job_slug, sync_from_store_to_json_and_cache, sync_section_cache,
};
use serde_json::{Value, json};
use std::sync::Arc;
use std::time::Duration;
use tokio::process::Command;

pub(super) async fn execute_cli_part_components(
    method: &str,
    rest: &[String],
    state: &Arc<AppState>,
    core: &Arc<CoreManager>,
    d: &crate::store::RouterStoreData,
) -> Option<CliExecOutput> {
    let out_val = match method {
        "edition_preflight" => {
            let target = rest.first().map(String::as_str).unwrap_or("light");
            let with_core = rest
                .get(1)
                .map(|s| matches!(s.trim().to_ascii_lowercase().as_str(), "1" | "true" | "yes"))
                .unwrap_or(false);
            crate::updater::check_edition_switch_preflight(state, core, target, with_core).await
        }
        "switch_edition" => {
            let target = rest.first().map(String::as_str).unwrap_or("light");
            let with_core = rest
                .get(1)
                .map(|s| matches!(s.trim().to_ascii_lowercase().as_str(), "1" | "true" | "yes"))
                .unwrap_or(false);
            match crate::updater::switch_edition(core, target, with_core).await {
                Ok(val) => val,
                Err(err) => json!({
                    "success": false,
                    "ok": false,
                    "error": err,
                }),
            }
        }
        "component_install_version" => {
            let comp = rest.first().map(String::as_str).unwrap_or("tachyon-core");
            let tag = rest.get(1).map(String::as_str);
            Box::pin(crate::updater::start_component_action(
                core,
                comp,
                "install_version",
                tag,
            ))
            .await
        }
        "component_action" | "component_action_async" | "component_action_start" => {
            let comp = rest.first().map(String::as_str).unwrap_or("tachyon-core");
            let act = rest.get(1).map(String::as_str).unwrap_or("update");
            let variant = rest.get(2).map(String::as_str);
            if act == "set_language"
                && let Some(raw_lang) = variant
            {
                let lang = if raw_lang.trim().eq_ignore_ascii_case("en") {
                    "en"
                } else {
                    "ru"
                };
                {
                    let mut d = state.data.write().await;
                    d.settings.lang = lang.to_string();
                }
                let _ = state.save().await;
                if let Ok(mut store) = json_sections_store().write() {
                    if let Some(sec) = store.get_mut("settings").and_then(Value::as_object_mut) {
                        sec.insert("lang".to_string(), json!(lang));
                        if sec.contains_key("language") {
                            sec.insert("language".to_string(), json!(lang));
                        }
                    }
                    persist_json_sections(&store);
                }
                let job_id = format!("rust-lang-{lang}");
                let job_payload = json!({
                    "success": true,
                    "job_id": job_id,
                    "status": "completed",
                    "phase": "completed",
                    "running": false,
                    "completed": true,
                    "component": comp,
                    "action": act,
                    "changed": true,
                    "exit_code": 0,
                    "message": if lang == "en" { "Interface language updated" } else { "Язык интерфейса обновлён" }
                });
                let action_dir = crate::store::runtime_state_dir().join("component-actions");
                if std::fs::create_dir_all(&action_dir).is_ok() {
                    let _ = crypto_gen::write_json_if_changed(
                        action_dir.join(format!("{job_id}.json")),
                        &job_payload,
                    );
                }
                if cfg!(target_os = "linux") {
                    let arg_set = format!("luci.main.lang={lang}");
                    let _ = tokio::time::timeout(
                        Duration::from_secs(3),
                        Command::new("uci").args(["-q", "set", &arg_set]).status(),
                    )
                    .await;
                    let _ = tokio::time::timeout(
                        Duration::from_secs(3),
                        Command::new("uci").args(["-q", "commit", "luci"]).status(),
                    )
                    .await;
                }
                job_payload
            } else if method != "component_action"
                || matches!(
                    act,
                    "check_update"
                        | "install"
                        | "reinstall"
                        | "install_version"
                        | "install_tachyon_core"
                        | "install_stable"
                        | "install_extended"
                        | "install_extended_compressed"
                        | "install_tiny"
                        | "install_lx"
                )
            {
                Box::pin(crate::updater::start_component_action(
                    core, comp, act, variant,
                ))
                .await
            } else {
                let v = Box::pin(core.component_action(comp, act, variant)).await;
                let ok = v.get("ok").and_then(Value::as_bool).unwrap_or(true);
                let msg = v
                    .pointer("/result/message")
                    .or_else(|| v.pointer("/result/error"))
                    .and_then(Value::as_str)
                    .unwrap_or("OK");
                let public_comp = match comp.trim().to_ascii_lowercase().as_str() {
                    "tachyon-core" | "tachyon_core" | "tachyoncore" | "sing-box" | "sing_box"
                    | "singbox" => "tachyon-core",
                    _ => comp,
                };
                json!({
                    "success": ok,
                    "component": public_comp,
                    "action": act,
                    "status": if ok { "completed" } else { "failed" },
                    "running": false,
                    "completed": true,
                    "exit_code": if ok { 0 } else { 1 },
                    "message": msg,
                    "result": v
                })
            }
        }
        "component_action_status" => {
            let raw_job = rest.first().map(String::as_str).unwrap_or("");
            if raw_job.starts_with("rust-lang-") {
                let lang = if raw_job.ends_with("en") { "en" } else { "ru" };
                json!({
                    "success": true,
                    "job_id": raw_job,
                    "component": "tachyon",
                    "action": "set_language",
                    "status": "completed",
                    "phase": "completed",
                    "running": false,
                    "completed": true,
                    "changed": true,
                    "exit_code": 0,
                    "message": if lang == "en" { "Interface language updated" } else { "Язык интерфейса обновлён" }
                })
            } else {
                crate::updater::read_job_status(raw_job)
            }
        }
        "server_auto_configure" => {
            let proto = rest.first().map(String::as_str).unwrap_or("vless");
            crypto_gen::auto_configure_server(proto)
        }
        "component_list_releases" => {
            let comp = rest.first().map(String::as_str).unwrap_or("tachyon-core");
            let count = rest
                .get(1)
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(10);
            let page = rest
                .get(2)
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(1);
            Box::pin(crate::updater::list_releases(core, comp, count, page)).await
        }
        "list_update" | "list_update_async" => {
            Box::pin(crate::updater::start_list_update_async(core)).await
        }
        "list_update_if_due" => {
            Box::pin(crate::updater::start_list_update_if_due_async(core)).await
        }
        "list_update_status" => crate::updater::read_list_update_status(),
        "subscription_update" => {
            let target = rest.first().map(String::as_str).unwrap_or("");
            let selector = rest.get(1).map(String::as_str).unwrap_or("");
            let eff_target = resolve_subscription_cli_target(d, target, selector);
            match Box::pin(core.refresh_subscription_source(&eff_target)).await {
                Ok(cnt) => {
                    {
                        let d_now = state.data.read().await;
                        sync_section_cache(&d_now);
                    }
                    json!({
                        "success": true,
                        "job_id": "rust-sub-1",
                        "section": target,
                        "source_selector": selector,
                        "resolved_target": eff_target,
                        "status": "completed",
                        "running": false,
                        "completed": true,
                        "updated_sources": cnt,
                        "exit_code": 0
                    })
                }
                Err(e) => json!({
                    "success": false,
                    "job_id": "rust-sub-1",
                    "section": target,
                    "source_selector": selector,
                    "status": "failed",
                    "running": false,
                    "completed": true,
                    "exit_code": 1,
                    "error": e.to_string()
                }),
            }
        }
        "subscription_update_async" => {
            let target = rest.first().map(String::as_str).unwrap_or("").to_string();
            let selector = rest.get(1).map(String::as_str).unwrap_or("").to_string();
            let eff_target = resolve_subscription_cli_target(d, &target, &selector);
            let started_at = crate::store::unix_now_u64();
            let seq = next_job_seq();
            let job_id = format!(
                "rust-sub-{}-{started_at}-{seq}",
                sanitize_job_slug(if target.is_empty() { "all" } else { &target }),
            );
            let jobs_dir = crate::store::runtime_state_dir().join("subscription-jobs");
            let _ = std::fs::create_dir_all(&jobs_dir);
            let job_path = jobs_dir.join(format!("{job_id}.json"));
            let start_payload = json!({
                "success": true,
                "job_id": job_id,
                "section": target,
                "source_selector": selector,
                "source_index": selector,
                "resolved_target": eff_target,
                "started_at": started_at,
                "status": "running",
                "running": true,
                "completed": false,
                "message": "Subscription update started"
            });
            let _ = crypto_gen::write_json_if_changed(&job_path, &start_payload);
            let core_clone = Arc::clone(core);
            let state_clone = Arc::clone(state);
            let job_id_bg = job_id.clone();
            let job_path_bg = job_path.clone();
            let target_bg = target.clone();
            let selector_bg = selector.clone();
            let eff_bg = eff_target.clone();
            let work = Box::pin(async move {
                let done_payload = match core_clone.refresh_subscription_source(&eff_bg).await {
                    Ok(cnt) => {
                        {
                            let d_now = state_clone.data.read().await;
                            sync_section_cache(&d_now);
                        }
                        json!({
                            "success": true,
                            "job_id": job_id_bg,
                            "section": target_bg,
                            "source_selector": selector_bg,
                            "source_index": selector_bg,
                            "resolved_target": eff_bg,
                            "started_at": started_at,
                            "status": "completed",
                            "running": false,
                            "completed": true,
                            "updated_sources": cnt,
                            "exit_code": 0,
                            "message": "Subscription update completed"
                        })
                    }
                    Err(e) => json!({
                        "success": false,
                        "job_id": job_id_bg,
                        "section": target_bg,
                        "source_selector": selector_bg,
                        "source_index": selector_bg,
                        "resolved_target": eff_bg,
                        "started_at": started_at,
                        "status": "failed",
                        "running": false,
                        "completed": true,
                        "exit_code": 1,
                        "message": e.to_string()
                    }),
                };
                let _ = crypto_gen::write_json_if_changed(&job_path_bg, &done_payload);
                done_payload
            });
            if DAEMON_MODE.load(std::sync::atomic::Ordering::Acquire) {
                tokio::spawn(async move {
                    let _ = work.await;
                });
                start_payload
            } else {
                work.await
            }
        }
        "subscription_update_if_due" => {
            let target = rest.first().map(String::as_str);
            let selector = rest.get(1).map(String::as_str).unwrap_or("");
            let eff_target = target.map(|t| resolve_subscription_cli_target(d, t, selector));
            match Box::pin(core.refresh_due_subscriptions(eff_target.as_deref())).await {
                Ok(cnt) => {
                    if cnt > 0 {
                        let d_now = state.data.read().await;
                        sync_section_cache(&d_now);
                    }
                    json!({
                        "success": true,
                        "updated_sources": cnt,
                        "exit_code": 0
                    })
                }
                Err(e) => json!({
                    "success": false,
                    "updated_sources": 0,
                    "exit_code": 1,
                    "error": e.to_string()
                }),
            }
        }
        "component_updates_if_due" => {
            Box::pin(crate::updater::maybe_run_auto_update_tick(core)).await;
            json!({
                "success": true,
                "exit_code": 0
            })
        }
        "subscription_update_status" => {
            let job_id = rest.first().map(String::as_str).unwrap_or("");
            let mut result_val: Option<Value> = None;
            if is_safe_sub_job_id(job_id) {
                let job_path = crate::store::runtime_state_dir()
                    .join("subscription-jobs")
                    .join(format!("{job_id}.json"));
                if let Ok(raw) = std::fs::read_to_string(&job_path)
                    && let Ok(val) = serde_json::from_str::<Value>(&raw)
                {
                    result_val = Some(val);
                }
            }
            result_val.unwrap_or_else(|| {
                json!({
                    "success": false,
                    "job_id": job_id,
                    "status": "not_found",
                    "running": false,
                    "completed": false,
                    "exit_code": 1,
                    "error": "Subscription job not found"
                })
            })
        }
        "start" => match Box::pin(core.start()).await {
            Ok(()) => {
                {
                    let d_now = state.data.read().await;
                    sync_from_store_to_json_and_cache(&d_now);
                }
                json!({ "success": true })
            }
            Err(e) => json!({ "success": false, "error": format!("{e:#}") }),
        },
        "stop" => match Box::pin(core.stop()).await {
            Ok(()) => json!({ "success": true }),
            Err(e) => json!({ "success": false, "error": format!("{e:#}") }),
        },
        "restart" | "reload" => Box::pin(handle_reload_with_disk_sync(state, core)).await,
        "enable" | "disable" => {
            let init_script = &crate::platform::paths().init_script;
            if cfg!(target_os = "linux") && !crate::platform::is_entware() && init_script.is_file()
            {
                match tokio::time::timeout(
                    Duration::from_secs(10),
                    Command::new(init_script).arg(method).output(),
                )
                .await
                {
                    Ok(Ok(out)) if out.status.success() => json!({ "success": true }),
                    Ok(Ok(out)) => {
                        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
                        let msg = if stderr.is_empty() {
                            format!("init.d {method} exited with {:?}", out.status.code())
                        } else {
                            stderr
                        };
                        json!({ "success": false, "error": msg })
                    }
                    Ok(Err(e)) => json!({ "success": false, "error": format!("{e}") }),
                    Err(_) => json!({
                        "success": false,
                        "error": format!("timeout running {} {method}", init_script.display())
                    }),
                }
            } else {
                json!({ "success": true })
            }
        }
        "apply_quick_fix" => {
            let fix_id = rest.first().map(String::as_str).unwrap_or("restart_core");
            match Box::pin(diagnostics::apply_quick_fix_verified(
                state, core, fix_id, false, false,
            ))
            .await
            {
                Ok(res) => json!({
                    "success": res.ok,
                    "message": res.message,
                    "risk_tier": res.risk_tier,
                    "rolled_back": res.rolled_back,
                    "cooldown_blocked": res.cooldown_blocked,
                    "before_findings": res.before_findings,
                    "after_findings": res.after_findings,
                }),
                Err(e) => json!({
                    "success": false,
                    "message": e.to_string(),
                }),
            }
        }
        "ai_doctor" | "ai_doctor_last" => {
            Box::pin(build_ubus_ai_doctor_payload(state, core, method, rest)).await
        }
        "service_health_check" => {
            let sub = rest.first().map(String::as_str).unwrap_or("get-targets");
            match sub {
                "get-targets" => {
                    let is_all = rest.get(1).map(String::as_str) == Some("all");
                    Value::Array(build_service_health_targets(
                        &d.sections,
                        &d.outbound_sources,
                        &d.conditions,
                        is_all,
                    ))
                }
                "check-custom" | "check-domain" | "check-single" => {
                    let arg = rest.get(1).map(String::as_str).unwrap_or("example.com");
                    let mut section = "Custom".to_string();
                    let mut route_type = "connection".to_string();
                    let mut domain = arg.to_string();
                    if arg.trim_start().starts_with('{')
                        && let Ok(v) = serde_json::from_str::<Value>(arg)
                    {
                        if let Some(s) = v.get("section").and_then(Value::as_str) {
                            section = s.to_string();
                        }
                        if let Some(rt) = v.get("route_type").and_then(Value::as_str) {
                            route_type = rt.to_string();
                        }
                        if let Some(dom) = v.get("domain").and_then(Value::as_str) {
                            domain = dom.to_string();
                        }
                    } else if sub == "check-single" && rest.len() >= 4 {
                        section = rest[1].clone();
                        route_type = rest[2].clone();
                        domain = rest[3].clone();
                    } else {
                        route_type = infer_domain_route_type(
                            &domain,
                            &d.sections,
                            &d.outbound_sources,
                            &d.conditions,
                        );
                    }
                    let socks_proxy = (d.settings.proxy_mode == "socks" && route_type != "direct")
                        .then(|| "socks5h://127.0.0.1:1080".to_string());
                    let res = probe_service_target(section, route_type, domain, socks_proxy).await;
                    Value::Array(vec![res])
                }
                "check-batch" | "run" => {
                    let is_all = rest.get(1).map(String::as_str) == Some("all");
                    let targets = build_service_health_targets(
                        &d.sections,
                        &d.outbound_sources,
                        &d.conditions,
                        is_all,
                    );
                    let is_socks_mode = d.settings.proxy_mode == "socks";
                    let mut results = vec![Value::Null; targets.len()];
                    let mut set = tokio::task::JoinSet::new();
                    let mut next_idx = 0usize;
                    while next_idx < targets.len() || !set.is_empty() {
                        while set.len() < 4 && next_idx < targets.len() {
                            let idx = next_idx;
                            next_idx += 1;
                            let t = &targets[idx];
                            let sec = t
                                .get("section")
                                .and_then(Value::as_str)
                                .unwrap_or("Service")
                                .to_string();
                            let rt = t
                                .get("route_type")
                                .and_then(Value::as_str)
                                .unwrap_or("connection")
                                .to_string();
                            let dom = t
                                .get("domain")
                                .and_then(Value::as_str)
                                .unwrap_or("cp.cloudflare.com")
                                .to_string();
                            let socks_proxy = (is_socks_mode && rt != "direct")
                                .then(|| "socks5h://127.0.0.1:1080".to_string());
                            set.spawn(async move {
                                (idx, probe_service_target(sec, rt, dom, socks_proxy).await)
                            });
                        }
                        if let Some(Ok((idx, val))) = set.join_next().await
                            && idx < results.len()
                        {
                            results[idx] = val;
                        }
                    }
                    Value::Array(results)
                }
                _ => json!([]),
            }
        }
        "leak_check_async" | "leak_check_status" | "leak_check" => {
            let jobs_dir = crate::store::runtime_state_dir().join("leak-jobs");
            let _ = std::fs::create_dir_all(&jobs_dir);
            if method == "leak_check_async" {
                let now = crate::store::unix_now_secs();
                let job_id = format!("rust-leak-{}", crate::store::unix_now_u64());
                let job_path = jobs_dir.join(format!("{job_id}.json"));
                let latest_path = jobs_dir.join("latest.json");
                let init_payload = json!({
                    "success": true,
                    "job_id": job_id,
                    "status": "running",
                    "running": true,
                    "progress": 10,
                    "stage": "probing",
                    "started_at": now,
                });
                let _ = crypto_gen::write_json_if_changed(&job_path, &init_payload);
                let _ = crypto_gen::write_json_if_changed(&latest_path, &init_payload);
                let state_c = Arc::clone(state);
                let core_c = Arc::clone(core);
                let job_id_bg = job_id.clone();
                tokio::spawn(async move {
                    let data = run_full_ubus_leak_check(&state_c, &core_c).await;
                    let finished = crate::store::unix_now_secs();
                    let done_payload = json!({
                        "success": true,
                        "job_id": job_id_bg,
                        "status": "done",
                        "running": false,
                        "progress": 100,
                        "stage": "done",
                        "started_at": now,
                        "finished_at": finished,
                        "data": data,
                    });
                    let _ = crypto_gen::write_json_if_changed(&job_path, &done_payload);
                    let _ = crypto_gen::write_json_if_changed(&latest_path, &done_payload);
                });
                init_payload
            } else if method == "leak_check_status" {
                let job_id = rest.first().map(String::as_str).unwrap_or("");
                let target_path = if !job_id.is_empty() && is_safe_sub_job_id(job_id) {
                    jobs_dir.join(format!("{job_id}.json"))
                } else {
                    jobs_dir.join("latest.json")
                };
                if let Ok(raw) = std::fs::read_to_string(&target_path)
                    && let Ok(val) = serde_json::from_str::<Value>(&raw)
                {
                    val
                } else {
                    json!({
                        "success": false,
                        "job_id": job_id,
                        "status": "not_found",
                        "running": false,
                        "progress": 0,
                        "error": "Leak check job not found"
                    })
                }
            } else {
                Box::pin(run_full_ubus_leak_check(state, core)).await
            }
        }
        _ => return None,
    };
    let s = serde_json::to_string(&out_val).unwrap_or_else(|_| "{}".to_string());
    Some((0, format!("{s}\n"), String::new()))
}
