//! XHTTP transport parsing, normalization and Core-compatible sanitization.

use serde_json::{Map, Value, json};

fn xhttp_value_present(val: &Value) -> bool {
    match val {
        Value::Null => false,
        Value::String(s) => !s.trim().is_empty(),
        Value::Array(a) => !a.is_empty(),
        Value::Object(m) => !m.is_empty(),
        Value::Bool(_) | Value::Number(_) => true,
    }
}

fn xhttp_parse_object(val: &Value) -> Option<Map<String, Value>> {
    match val {
        Value::Object(m) => Some(m.clone()),
        Value::String(s) => serde_json::from_str::<Value>(s.trim())
            .ok()
            .and_then(|v| v.as_object().cloned()),
        _ => None,
    }
}

fn xhttp_copy_present_fields(dst: &mut Map<String, Value>, src: &Map<String, Value>) {
    for (k, v) in src {
        if !matches!(k.as_str(), "extra" | "xhttpSettings" | "downloadSettings")
            && xhttp_value_present(v)
        {
            dst.insert(k.clone(), v.clone());
        }
    }
}

fn xhttp_merge_extra_layers(extra_val: &Value) -> Map<String, Value> {
    let mut merged = Map::new();
    let Some(extra) = xhttp_parse_object(extra_val) else {
        return merged;
    };
    xhttp_copy_present_fields(&mut merged, &extra);

    if let Some(xhttp_v) = extra.get("xhttpSettings")
        && let Some(xs) = xhttp_parse_object(xhttp_v)
    {
        xhttp_copy_present_fields(&mut merged, &xs);
        if let Some(inner_v) = xs.get("extra")
            && let Some(inner) = xhttp_parse_object(inner_v)
        {
            xhttp_copy_present_fields(&mut merged, &inner);
        }
    }

    if let Some(dl_v) = extra.get("downloadSettings")
        && let Some(dl) = xhttp_parse_object(dl_v)
        && let Some(dxs_v) = dl.get("xhttpSettings")
        && let Some(dxs) = xhttp_parse_object(dxs_v)
    {
        xhttp_copy_present_fields(&mut merged, &dxs);
        if let Some(inner_v) = dxs.get("extra")
            && let Some(inner) = xhttp_parse_object(inner_v)
        {
            xhttp_copy_present_fields(&mut merged, &inner);
        }
    }

    merged
}

fn xhttp_lookup<'a>(
    primary: &'a Map<String, Value>,
    extra: &'a Map<String, Value>,
    keys: &[&str],
) -> Option<&'a Value> {
    for &key in keys {
        for source in [primary, extra] {
            if let Some(v) = source.get(key)
                && xhttp_value_present(v)
            {
                return Some(v);
            }
        }
    }
    None
}

fn xhttp_parse_int_bound_val(val: &Value, min_val: i64) -> Option<i64> {
    let allow_neg_one = min_val < 0;
    let parsed = match val {
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                Some(i)
            } else if let Some(u) = n.as_u64() {
                i64::try_from(u).ok()
            } else if let Some(f) = n.as_f64()
                && f.is_finite()
                && f >= (min_val as f64) - 0.5
                && f <= (i64::MAX / 2) as f64
            {
                Some(f.round() as i64)
            } else {
                None
            }
        }
        Value::String(s) => parse_xhttp_int_bound(s, allow_neg_one),
        _ => None,
    }?;
    (parsed >= min_val).then_some(parsed)
}

