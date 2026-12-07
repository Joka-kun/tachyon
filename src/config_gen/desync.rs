use serde_json::{Map, Value, json};

use crate::store::{OutboundSource, RoutingSection};

struct DesyncParams<'a> {
    opts: &'a str,
    preset: &'a str,
    mode: &'a str,
    auto_tune: bool,
    fooling: &'a str,
    split_pos: &'a str,
    fake_ttl: u8,
    fake_sni: &'a str,
    sni_pool: &'a [String],
    repeats: u8,
    split_delay_ms: u32,
    tlsrec_first: bool,
    seqovl: u16,
    syndata: bool,
    wsize: u32,
    wscale: Option<u8>,
    host_fake: bool,
    fake_payload: &'a str,
    fake_tls: &'a str,
    ipfrag: bool,
    udp_fake: bool,
    udp_repeats: u8,
    udp_fake_ttl: u8,
    udp_fake_payload: &'a str,
    udp_out_range: &'a str,
    udp_keep_socket: &'a str,
    udplen: u16,
}

pub(super) const CS2_STUN_UDP_FAKE_PAYLOAD: &str = "0x000100502112a4425a4b4b7568477865706e64300006000951427a503a746e576b000000c0570004000003e7802a0008b6bcef7bb3f7289800250000002400046e001eff00080014aa4f94f91ff5cebedfec9e66add3dd9bb795ed6e802800042b1fb635";

fn gt_udp_desync_profile(preset: &str) -> Option<(u8, &'static str)> {
    match preset.trim().to_ascii_lowercase().as_str() {
        "gt1" => Some((1, "1-2")),
        "gt2" => Some((5, "1-2")),
        "gt3" => Some((5, "1-3")),
        "gt4" => Some((10, "1-4")),
        _ => None,
    }
}

fn normalize_split_pos_token(token: &str) -> String {
    let trimmed = token.trim();
    let lower = trimmed.to_ascii_lowercase();
    if let Some(rest) = lower
        .strip_prefix("sniext+")
        .or_else(|| lower.strip_prefix("sni+"))
        && let Ok(n) = rest.parse::<usize>()
        && n >= 1
    {
        return "sniext+1".to_string();
    }
    trimmed.to_string()
}

fn parse_split_pos_value(raw: &str) -> Value {
    let trimmed = raw.trim();
    if trimmed.contains(',') {
        let parts: Vec<Value> = trimmed
            .split(',')
            .map(str::trim)
            .filter(|p| !p.is_empty())
            .map(|p| {
                let norm = normalize_split_pos_token(p);
                if let Ok(n) = norm.parse::<i64>() {
                    json!(n)
                } else {
                    json!(norm)
                }
            })
            .collect();
        Value::Array(parts)
    } else {
        let norm = normalize_split_pos_token(trimmed);
        if let Ok(n) = norm.parse::<i64>() {
            json!(n)
        } else {
            json!(norm)
        }
    }
}

pub(crate) fn insert_desync_udp_fake_payload(obj: &mut Map<String, Value>, raw: &str) {
    let trimmed = raw.trim();
    if !trimmed.is_empty() {
        obj.insert("udp_fake_payload".into(), json!(trimmed));
    }
}

pub(crate) fn insert_desync_udp_out_range(obj: &mut Map<String, Value>, raw: &str) {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return;
    }
    if (1..=3).contains(&trimmed.len())
        && trimmed.bytes().all(|b| b.is_ascii_digit())
        && let Ok(n) = trimmed.parse::<u16>()
    {
        obj.insert("udp_out_range".into(), json!(n));
        return;
    }
    obj.insert("udp_out_range".into(), json!(trimmed));
}

pub(crate) fn insert_desync_udp_keep_socket(obj: &mut Map<String, Value>, raw: &str) {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return;
    }
    match trimmed.to_ascii_lowercase().as_str() {
        "1" | "true" | "yes" | "on" => {
            obj.insert("udp_keep_socket".into(), json!(true));
        }
        "0" | "false" | "no" | "off" => {
            obj.insert("udp_keep_socket".into(), json!(false));
        }
        _ => {
            obj.insert("udp_keep_socket".into(), json!(trimmed));
        }
    }
}

