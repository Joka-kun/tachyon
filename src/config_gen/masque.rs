//! MASQUE-specific normalization, validation, and outbound construction.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as B64_STD;
use serde_json::{Map, Value, json};

use super::{OutboundSource, split_host_port};

pub(super) fn normalize_masque_key_b64(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if trimmed.contains("-----BEGIN") {
        trimmed
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty() && !line.starts_with("-----"))
            .collect::<Vec<_>>()
            .concat()
    } else {
        trimmed.split_whitespace().collect::<Vec<_>>().concat()
    }
}

fn read_der_tlv(data: &[u8], pos: usize) -> Option<(u8, &[u8], usize)> {
    let &tag = data.get(pos)?;
    let &len_byte = data.get(pos + 1)?;
    let (len, val_start) = if len_byte < 0x80 {
        (len_byte as usize, pos + 2)
    } else {
        let num_octets = (len_byte & 0x7f) as usize;
        if num_octets == 0 || num_octets > 3 {
            return None;
        }
        let len_bytes = data.get(pos + 2..pos + 2 + num_octets)?;
        if len_bytes[0] == 0 {
            return None;
        }
        let mut len = 0usize;
        for &b in len_bytes {
            len = (len << 8) | (b as usize);
        }
        if len < 128 {
            return None;
        }
        (len, pos + 2 + num_octets)
    };
    let val_end = val_start.checked_add(len)?;
    let val = data.get(val_start..val_end)?;
    Some((tag, val, val_end))
}

// Parameters for y² = x³ - 3x + b (mod p) and the private scalar range 1..n.
struct MasqueEcCurve {
    bytes: usize,
    p: &'static str,
    b: &'static str,
    n: &'static str,
}

fn masque_ec_curve(oid: &[u8]) -> Option<MasqueEcCurve> {
    let (bytes, p, b, n) = match oid {
        [0x2b, 0x81, 0x04, 0x00, 0x21] => (
            28,
            "ffffffffffffffffffffffffffffffff000000000000000000000001",
            "b4050a850c04b3abf54132565044b0b7d7bfd8ba270b39432355ffb4",
            "ffffffffffffffffffffffffffff16a2e0b8f03e13dd29455c5c2a3d",
        ),
        [0x2a, 0x86, 0x48, 0xce, 0x3d, 0x03, 0x01, 0x07] => (
            32,
            "ffffffff00000001000000000000000000000000ffffffffffffffffffffffff",
            "5ac635d8aa3a93e7b3ebbd55769886bc651d06b0cc53b0f63bce3c3e27d2604b",
            "ffffffff00000000ffffffffffffffffbce6faada7179e84f3b9cac2fc632551",
        ),
        [0x2b, 0x81, 0x04, 0x00, 0x22] => (
            48,
            "fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffeffffffff0000000000000000ffffffff",
            "b3312fa7e23ee7e4988e056be3f82d19181d9c6efe8141120314088f5013875ac656398d8a2ed19d2a85c8edd3ec2aef",
            "ffffffffffffffffffffffffffffffffffffffffffffffffc7634d81f4372ddf581a0db248b0a77aecec196accc52973",
        ),
        [0x2b, 0x81, 0x04, 0x00, 0x23] => (
            66,
            "01ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
            "51953eb9618e1c9a1f929a21a0b68540eea2da725b99b315f3b8b489918ef109e156193951ec7e937b1652c0bd3bb1bf073573df883d2c34f1ef451fd46b503f00",
            "01fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffa51868783bf2f966b7fcc0148f709a5d03bb5c9b8899c47aebb6fb71e91386409",
        ),
        _ => return None,
    };
    Some(MasqueEcCurve { bytes, p, b, n })
}