fn xhttp_format_range(val: &Value, min_val: i64) -> Option<String> {
    if !xhttp_value_present(val) {
        return None;
    }
    if let Some(obj) = val.as_object() {
        let from_v = obj
            .get("from")
            .and_then(|v| xhttp_parse_int_bound_val(v, min_val))?;
        let to_v = obj
            .get("to")
            .and_then(|v| xhttp_parse_int_bound_val(v, min_val))?;
        let (lo, hi) = if from_v <= to_v {
            (from_v, to_v)
        } else {
            (to_v, from_v)
        };
        return Some(if lo == hi {
            lo.to_string()
        } else {
            format!("{lo}-{hi}")
        });
    }
    if let Some(arr) = val.as_array()
        && arr.len() == 2
    {
        let from_v = xhttp_parse_int_bound_val(&arr[0], min_val)?;
        let to_v = xhttp_parse_int_bound_val(&arr[1], min_val)?;
        let (lo, hi) = if from_v <= to_v {
            (from_v, to_v)
        } else {
            (to_v, from_v)
        };
        return Some(if lo == hi {
            lo.to_string()
        } else {
            format!("{lo}-{hi}")
        });
    }
    if let Some(single) = xhttp_parse_int_bound_val(val, min_val) {
        return Some(single.to_string());
    }
    let trimmed = val.as_str()?.trim();
    let rel_idx = trimmed.get(1..)?.find('-')?;
    let split_at = 1 + rel_idx;
    let allow_neg_one = min_val < 0;
    let from_v =
        parse_xhttp_int_bound(&trimmed[..split_at], allow_neg_one).filter(|&v| v >= min_val)?;
    let to_v =
        parse_xhttp_int_bound(&trimmed[split_at + 1..], allow_neg_one).filter(|&v| v >= min_val)?;
    let (lo, hi) = if from_v <= to_v {
        (from_v, to_v)
    } else {
        (to_v, from_v)
    };
    Some(if lo == hi {
        lo.to_string()
    } else {
        format!("{lo}-{hi}")
    })
}

fn xhttp_parse_bool(val: &Value) -> Option<bool> {
    match val {
        Value::Bool(b) => Some(*b),
        Value::Number(n) => n.as_i64().map(|i| i != 0),
        Value::String(s) => match s.trim().to_ascii_lowercase().as_str() {
            "1" | "true" | "yes" | "on" => Some(true),
            "0" | "false" | "no" | "off" => Some(false),
            _ => None,
        },
        _ => None,
    }
}

fn xhttp_value_str(val: &Value) -> Option<String> {
    match val {
        Value::String(s) => {
            let t = s.trim();
            (!t.is_empty()).then(|| t.to_string())
        }
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    }
}

fn xhttp_match_enum<'a>(val: &Value, allowed: &[&'a str]) -> Option<&'a str> {
    let raw = xhttp_value_str(val)?;
    let lc = raw.to_ascii_lowercase();
    allowed
        .iter()
        .copied()
        .find(|cand| cand.eq_ignore_ascii_case(&lc))
}

fn xhttp_normalize_xmux(val: &Value) -> Option<Value> {
    let src = xhttp_parse_object(val)?;
    let empty = Map::new();
    let mut out = Map::new();

    for (out_key, aliases) in [
        (
            "max_concurrency",
            &["maxConcurrency", "max_concurrency"][..],
        ),
        (
            "max_connections",
            &["maxConnections", "max_connections"][..],
        ),
        (
            "c_max_reuse_times",
            &["cMaxReuseTimes", "c_max_reuse_times"][..],
        ),
        (
            "h_max_request_times",
            &["hMaxRequestTimes", "h_max_request_times"][..],
        ),
    ] {
        if let Some(v) = xhttp_lookup(&src, &empty, aliases)
            && let Some(r) = xhttp_format_range(v, 0)
        {
            out.insert(out_key.into(), json!(r));
        }
    }
    if let Some(v) = xhttp_lookup(
        &src,
        &empty,
        &["hMaxReusableSecs", "h_max_reusable_secs", "maxReusableSecs"],
    ) && let Some(r) = xhttp_format_range(v, 0)
    {
        out.insert("h_max_reusable_secs".into(), json!(r));
    }
    if let Some(v) = xhttp_lookup(&src, &empty, &["hKeepAlivePeriod", "h_keep_alive_period"])
        && let Some(i) = xhttp_parse_int_bound_val(v, 0)
    {
        out.insert("h_keep_alive_period".into(), json!(i));
    }

    for k in ["max_connections", "max_concurrency"] {
        if matches!(out.get(k).and_then(Value::as_str), Some("0" | "0-0")) {
            out.remove(k);
        }
    }
    if out.contains_key("max_connections") && out.contains_key("max_concurrency") {
        out.remove("max_concurrency");
    }

    (!out.is_empty()).then_some(Value::Object(out))
}