fn normalize_desync_arg_key(raw: &str) -> String {
    let stripped = raw.trim().strip_prefix("--").unwrap_or(raw.trim());
    let underscored = stripped.replace('-', "_").to_ascii_lowercase();
    underscored
        .strip_prefix("dpi_desync_")
        .unwrap_or(&underscored)
        .to_string()
}

pub fn parse_desync_args_to_outbound(args_str: &str, tag: &str, sandbox_mark: bool) -> Value {
    let mut obj = Map::new();
    obj.insert("type".into(), json!("desync"));
    obj.insert("tag".into(), json!(tag));

    let mut has_preset_or_mode = false;
    let mut is_auto_preset = false;
    let mut explicit_auto_tune = false;
    let mut is_hostfakesplit = false;
    let mut explicit_host_fake = false;

    for tok in args_str.split_whitespace() {
        let Some((k, v)) = tok.split_once('=') else {
            continue;
        };
        let key = k.trim();
        let val = v.trim();
        if key.is_empty() || val.is_empty() {
            continue;
        }
        match key {
            "preset" => {
                let p = if val == "adaptive" { "auto" } else { val };
                if p.eq_ignore_ascii_case("auto") {
                    is_auto_preset = true;
                }
                obj.insert("preset".into(), json!(p));
                has_preset_or_mode = true;
            }
            "mode" => {
                if val == "hostfakesplit" {
                    is_hostfakesplit = true;
                }
                obj.insert("mode".into(), json!(val));
                has_preset_or_mode = true;
            }
            "split_pos" => {
                obj.insert("split_pos".into(), parse_split_pos_value(val));
            }
            "fooling" => {
                obj.insert("fooling".into(), json!(val));
            }
            "fake_ttl" | "ttl" => {
                if let Ok(n) = val.parse::<u8>() {
                    obj.insert("fake_ttl".into(), json!(n.clamp(1, 128)));
                }
            }
            "fake_sni" => {
                obj.insert("fake_sni".into(), json!(val));
            }
            "repeats" => {
                if let Ok(n) = val.parse::<u8>() {
                    obj.insert("repeats".into(), json!(n.clamp(1, 16)));
                }
            }
            "split_delay_ms" => {
                if let Ok(n) = val.parse::<u32>() {
                    obj.insert("split_delay_ms".into(), json!(n.min(500)));
                }
            }
            "udp_fake" | "quic_fake" => {
                obj.insert("udp_fake".into(), json!(val == "true" || val == "1"));
            }
            "udp_repeats" => {
                if let Ok(n) = val.parse::<u8>() {
                    obj.insert("udp_repeats".into(), json!(n.clamp(1, 16)));
                }
            }
            "udp_fake_ttl" => {
                if let Ok(n) = val.parse::<u8>() {
                    obj.insert("udp_fake_ttl".into(), json!(n.clamp(1, 128)));
                }
            }
            "seqovl" => {
                if let Ok(n) = val.parse::<u16>() {
                    obj.insert("seqovl".into(), json!(n));
                }
            }
            "syndata" => {
                obj.insert("syndata".into(), json!(val == "true" || val == "1"));
            }
            "wsize" | "wssize" => {
                if let Some((win_s, scale_s)) = val.split_once(':') {
                    if let Ok(n) = win_s.trim().parse::<u32>() {
                        obj.insert("wsize".into(), json!(n));
                    }
                    if let Ok(sc) = scale_s.trim().parse::<u8>() {
                        obj.entry("wscale".to_string())
                            .or_insert_with(|| json!(sc.clamp(0, 14)));
                    }
                } else if let Ok(n) = val.parse::<u32>() {
                    obj.insert("wsize".into(), json!(n));
                }
            }
            "wscale" | "scale" => {
                if let Ok(n) = val.parse::<u8>() {
                    obj.insert("wscale".into(), json!(n.clamp(0, 14)));
                }
            }
            "badseq_increment" | "badseq" | "tcp_seq" => {
                if let Ok(n) = val.parse::<i32>() {
                    obj.insert("badseq_increment".into(), json!(n));
                }
            }
            "badack_increment" | "badack" | "tcp_ack" => {
                if let Ok(n) = val.parse::<i32>() {
                    obj.insert("badack_increment".into(), json!(n));
                }
            }
            "ipfrag" => {
                obj.insert("ipfrag".into(), json!(val == "true" || val == "1"));
            }
            "udplen" => {
                if let Ok(n) = val.parse::<u16>() {
                    obj.insert("udplen".into(), json!(n));
                }
            }
            "tlsrec_first" => {
                obj.insert("tlsrec_first".into(), json!(val == "true" || val == "1"));
            }
            "auto_tune" => {
                explicit_auto_tune = true;
                obj.insert("auto_tune".into(), json!(val == "true" || val == "1"));
            }
            "host_fake" => {
                explicit_host_fake = true;
                obj.insert("host_fake".into(), json!(val == "true" || val == "1"));
            }
            "sni_pool" => {
                let pool: Vec<Value> = val
                    .split(',')
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(|s| json!(s))
                    .collect();
                if !pool.is_empty() {
                    obj.insert("sni_pool".into(), Value::Array(pool));
                }
            }
            "fake_payload" => {
                obj.insert("fake_payload".into(), json!(val));
            }
            "fake_tls" => {
                obj.insert("fake_tls".into(), json!(val));
            }
            _ => match normalize_desync_arg_key(key).as_str() {
                "udp_fake_payload" => insert_desync_udp_fake_payload(&mut obj, val),
                "udp_out_range" => insert_desync_udp_out_range(&mut obj, val),
                "udp_keep_socket" => insert_desync_udp_keep_socket(&mut obj, val),
                _ => {}
            },
        }
    }

    if is_hostfakesplit && !explicit_host_fake {
        obj.insert("host_fake".into(), json!(true));
    }
    if !has_preset_or_mode {
        obj.insert("preset".into(), json!("auto"));
    } else if sandbox_mark && !explicit_auto_tune && !is_auto_preset {
        obj.insert("auto_tune".into(), json!(false));
    }
    if sandbox_mark {
        obj.insert(
            "routing_mark".into(),
            json!(crate::net_stack::BYPASS_FWMARK_U32),
        );
    }

    Value::Object(obj)
}

