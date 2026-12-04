//! Pure geographic metadata helpers shared by the store and config compiler.

/// Build canonical snake_case XHTTP v1/v2 transport object from primary and nested `extra` layers.
fn build_xhttp_transport(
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

fn build_transport_object(params: &HashMap<String, String>) -> Option<Value> {
    let t = params
        .get("type")
        .map(String::as_str)
        .unwrap_or("tcp")
        .trim()
        .to_ascii_lowercase();
    let path = params
        .get("path")
        .filter(|s| !s.is_empty())
        .cloned()
        .unwrap_or_else(|| "/".to_string());
    let host = params
        .get("host")
        .map(|s| s.trim())
        .filter(|s| !s.is_empty());
    match t.as_str() {
        "ws" => {
            let mut obj = Map::new();
            obj.insert("type".into(), json!("ws"));
            obj.insert("path".into(), json!(path));
            if let Some(h) = host {
                obj.insert("headers".into(), json!({ "Host": h }));
            }
            Some(Value::Object(obj))
        }
        "httpupgrade" => {
            let mut obj = Map::new();
            obj.insert("type".into(), json!("httpupgrade"));
            obj.insert("path".into(), json!(path));
            if let Some(h) = host {
                obj.insert("host".into(), json!(h));
            }
            Some(Value::Object(obj))
        }
        "grpc" => Some(json!({
            "type": "grpc",
            "service_name": params
                .get("servicename")
                .or_else(|| params.get("serviceName"))
                .or_else(|| params.get("service_name"))
                .or_else(|| params.get("path"))
                .cloned()
                .unwrap_or_default(),
        })),
        "xhttp" | "splithttp" => {
            let mut primary = Map::new();
            for (k, v) in params {
                if !v.trim().is_empty() {
                    primary.insert(k.clone(), json!(v));
                }
            }
            primary.insert("path".into(), json!(path));
            if let Some(h) = host {
                primary.insert("host".into(), json!(h));
            }
            let extra_raw = primary.get("extra").cloned();
            Some(build_xhttp_transport(&primary, extra_raw.as_ref(), None))
        }
        "http" | "h2" => {
            let mut obj = Map::new();
            obj.insert("type".into(), json!("http"));
            obj.insert("path".into(), json!(path));
            if let Some(h) = host {
                let hosts: Vec<&str> = h
                    .split(',')
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .collect();
                if !hosts.is_empty() {
                    obj.insert("host".into(), json!(hosts));
                }
            }
            Some(Value::Object(obj))
        }
        _ => None,
    }
}

fn parse_first_port_str(raw: &str) -> Option<u16> {
    raw.split([',', '-'])
        .next()
        .map(str::trim)
        .and_then(|s| s.parse::<u16>().ok())
        .filter(|&p| p >= 1)
}

fn split_host_port(hp: &str, default_port: u16) -> Option<(String, u16)> {
    if let Some(rest) = hp.strip_prefix('[') {
        let (ipv6, after) = rest.split_once(']')?;
        if ipv6.is_empty() {
            return None;
        }
        let port = if after.is_empty() {
            default_port
        } else {
            let p = after.strip_prefix(':')?;
            parse_first_port_str(p)?
        };
        return Some((ipv6.to_string(), port));
    }
    if let Some((h, p)) = hp.rsplit_once(':')
        && !h.contains(':')
    {
        if h.is_empty() {
            return None;
        }
        return Some((h.to_string(), parse_first_port_str(p)?));
    }
    if hp.is_empty() {
        return None;
    }
    Some((hp.to_string(), default_port))
}

fn parse_query_params(q: &str) -> HashMap<String, String> {
    let normalized = if q.contains("&amp;") {
        std::borrow::Cow::Owned(q.replace("&amp;", "&"))
    } else {
        std::borrow::Cow::Borrowed(q)
    };
    let mut map = HashMap::new();
    for pair in normalized.split('&') {
        if pair.is_empty() {
            continue;
        }
        let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
        let key_orig = url_decode_percent(k);
        let val = url_decode_percent(v);
        let key_lc = key_orig.to_ascii_lowercase();
        if !key_orig.is_empty() && key_orig != key_lc {
            map.insert(key_orig, val.clone());
        }
        map.insert(key_lc, val);
    }
    map
}

fn url_decode(s: &str) -> String {
    let mut bytes = Vec::with_capacity(s.len());
    let raw = s.as_bytes();
    let mut i = 0;
    while i < raw.len() {
        if raw[i] == b'%' && i + 2 < raw.len() {
            if let Ok(hex_str) = std::str::from_utf8(&raw[i + 1..i + 3])
                && let Ok(b) = u8::from_str_radix(hex_str, 16)
            {
                bytes.push(b);
                i += 3;
                continue;
            }
        } else if raw[i] == b'+' {
            bytes.push(b' ');
            i += 1;
            continue;
        }
        bytes.push(raw[i]);
        i += 1;
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

pub(crate) fn extract_flag_emoji_country_code(label: &str) -> String {
    let chars: Vec<char> = label.chars().collect();
    for pair in chars.windows(2) {
        let c0 = pair[0] as u32;
        let c1 = pair[1] as u32;
        if (0x1F1E6..=0x1F1FF).contains(&c0) && (0x1F1E6..=0x1F1FF).contains(&c1) {
            let a = (b'A' + (c0 - 0x1F1E6) as u8) as char;
            let b = (b'A' + (c1 - 0x1F1E6) as u8) as char;
            return format!("{a}{b}");
        }
    }
    String::new()
}

/// Detect 2-letter ISO country code from Unicode flag emojis (`🇳🇱`, `🇫🇮`, `🇩🇪`, etc.),
/// Russian/English country names (`Нидерланды`, `Финляндия`, `Germany`, etc.), or ISO codes.
pub fn detect_country_code(label: &str) -> String {
    // 1. Decode any Unicode regional indicator symbol pair (U+1F1E6..=U+1F1FF)
    let flag_cc = extract_flag_emoji_country_code(label);
    if !flag_cc.is_empty() {
        return flag_cc;
    }

    // 2. Check Russian & English country names
    let lower = label.to_lowercase();
    for (kw, cc) in [
        ("нидерланды", "NL"),
        ("netherlands", "NL"),
        ("holland", "NL"),
        ("германия", "DE"),
        ("germany", "DE"),
        ("frankfurt", "DE"),
        ("финляндия", "FI"),
        ("finland", "FI"),
        ("helsinki", "FI"),
        ("швеция", "SE"),
        ("sweden", "SE"),
        ("stockholm", "SE"),
        ("эстония", "EE"),
        ("estonia", "EE"),
        ("латвия", "LV"),
        ("latvia", "LV"),
        ("литва", "LT"),
        ("lithuania", "LT"),
        ("польша", "PL"),
        ("poland", "PL"),
        ("warsaw", "PL"),
        ("франция", "FR"),
        ("france", "FR"),
        ("paris", "FR"),
        ("великобритания", "GB"),
        ("англия", "GB"),
        ("united kingdom", "GB"),
        ("london", "GB"),
        ("сша", "US"),
        ("usa", "US"),
        ("united states", "US"),
        ("турция", "TR"),
        ("turkey", "TR"),
        ("istanbul", "TR"),
        ("казахстан", "KZ"),
        ("kazakhstan", "KZ"),
        ("россия", "RU"),
        ("russia", "RU"),
        ("moscow", "RU"),
        ("австрия", "AT"),
        ("austria", "AT"),
        ("vienna", "AT"),
        ("швейцария", "CH"),
        ("switzerland", "CH"),
        ("zurich", "CH"),
        ("сингапур", "SG"),
        ("singapore", "SG"),
        ("япония", "JP"),
        ("japan", "JP"),
        ("tokyo", "JP"),
        ("корея", "KR"),
        ("korea", "KR"),
        ("seoul", "KR"),
        ("гонконг", "HK"),
        ("hong kong", "HK"),
        ("канада", "CA"),
        ("canada", "CA"),
        ("италия", "IT"),
        ("italy", "IT"),
        ("испания", "ES"),
        ("spain", "ES"),
        ("чехия", "CZ"),
        ("czech", "CZ"),
        ("оаэ", "AE"),
        ("uae", "AE"),
        ("dubai", "AE"),
    ] {
        if lower.contains(kw) {
            return cc.to_string();
        }
    }

    // 3. Check standalone uppercase 2-letter ISO codes
    for token in label.split(|c: char| !c.is_ascii_alphabetic()) {
        let up = token.to_ascii_uppercase();
        if matches!(
            up.as_str(),
            "NL" | "DE"
                | "FI"
                | "US"
                | "GB"
                | "UK"
                | "FR"
                | "SE"
                | "PL"
                | "TR"
                | "SG"
                | "JP"
                | "KR"
                | "HK"
                | "KZ"
                | "RU"
                | "AT"
                | "CH"
                | "EE"
                | "LV"
                | "LT"
                | "IE"
                | "BE"
                | "NO"
                | "DK"
                | "IT"
                | "ES"
                | "CZ"
                | "AE"
                | "CA"
                | "BR"
                | "IN"
                | "AU"
                | "UA"
                | "MD"
                | "RO"
                | "BG"
                | "GR"
                | "PT"
                | "HU"
                | "SK"
                | "SI"
                | "HR"
                | "RS"
                | "IL"
        ) {
            return if up == "UK" { "GB".to_string() } else { up };
        }
    }
    String::new()
}

#[cfg(test)]
mod tests {
    use super::{detect_country_code, extract_flag_emoji_country_code};

    #[test]
    fn flag_extraction_returns_first_regional_indicator_pair() {
        assert_eq!(extract_flag_emoji_country_code("🇳🇱 Amsterdam"), "NL");
        assert_eq!(extract_flag_emoji_country_code("🇩🇪 🇳🇱"), "DE");
        assert_eq!(extract_flag_emoji_country_code("No flag"), "");
    }

    #[test]
    fn country_detection_preserves_russian_english_and_city_aliases() {
        assert_eq!(detect_country_code("Нидерланды"), "NL");
        assert_eq!(detect_country_code("Germany"), "DE");
        assert_eq!(detect_country_code("Frankfurt"), "DE");
        assert_eq!(detect_country_code("Helsinki"), "FI");
        assert_eq!(detect_country_code("Tokyo"), "JP");
    }

    #[test]
    fn country_detection_preserves_standalone_iso_tokens() {
        assert_eq!(detect_country_code("NL Edge"), "NL");
        assert_eq!(detect_country_code("UK London"), "GB");
        assert_eq!(detect_country_code("Canada CA"), "CA");
        assert_eq!(detect_country_code("Unknown region"), "");
    }

    #[test]
    fn flag_country_takes_precedence_over_other_label_tokens() {
        assert_eq!(detect_country_code("🇳🇱 Germany"), "NL");
    }
}