fn xhttp_normalize_headers(val: &Value) -> Option<Value> {
    let src = xhttp_parse_object(val)?;
    let mut out = Map::new();
    for (k, v) in src {
        let key = k.trim();
        if key.is_empty() {
            continue;
        }
        if let Some(arr) = v.as_array() {
            if let Some(first) = arr.iter().find_map(xhttp_value_str) {
                out.insert(key.to_string(), json!(first));
            }
        } else if let Some(s) = xhttp_value_str(&v) {
            out.insert(key.to_string(), json!(s));
        }
    }
    (!out.is_empty()).then_some(Value::Object(out))
}

/// Build canonical snake_case XHTTP v1/v2 transport object from primary and nested `extra` layers.
pub(super) fn build_xhttp_transport(
    primary: &Map<String, Value>,
    extra_raw: Option<&Value>,
    default_host: Option<&str>,
) -> Value {
    let extra = extra_raw.map(xhttp_merge_extra_layers).unwrap_or_default();
    let mode = xhttp_lookup(primary, &extra, &["mode"])
        .and_then(|v| xhttp_match_enum(v, &["auto", "packet-up", "stream-up", "stream-one"]))
        .unwrap_or("auto");
    let path = xhttp_lookup(primary, &extra, &["path"])
        .and_then(xhttp_value_str)
        .unwrap_or_else(|| "/".to_string());
    let host = xhttp_lookup(primary, &extra, &["host"])
        .and_then(xhttp_value_str)
        .or_else(|| {
            default_host
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(String::from)
        });

    let mut tr = Map::new();
    tr.insert("type".into(), json!("xhttp"));
    tr.insert("mode".into(), json!(mode));
    tr.insert("path".into(), json!(path));
    if let Some(h) = host {
        tr.insert("host".into(), json!(h));
    }

    if let Some(v) = xhttp_lookup(
        primary,
        &extra,
        &["xPaddingBytes", "x_padding_bytes", "xpaddingbytes"],
    ) && let Some(r) = xhttp_format_range(v, 1)
    {
        tr.insert("x_padding_bytes".into(), json!(r));
    }
    if let Some(v) = xhttp_lookup(
        primary,
        &extra,
        &[
            "noGRPCHeader",
            "noGrpcHeader",
            "no_grpc_header",
            "nogrpcheader",
        ],
    ) && let Some(b) = xhttp_parse_bool(v)
    {
        tr.insert("no_grpc_header".into(), json!(b));
    }
    if let Some(v) = xhttp_lookup(
        primary,
        &extra,
        &["noSSEHeader", "noSseHeader", "no_sse_header", "nosseheader"],
    ) && let Some(b) = xhttp_parse_bool(v)
    {
        tr.insert("no_sse_header".into(), json!(b));
    }
    if let Some(v) = xhttp_lookup(
        primary,
        &extra,
        &["scMaxEachPostBytes", "sc_max_each_post_bytes"],
    ) && let Some(r) = xhttp_format_range(v, 1)
    {
        tr.insert("sc_max_each_post_bytes".into(), json!(r));
    }
    if let Some(v) = xhttp_lookup(
        primary,
        &extra,
        &["scMinPostsIntervalMs", "sc_min_posts_interval_ms"],
    ) && let Some(r) = xhttp_format_range(v, 0)
    {
        tr.insert("sc_min_posts_interval_ms".into(), json!(r));
    }
    if let Some(v) = xhttp_lookup(
        primary,
        &extra,
        &["scStreamUpServerSecs", "sc_stream_up_server_secs"],
    ) && let Some(r) = xhttp_format_range(v, -1)
    {
        tr.insert("sc_stream_up_server_secs".into(), json!(r));
    }
    if let Some(v) = xhttp_lookup(
        primary,
        &extra,
        &["scMaxBufferedPosts", "sc_max_buffered_posts"],
    ) && let Some(i) = xhttp_parse_int_bound_val(v, 1)
    {
        tr.insert("sc_max_buffered_posts".into(), json!(i));
    }
    if let Some(v) = xhttp_lookup(
        primary,
        &extra,
        &["scMaxConcurrentPosts", "sc_max_concurrent_posts"],
    ) && let Some(i) = xhttp_parse_int_bound_val(v, 1)
    {
        tr.insert("sc_max_concurrent_posts".into(), json!(i));
    }
    if let Some(v) = xhttp_lookup(
        primary,
        &extra,
        &["serverMaxHeaderBytes", "server_max_header_bytes"],
    ) && let Some(i) = xhttp_parse_int_bound_val(v, 1)
    {
        tr.insert("server_max_header_bytes".into(), json!(i));
    }

    if let Some(v) = xhttp_lookup(
        primary,
        &extra,
        &[
            "sessionPlacement",
            "SessionIDPlacement",
            "sessionIDPlacement",
            "sessionIdPlacement",
            "session_placement",
            "session_id_placement",
        ],
    ) && let Some(m) = xhttp_match_enum(v, &["path", "query", "header", "cookie"])
    {
        tr.insert("session_placement".into(), json!(m));
    }
    if let Some(v) = xhttp_lookup(
        primary,
        &extra,
        &[
            "sessionKey",
            "SessionIDKey",
            "sessionIDKey",
            "sessionIdKey",
            "session_key",
            "session_id_key",
        ],
    ) && let Some(s) = xhttp_value_str(v)
    {
        tr.insert("session_key".into(), json!(s));
    }
    if let Some(v) = xhttp_lookup(
        primary,
        &extra,
        &[
            "sessionTable",
            "SessionIDTable",
            "sessionIDTable",
            "sessionIdTable",
            "session_table",
            "session_id_table",
        ],
    ) && let Some(s) = xhttp_value_str(v)
    {
        tr.insert("session_table".into(), json!(s));
    }
    if let Some(v) = xhttp_lookup(
        primary,
        &extra,
        &[
            "sessionLength",
            "SessionIDLength",
            "sessionIDLength",
            "sessionIdLength",
            "session_length",
            "session_id_length",
        ],
    ) && let Some(r) = xhttp_format_range(v, 1)
    {
        tr.insert("session_length".into(), json!(r));
    }
    if tr.contains_key("session_table")
        && tr
            .get("session_length")
            .and_then(Value::as_str)
            .is_none_or(|s| s.trim().is_empty())
    {
        tr.remove("session_table");
    }
    if let Some(v) = xhttp_lookup(primary, &extra, &["seqPlacement", "seq_placement"])
        && let Some(m) = xhttp_match_enum(v, &["path", "query", "header", "cookie"])
    {
        tr.insert("seq_placement".into(), json!(m));
    }
    if let Some(v) = xhttp_lookup(primary, &extra, &["seqKey", "seq_key"])
        && let Some(s) = xhttp_value_str(v)
    {
        tr.insert("seq_key".into(), json!(s));
    }
    if let Some(v) = xhttp_lookup(
        primary,
        &extra,
        &["uplinkDataPlacement", "uplink_data_placement"],
    ) && let Some(m) = xhttp_match_enum(v, &["body", "auto", "header", "cookie"])
        && (mode == "packet-up" || !matches!(m, "header" | "cookie"))
    {
        tr.insert("uplink_data_placement".into(), json!(m));
    }
    if let Some(v) = xhttp_lookup(primary, &extra, &["uplinkDataKey", "uplink_data_key"])
        && let Some(s) = xhttp_value_str(v)
    {
        tr.insert("uplink_data_key".into(), json!(s));
    }
    if let Some(v) = xhttp_lookup(primary, &extra, &["uplinkChunkSize", "uplink_chunk_size"])
        && let Some(r) = xhttp_format_range(v, 1)
    {
        tr.insert("uplink_chunk_size".into(), json!(r));
    }
    if let Some(v) = xhttp_lookup(
        primary,
        &extra,
        &["uplinkHttpMethod", "uplinkHTTPMethod", "uplink_http_method"],
    ) && let Some(m) = xhttp_match_enum(v, &["POST", "GET"])
    {
        tr.insert("uplink_http_method".into(), json!(m));
    }
    if let Some(v) = xhttp_lookup(
        primary,
        &extra,
        &["xPaddingObfsMode", "x_padding_obfs_mode"],
    ) && let Some(b) = xhttp_parse_bool(v)
    {
        tr.insert("x_padding_obfs_mode".into(), json!(b));
    }
    if let Some(v) = xhttp_lookup(
        primary,
        &extra,
        &["xPaddingPlacement", "x_padding_placement"],
    ) && let Some(m) = xhttp_match_enum(v, &["cookie", "header", "query", "queryInHeader"])
    {
        tr.insert("x_padding_placement".into(), json!(m));
    }
    if let Some(v) = xhttp_lookup(primary, &extra, &["xPaddingKey", "x_padding_key"])
        && let Some(s) = xhttp_value_str(v)
    {
        tr.insert("x_padding_key".into(), json!(s));
    }
    if let Some(v) = xhttp_lookup(primary, &extra, &["xPaddingHeader", "x_padding_header"])
        && let Some(s) = xhttp_value_str(v)
    {
        tr.insert("x_padding_header".into(), json!(s));
    }
    if let Some(v) = xhttp_lookup(primary, &extra, &["xPaddingMethod", "x_padding_method"])
        && let Some(m) = xhttp_match_enum(v, &["repeat-x", "tokenish"])
    {
        tr.insert("x_padding_method".into(), json!(m));
    }
    if let Some(v) = xhttp_lookup(primary, &extra, &["headers"])
        && let Some(hdrs) = xhttp_normalize_headers(v)
    {
        tr.insert("headers".into(), hdrs);
    }
    if let Some(v) = xhttp_lookup(primary, &extra, &["xmux"])
        && let Some(xmux) = xhttp_normalize_xmux(v)
    {
        tr.insert("xmux".into(), xmux);
    }

    Value::Object(tr)
}