fn build_desync_outbound_json(tag: &str, p: &DesyncParams<'_>, with_defaults: bool) -> Value {
    if !p.opts.trim().is_empty() {
        let mut parsed = parse_desync_args_to_outbound(p.opts, tag, false);
        if let Some(obj) = parsed.as_object_mut() {
            if p.auto_tune && !obj.contains_key("auto_tune") {
                obj.insert("auto_tune".into(), json!(true));
            }
            if p.udp_fake && !obj.contains_key("udp_fake") {
                obj.insert("udp_fake".into(), json!(true));
            }
            if p.udp_repeats > 0 && !obj.contains_key("udp_repeats") {
                obj.insert("udp_repeats".into(), json!(p.udp_repeats));
            }
            if p.udp_fake_ttl > 0 && !obj.contains_key("udp_fake_ttl") {
                obj.insert("udp_fake_ttl".into(), json!(p.udp_fake_ttl.min(128)));
            }
            if p.udplen > 0 && !obj.contains_key("udplen") {
                obj.insert("udplen".into(), json!(p.udplen));
            }
            if !obj.contains_key("udp_fake_payload") {
                insert_desync_udp_fake_payload(obj, p.udp_fake_payload);
            }
            if !obj.contains_key("udp_out_range") {
                insert_desync_udp_out_range(obj, p.udp_out_range);
            }
            if !obj.contains_key("udp_keep_socket") {
                insert_desync_udp_keep_socket(obj, p.udp_keep_socket);
            }
        }
        return parsed;
    }
    let mut obj = Map::new();
    obj.insert("type".into(), json!("desync"));
    obj.insert("tag".into(), json!(tag));

    let preset_lc = p.preset.trim().to_ascii_lowercase();
    let gt_profile = gt_udp_desync_profile(&preset_lc);
    let has_udp_opts = p.udp_fake
        || p.udp_repeats > 0
        || !p.udp_fake_payload.trim().is_empty()
        || !p.udp_out_range.trim().is_empty()
        || !p.udp_keep_socket.trim().is_empty()
        || p.udplen > 0;
    let has_tcp_opts = !p.fake_sni.trim().is_empty()
        || !p.sni_pool.is_empty()
        || !p.split_pos.trim().is_empty()
        || !p.fooling.trim().is_empty()
        || !p.fake_payload.trim().is_empty()
        || !p.fake_tls.trim().is_empty()
        || p.tlsrec_first
        || p.seqovl > 0
        || p.syndata
        || p.host_fake
        || p.wsize > 0
        || p.wscale.is_some();

    let mut effective_mode: Option<&str> = None;
    if gt_profile.is_some() {
        let mode = if !p.mode.trim().is_empty() {
            p.mode.trim()
        } else {
            "none"
        };
        obj.insert("mode".into(), json!(mode));
        effective_mode = Some(mode);
    } else if preset_lc == "custom" {
        // tachyon-core DesyncPreset has no "custom" variant; resolve to explicit mode.
        let mode = if !p.mode.trim().is_empty() {
            p.mode.trim()
        } else if has_udp_opts && !has_tcp_opts {
            "none"
        } else {
            "fake_split"
        };
        obj.insert("mode".into(), json!(mode));
        effective_mode = Some(mode);
    } else if matches!(preset_lc.as_str(), "none" | "off" | "disabled") {
        obj.insert("mode".into(), json!("none"));
        effective_mode = Some("none");
    } else if !p.mode.trim().is_empty() && preset_lc.is_empty() {
        let mode = p.mode.trim();
        obj.insert("mode".into(), json!(mode));
        effective_mode = Some(mode);
    } else {
        let preset = if preset_lc.is_empty() || preset_lc == "adaptive" {
            "auto"
        } else {
            p.preset.trim()
        };
        obj.insert("preset".into(), json!(preset));
    }

    let is_adaptive_preset = gt_profile.is_none()
        && effective_mode.is_none()
        && (preset_lc.is_empty() || preset_lc == "auto" || preset_lc == "adaptive");

    if !is_adaptive_preset {
        let apply_tcp_defaults = with_defaults
            && gt_profile.is_none()
            && !matches!(
                effective_mode.map(str::to_ascii_lowercase).as_deref(),
                Some("none" | "off" | "disabled")
            );

        let pool: Vec<String> = p
            .sni_pool
            .iter()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        if !p.fake_sni.trim().is_empty() {
            obj.insert("fake_sni".into(), json!(p.fake_sni.trim()));
        } else if let Some(first) = pool.first() {
            obj.insert("fake_sni".into(), json!(first));
        } else if apply_tcp_defaults {
            obj.insert("fake_sni".into(), json!("ozon.ru"));
        }
        if !pool.is_empty() {
            obj.insert("sni_pool".into(), json!(pool));
        }

        let sp_raw = if !p.split_pos.trim().is_empty() {
            p.split_pos.trim()
        } else if apply_tcp_defaults {
            "sni"
        } else {
            ""
        };
        if !sp_raw.is_empty() {
            if sp_raw.contains(',') {
                let arr: Vec<Value> = sp_raw
                    .split(',')
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(|s| {
                        s.parse::<i64>()
                            .map(|n| json!(n))
                            .unwrap_or_else(|_| json!(s))
                    })
                    .collect();
                obj.insert("split_pos".into(), Value::Array(arr));
            } else if let Ok(n) = sp_raw.parse::<i64>() {
                obj.insert("split_pos".into(), json!(n));
            } else {
                obj.insert("split_pos".into(), json!(sp_raw));
            }
        }

        let fooling = if !p.fooling.trim().is_empty() {
            p.fooling.trim()
        } else if apply_tcp_defaults {
            "autottl"
        } else {
            ""
        };
        if !fooling.is_empty() {
            obj.insert("fooling".into(), json!(fooling));
        }
        if p.fake_ttl > 0 {
            obj.insert("fake_ttl".into(), json!(p.fake_ttl.min(128)));
        }
        if p.repeats > 0 {
            obj.insert("repeats".into(), json!(p.repeats));
        }
        if p.split_delay_ms > 0 {
            obj.insert("split_delay_ms".into(), json!(p.split_delay_ms));
        }
        if p.tlsrec_first {
            obj.insert("tlsrec_first".into(), json!(true));
        }
        if p.seqovl > 0 {
            obj.insert("seqovl".into(), json!(p.seqovl));
        }
        if p.syndata {
            obj.insert("syndata".into(), json!(true));
        }
        if p.wsize > 0 {
            obj.insert("wsize".into(), json!(p.wsize));
        }
        if let Some(ws) = p.wscale {
            obj.insert("wscale".into(), json!(ws.min(14)));
        }
        if p.host_fake {
            obj.insert("host_fake".into(), json!(true));
        }
        if !p.fake_payload.trim().is_empty() {
            obj.insert("fake_payload".into(), json!(p.fake_payload.trim()));
        }
        if !p.fake_tls.trim().is_empty() {
            obj.insert("fake_tls".into(), json!(p.fake_tls.trim()));
        }
        if p.ipfrag {
            obj.insert("ipfrag".into(), json!(true));
        }
        if p.auto_tune {
            obj.insert("auto_tune".into(), json!(true));
        }
    }
    if let Some((default_repeats, default_range)) = gt_profile {
        obj.insert("udp_fake".into(), json!(true));
        obj.insert(
            "udp_repeats".into(),
            json!(if p.udp_repeats > 0 {
                p.udp_repeats
            } else {
                default_repeats
            }),
        );
        if p.udp_fake_ttl > 0 {
            obj.insert("udp_fake_ttl".into(), json!(p.udp_fake_ttl.min(128)));
        }
        if !p.udp_fake_payload.trim().is_empty() {
            insert_desync_udp_fake_payload(&mut obj, p.udp_fake_payload);
        } else {
            obj.insert("udp_fake_payload".into(), json!(CS2_STUN_UDP_FAKE_PAYLOAD));
        }
        if !p.udp_out_range.trim().is_empty() {
            insert_desync_udp_out_range(&mut obj, p.udp_out_range);
        } else {
            obj.insert("udp_out_range".into(), json!(default_range));
        }
        if !p.udp_keep_socket.trim().is_empty() {
            insert_desync_udp_keep_socket(&mut obj, p.udp_keep_socket);
        } else {
            obj.insert("udp_keep_socket".into(), json!(true));
        }
    } else {
        if p.udp_fake {
            obj.insert("udp_fake".into(), json!(true));
        }
        if p.udp_repeats > 0 {
            obj.insert("udp_repeats".into(), json!(p.udp_repeats));
        }
        if p.udp_fake_ttl > 0 {
            obj.insert("udp_fake_ttl".into(), json!(p.udp_fake_ttl.min(128)));
        }
        insert_desync_udp_fake_payload(&mut obj, p.udp_fake_payload);
        insert_desync_udp_out_range(&mut obj, p.udp_out_range);
        insert_desync_udp_keep_socket(&mut obj, p.udp_keep_socket);
    }
    if p.udplen > 0 {
        obj.insert("udplen".into(), json!(p.udplen));
    }
    Value::Object(obj)
}