/// Validates Base64 SEC1 ECPrivateKey DER matching Go `x509.ParseECPrivateKey` used by Core 0.7.0.
pub(super) fn is_valid_masque_private_key_b64(raw: &str) -> bool {
    let Ok(bytes) = B64_STD.decode(raw.trim()) else {
        return false;
    };
    let Some((0x30, seq, next)) = read_der_tlv(&bytes, 0) else {
        return false;
    };
    if next != bytes.len() {
        return false;
    }
    let Some((0x02, ver, pos1)) = read_der_tlv(seq, 0) else {
        return false;
    };
    if ver != [0x01] {
        return false;
    }
    let Some((0x04, scalar, mut pos)) = read_der_tlv(seq, pos1) else {
        return false;
    };
    if scalar.is_empty() || !scalar.iter().any(|&b| b != 0) {
        return false;
    }
    let mut curve = None;
    while pos < seq.len() {
        let Some((tag, elem, next_elem)) = read_der_tlv(seq, pos) else {
            return false;
        };
        match tag {
            0xa0 => {
                let Some((0x06, oid, oid_next)) = read_der_tlv(elem, 0) else {
                    return false;
                };
                if oid_next != elem.len() {
                    return false;
                }
                curve = masque_ec_curve(oid);
                if curve.is_none() {
                    return false;
                }
            }
            0xa1 => {
                let Some((0x03, bits, bits_next)) = read_der_tlv(elem, 0) else {
                    return false;
                };
                if bits_next != elem.len() || bits.len() < 2 || bits[0] != 0 {
                    return false;
                }
            }
            _ => return false,
        }
        pos = next_elem;
    }
    curve.is_some_and(|curve| {
        scalar.len() <= curve.bytes
            && num_bigint::BigUint::from_bytes_be(scalar)
                < num_bigint::BigUint::parse_bytes(curve.n.as_bytes(), 16).expect("curve order")
    })
}

/// Validates Base64 X.509 SPKI EC public key DER matching Go `x509.ParsePKIXPublicKey` used by Core 0.7.0.
pub(super) fn is_valid_masque_public_key_b64(raw: &str) -> bool {
    let Ok(bytes) = B64_STD.decode(raw.trim()) else {
        return false;
    };
    let Some((0x30, seq, next)) = read_der_tlv(&bytes, 0) else {
        return false;
    };
    if next != bytes.len() {
        return false;
    }
    let Some((0x30, alg, pos1)) = read_der_tlv(seq, 0) else {
        return false;
    };
    let Some((0x06, alg_oid, alg_pos1)) = read_der_tlv(alg, 0) else {
        return false;
    };
    if alg_oid != [0x2a, 0x86, 0x48, 0xce, 0x3d, 0x02, 0x01] {
        return false;
    }
    let Some((0x06, curve_oid, alg_next)) = read_der_tlv(alg, alg_pos1) else {
        return false;
    };
    if alg_next != alg.len() {
        return false;
    }
    let Some(curve) = masque_ec_curve(curve_oid) else {
        return false;
    };
    let Some((0x03, bits, end_pos)) = read_der_tlv(seq, pos1) else {
        return false;
    };
    if end_pos != seq.len() || bits.len() < 3 || bits[0] != 0 {
        return false;
    }
    let point = &bits[1..];
    if point[0] != 0x04 || point.len() != 1 + 2 * curve.bytes {
        return false;
    }
    use num_bigint::BigUint;
    let p = BigUint::parse_bytes(curve.p.as_bytes(), 16).expect("curve prime");
    let b = BigUint::parse_bytes(curve.b.as_bytes(), 16).expect("curve coefficient");
    let x = BigUint::from_bytes_be(&point[1..1 + curve.bytes]);
    let y = BigUint::from_bytes_be(&point[1 + curve.bytes..]);
    x < p && y < p && (&y * &y + 3u32 * &x) % &p == (&x * &x * &x + b) % &p
}

fn is_valid_masque_cidr(raw: &str, ipv6: bool) -> bool {
    let Some((ip_str, prefix_str)) = raw.trim().split_once('/') else {
        return false;
    };
    let Ok(prefix) = prefix_str.parse::<u8>() else {
        return false;
    };
    if ipv6 {
        prefix <= 128 && ip_str.parse::<std::net::Ipv6Addr>().is_ok()
    } else {
        prefix <= 32 && ip_str.parse::<std::net::Ipv4Addr>().is_ok()
    }
}