fn parse_xhttp_int_bound(raw: &str, allow_neg_one: bool) -> Option<i64> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let min_val = if allow_neg_one { -1 } else { 0 };
    if let Ok(n) = trimmed.parse::<i64>() {
        return (n >= min_val).then_some(n);
    }
    if let Ok(f) = trimmed.parse::<f64>()
        && f.is_finite()
        && f >= (min_val as f64) - 0.5
        && f <= (i64::MAX / 2) as f64
    {
        let n = f.round() as i64;
        return (n >= min_val).then_some(n);
    }
    None
}

fn normalize_xhttp_range_value(val: &mut Value, allow_neg_one: bool) {
    let min_val = if allow_neg_one { -1 } else { 0 };
    match val {
        Value::Number(n) => {
            if n.as_i64().is_none()
                && n.as_u64().is_none()
                && let Some(f) = n.as_f64()
                && f.is_finite()
                && f >= (min_val as f64) - 0.5
                && f <= (i64::MAX / 2) as f64
            {
                let i = f.round() as i64;
                if i >= min_val {
                    *val = json!(i);
                }
            }
        }
        Value::String(s) => {
            let trimmed = s.trim().to_string();
            if let Some(i) = parse_xhttp_int_bound(&trimmed, allow_neg_one) {
                *val = json!(i.to_string());
            } else if let Some(rel_idx) = trimmed.get(1..).and_then(|tail| tail.find('-')) {
                let split_at = 1 + rel_idx;
                let left = &trimmed[..split_at];
                let right = &trimmed[split_at + 1..];
                if let (Some(a), Some(b)) = (
                    parse_xhttp_int_bound(left, allow_neg_one),
                    parse_xhttp_int_bound(right, allow_neg_one),
                ) {
                    let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
                    *val = json!(format!("{lo}-{hi}"));
                }
            }
        }
        Value::Object(obj) => {
            let parse_bound_val = |v: &Value| -> Option<i64> {
                if let Some(i) = v.as_i64() {
                    return (i >= min_val).then_some(i);
                }
                if let Some(u) = v.as_u64() {
                    return i64::try_from(u).ok();
                }
                if let Some(f) = v.as_f64()
                    && f.is_finite()
                    && f >= (min_val as f64) - 0.5
                    && f <= (i64::MAX / 2) as f64
                {
                    let i = f.round() as i64;
                    return (i >= min_val).then_some(i);
                }
                v.as_str()
                    .and_then(|raw| parse_xhttp_int_bound(raw, allow_neg_one))
            };
            if let (Some(from_v), Some(to_v)) = (
                obj.get("from").and_then(parse_bound_val),
                obj.get("to").and_then(parse_bound_val),
            ) {
                let (lo, hi) = if from_v <= to_v {
                    (from_v, to_v)
                } else {
                    (to_v, from_v)
                };
                *val = if lo == hi {
                    json!(lo.to_string())
                } else {
                    json!(format!("{lo}-{hi}"))
                };
            }
        }
        _ => {}
    }
}