pub(super) fn apply_desync_settings_to_outbounds(
    outbounds: &mut [Value],
    settings: &crate::store::GlobalSettings,
) {
    let extra_map = {
        let raw = settings.desync_extra.trim();
        if raw.is_empty() {
            None
        } else {
            serde_json::from_str::<Map<String, Value>>(raw).ok()
        }
    };
    for ob in outbounds {
        let Some(obj) = ob.as_object_mut() else {
            continue;
        };
        if obj.get("type").and_then(Value::as_str) != Some("desync") {
            continue;
        }
        if settings.desync_addr_health && !obj.contains_key("address_health") {
            obj.insert(
                "address_health".into(),
                json!({
                    "enabled": true,
                    "fail_threshold": settings.desync_addr_fail_threshold.clamp(1, 10),
                    "quarantine_secs": settings.desync_addr_quarantine_secs.clamp(60, 7200),
                    "probe_attribution": settings.desync_addr_probe_attribution,
                }),
            );
        }
        if let Some(ref extra) = extra_map {
            for (k, v) in extra {
                if k == "type" || k == "tag" {
                    continue;
                }
                obj.insert(k.clone(), v.clone());
            }
        }
    }
}

pub(super) fn build_desync_outbound_from_source(src: &OutboundSource, tag: &str) -> Value {
    build_desync_outbound_json(
        tag,
        &DesyncParams {
            opts: &src.desync_opts,
            preset: &src.desync_preset,
            mode: &src.desync_mode,
            auto_tune: src.desync_auto_tune,
            fooling: &src.desync_fooling,
            split_pos: &src.desync_split_pos,
            fake_ttl: src.desync_ttl,
            fake_sni: &src.desync_fake_sni,
            sni_pool: &src.desync_sni_pool,
            repeats: src.desync_repeats,
            split_delay_ms: src.desync_split_delay_ms as u32,
            tlsrec_first: src.desync_tlsrec_first,
            seqovl: src.desync_seqovl,
            syndata: src.desync_syndata,
            wsize: src.desync_wsize as u32,
            wscale: src.desync_wscale,
            host_fake: src.desync_host_fake,
            fake_payload: &src.desync_fake_payload,
            fake_tls: &src.desync_fake_tls,
            ipfrag: src.desync_ipfrag,
            udp_fake: src.desync_quic_fake,
            udp_repeats: src.desync_udp_repeats,
            udp_fake_ttl: src.desync_udp_fake_ttl,
            udp_fake_payload: &src.desync_udp_fake_payload,
            udp_out_range: &src.desync_udp_out_range,
            udp_keep_socket: &src.desync_udp_keep_socket,
            udplen: src.desync_udplen,
        },
        true,
    )
}