fn validate_masque_config_entry_outbound(val: &Value) -> Result<(), &'static str> {
    let obj = val.as_object().ok_or("not_an_object")?;
    let server = obj
        .get("server")
        .and_then(Value::as_str)
        .map(str::trim)
        .unwrap_or("");
    if server.is_empty() || server.chars().any(char::is_whitespace) {
        return Err("invalid_server");
    }
    let port = obj.get("server_port").and_then(Value::as_u64).unwrap_or(0);
    if !(1..=65535).contains(&port) {
        return Err("invalid_server_port");
    }
    let profile = obj
        .get("profile")
        .and_then(Value::as_str)
        .unwrap_or("cloudflare");
    let priv_key = obj
        .get("private_key")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    let pub_key = obj
        .get("public_key")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();

    if profile == "cloudflare" {
        if priv_key.is_empty() {
            return Err("missing_private_key");
        }
        if !is_valid_masque_private_key_b64(priv_key) {
            return Err("invalid_private_key");
        }
        if pub_key.is_empty() {
            return Err("missing_public_key");
        }
        if !is_valid_masque_public_key_b64(pub_key) {
            return Err("invalid_public_key");
        }
    } else {
        if !priv_key.is_empty() && !is_valid_masque_private_key_b64(priv_key) {
            return Err("invalid_private_key");
        }
        if !pub_key.is_empty() && !is_valid_masque_public_key_b64(pub_key) {
            return Err("invalid_public_key");
        }
    }

    let ip4 = obj.get("ip").and_then(Value::as_str).unwrap_or("").trim();
    let ip6 = obj.get("ipv6").and_then(Value::as_str).unwrap_or("").trim();
    if ip4.is_empty() && ip6.is_empty() {
        return Err("missing_local_ip");
    }
    if !ip4.is_empty() && !is_valid_masque_cidr(ip4, false) {
        return Err("invalid_ip");
    }
    if !ip6.is_empty() && !is_valid_masque_cidr(ip6, true) {
        return Err("invalid_ipv6");
    }
    Ok(())
}

pub(super) fn normalize_masque_vhttp(mode: &str, legacy_bool: bool) -> Option<&'static str> {
    match mode.trim().to_ascii_lowercase().as_str() {
        "auto" | "1" | "true" => Some("auto"),
        "h3" => Some("h3"),
        "h2" => Some("h2"),
        "" if legacy_bool => Some("auto"),
        _ => None,
    }
}

fn parse_masque_json_port(obj: &Map<String, Value>) -> Option<u16> {
    let raw = obj
        .get("server_port")
        .or_else(|| obj.get("port"))
        .or_else(|| obj.get("endpoint_port"))?;
    match raw {
        Value::Number(n) => n
            .as_u64()
            .and_then(|v| u16::try_from(v).ok())
            .filter(|&p| p >= 1),
        Value::String(s) => s.trim().parse::<u16>().ok().filter(|&p| p >= 1),
        _ => None,
    }
}