fn normalize_xhttp_int_value(val: &mut Value) {
    match val {
        Value::Number(n) => {
            if n.as_i64().is_none()
                && n.as_u64().is_none()
                && let Some(f) = n.as_f64()
                && f.is_finite()
                && f >= -0.5
                && f <= (i64::MAX / 2) as f64
            {
                let i = f.round() as i64;
                if i >= 0 {
                    *val = json!(i);
                }
            }
        }
        Value::String(s) => {
            if let Some(i) = parse_xhttp_int_bound(s, false) {
                *val = json!(i);
            }
        }
        _ => {}
    }
}

fn sanitize_xhttp_object(obj: &mut Map<String, Value>) {
    obj.remove("c_max_lifetime_ms");
    obj.remove("cMaxLifetimeMs");
    for key in [
        "sc_max_each_post_bytes",
        "scMaxEachPostBytes",
        "sc_min_posts_interval_ms",
        "scMinPostsIntervalMs",
        "x_padding_bytes",
        "xPaddingBytes",
        "session_length",
        "sessionLength",
        "sessionIDLength",
        "session_id_length",
        "uplink_chunk_size",
        "uplinkChunkSize",
        "max_concurrency",
        "maxConcurrency",
        "max_connections",
        "maxConnections",
        "c_max_reuse_times",
        "cMaxReuseTimes",
        "h_max_request_times",
        "hMaxRequestTimes",
        "h_max_reusable_secs",
        "hMaxReusableSecs",
    ] {
        if let Some(v) = obj.get_mut(key) {
            normalize_xhttp_range_value(v, false);
        }
    }
    for key in ["sc_stream_up_server_secs", "scStreamUpServerSecs"] {
        if let Some(v) = obj.get_mut(key) {
            normalize_xhttp_range_value(v, true);
        }
    }
    for key in [
        "sc_max_concurrent_posts",
        "scMaxConcurrentPosts",
        "sc_max_buffered_posts",
        "scMaxBufferedPosts",
        "server_max_header_bytes",
        "serverMaxHeaderBytes",
        "h_keep_alive_period",
        "hKeepAlivePeriod",
    ] {
        if let Some(v) = obj.get_mut(key) {
            normalize_xhttp_int_value(v);
        }
    }
    for nested_key in [
        "extra",
        "xmux",
        "download_settings",
        "downloadSettings",
        "xhttp_settings",
        "xhttpSettings",
        "transport",
    ] {
        if let Some(Value::Object(nested)) = obj.get_mut(nested_key) {
            sanitize_xhttp_object(nested);
        }
    }
}