pub(super) fn build_desync_outbound_from_section(sec: &RoutingSection, tag: &str) -> Value {
    build_desync_outbound_json(
        tag,
        &DesyncParams {
            opts: &sec.desync_opts,
            preset: &sec.desync_preset,
            mode: &sec.desync_mode,
            auto_tune: sec.desync_auto_tune,
            fooling: &sec.desync_fooling,
            split_pos: &sec.desync_split_pos,
            fake_ttl: sec.desync_fake_ttl,
            fake_sni: &sec.desync_fake_sni,
            sni_pool: &sec.desync_sni_pool,
            repeats: sec.desync_repeats,
            split_delay_ms: sec.desync_split_delay_ms,
            tlsrec_first: sec.desync_tlsrec_first,
            seqovl: sec.desync_seqovl,
            syndata: sec.desync_syndata,
            wsize: sec.desync_wsize,
            wscale: sec.desync_wscale,
            host_fake: sec.desync_host_fake,
            fake_payload: &sec.desync_fake_payload,
            fake_tls: &sec.desync_fake_tls,
            ipfrag: sec.desync_ipfrag,
            udp_fake: sec.desync_udp_fake,
            udp_repeats: sec.desync_udp_repeats,
            udp_fake_ttl: sec.desync_udp_fake_ttl,
            udp_fake_payload: &sec.desync_udp_fake_payload,
            udp_out_range: &sec.desync_udp_out_range,
            udp_keep_socket: &sec.desync_udp_keep_socket,
            udplen: sec.desync_udplen,
        },
        false,
    )
}