fn build_masque_outbound_from_json_map(
    obj: &Map<String, Value>,
    fallback_tag: &str,
    default_insecure: bool,
    require_private_key: bool,
    allow_server_field: bool,
) -> Option<Value> {
    let priv_key = obj
        .get("private_key")
        .and_then(Value::as_str)
        .map(normalize_masque_key_b64)
        .unwrap_or_default();
    if require_private_key && priv_key.is_empty() {
        return None;
    }
    let pub_key = obj
        .get("endpoint_pub_key")
        .or_else(|| obj.get("public_key"))
        .and_then(Value::as_str)
        .map(normalize_masque_key_b64)
        .unwrap_or_default();
    let ep_v4 = obj
        .get("endpoint_v4")
        .and_then(Value::as_str)
        .map(str::trim)
        .unwrap_or("");
    let ep_v6 = obj
        .get("endpoint_v6")
        .and_then(Value::as_str)
        .map(str::trim)
        .unwrap_or("");
    let srv = if allow_server_field {
        obj.get("server")
            .and_then(Value::as_str)
            .map(str::trim)
            .unwrap_or("")
    } else {
        ""
    };
    let raw_ep = if !ep_v4.is_empty() {
        ep_v4
    } else if !ep_v6.is_empty() {
        ep_v6
    } else {
        srv
    };
    if raw_ep.is_empty() {
        return None;
    }
    let fallback_port = parse_masque_json_port(obj).unwrap_or(443);
    let (server, port) =
        split_host_port(raw_ep, fallback_port).unwrap_or((raw_ep.to_string(), fallback_port));
    if server.trim().is_empty() || port == 0 {
        return None;
    }
    let tag = obj
        .get("tag")
        .or_else(|| obj.get("name"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(fallback_tag);

    let mut out = Map::new();
    out.insert("type".into(), json!("masque"));
    out.insert("tag".into(), json!(tag));
    out.insert("server".into(), json!(server.trim()));
    out.insert("server_port".into(), json!(port));
    out.insert(
        "profile".into(),
        json!(
            obj.get("profile")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| matches!(*s, "cloudflare" | "standard"))
                .unwrap_or("cloudflare")
        ),
    );
    if !priv_key.is_empty() {
        out.insert("private_key".into(), json!(priv_key));
    }
    if !pub_key.is_empty() {
        out.insert("public_key".into(), json!(pub_key));
    }
    if let Some(ipv4) = obj
        .get("ipv4")
        .or_else(|| obj.get("ip"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        let cidr = if ipv4.contains('/') {
            ipv4.to_string()
        } else {
            format!("{ipv4}/32")
        };
        out.insert("ip".into(), json!(cidr));
    }
    if let Some(ipv6) = obj
        .get("ipv6")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        let cidr = if ipv6.contains('/') {
            ipv6.to_string()
        } else {
            format!("{ipv6}/128")
        };
        out.insert("ipv6".into(), json!(cidr));
    }
    if let Some(uri) = obj
        .get("uri")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        out.insert("uri".into(), json!(uri));
    }
    let mtu = obj
        .get("mtu")
        .and_then(|v| match v {
            Value::Number(n) => n.as_u64(),
            Value::String(s) => s.trim().parse::<u64>().ok(),
            _ => None,
        })
        .filter(|&n| n > 0)
        .unwrap_or(1280);
    out.insert("mtu".into(), json!(mtu));
    if let Some(vhttp) = obj
        .get("vhttp")
        .and_then(Value::as_str)
        .and_then(|s| normalize_masque_vhttp(s, false))
    {
        out.insert("vhttp".into(), json!(vhttp));
    }
    if let Some(auth_token) = obj
        .get("auth_token")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        out.insert("auth_token".into(), json!(auth_token));
    }
    let sni = obj
        .get("sni")
        .or_else(|| obj.get("server_name"))
        .or_else(|| obj.get("tls").and_then(|t| t.get("server_name")))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let insecure = obj
        .get("tls_insecure")
        .or_else(|| obj.get("insecure"))
        .or_else(|| obj.get("tls").and_then(|t| t.get("insecure")))
        .and_then(Value::as_bool)
        .unwrap_or(default_insecure);
    if sni.is_some() || insecure {
        let mut tls = json!({ "enabled": true });
        if let Some(s) = sni {
            tls["server_name"] = json!(s);
        }
        if insecure {
            tls["insecure"] = json!(true);
        }
        out.insert("tls".into(), tls);
    }
    Some(Value::Object(out))
}

pub(super) fn convert_usque_config_to_masque_outbound(
    val: &Value,
    fallback_tag: &str,
) -> Option<Value> {
    let obj = val.as_object()?;
    if obj
        .get("type")
        .and_then(Value::as_str)
        .is_some_and(|t| !t.trim().is_empty())
    {
        return None;
    }
    build_masque_outbound_from_json_map(obj, fallback_tag, false, true, false)
}

pub(super) fn build_masque_config_entry_outbound(
    src: &OutboundSource,
    raw: &str,
    idx: usize,
) -> Option<(String, Value)> {
    let parsed: Value = serde_json::from_str(raw).ok()?;
    let obj = parsed.as_object()?;
    let fallback_tag = if idx == 0 {
        format!("masque-{}", src.id)
    } else {
        format!("masque-{}-{idx}", src.id)
    };
    let mut built =
        build_masque_outbound_from_json_map(obj, &fallback_tag, src.tls_insecure, false, true)?;
    let mut base_tag = built
        .get("tag")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(&fallback_tag)
        .to_string();
    let pfx = src.node_prefix.trim();
    if src.prefix_nodes && !pfx.is_empty() && !base_tag.starts_with(pfx) {
        base_tag = format!("{pfx} {base_tag}");
        if let Some(m) = built.as_object_mut() {
            m.insert("tag".into(), json!(base_tag));
        }
    }
    if let Err(reason) = validate_masque_config_entry_outbound(&built) {
        eprintln!(
            "[tachyon] skipping invalid masque_configs entry source='{}' index={} tag='{}' reason={}",
            src.id, idx, base_tag, reason
        );
        return None;
    }
    Some((base_tag, built))
}