pub(super) fn sanitize_xhttp_transports(outbounds: &mut [Value]) {
    for ob in outbounds {
        if let Some(tr) = ob.get_mut("transport").and_then(Value::as_object_mut)
            && tr.get("type").and_then(Value::as_str).is_some_and(|t| {
                t.eq_ignore_ascii_case("xhttp") || t.eq_ignore_ascii_case("splithttp")
            })
        {
            sanitize_xhttp_object(tr);
            if let Some(xmux_val) = tr.get("xmux").cloned() {
                if let Some(cleaned) = xhttp_normalize_xmux(&xmux_val) {
                    tr.insert("xmux".into(), cleaned);
                } else {
                    tr.remove("xmux");
                }
            }
            for int_field in [
                "sc_max_concurrent_posts",
                "server_max_header_bytes",
                "sc_max_buffered_posts",
            ] {
                if tr.get(int_field).is_some_and(|v| !v.is_number()) {
                    tr.remove(int_field);
                }
            }
            let mode = tr.get("mode").and_then(Value::as_str).unwrap_or("");
            if mode != "packet-up"
                && matches!(
                    tr.get("uplink_data_placement").and_then(Value::as_str),
                    Some("header" | "cookie")
                )
            {
                tr.remove("uplink_data_placement");
            }
            if tr.contains_key("session_table")
                && tr
                    .get("session_length")
                    .and_then(Value::as_str)
                    .is_none_or(|s| s.trim().is_empty())
            {
                tr.remove("session_table");
            }
        }
    }
}
