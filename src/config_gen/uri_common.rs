//! Shared URI parsing and component-decoding helpers.
//!
//! Keep these primitives independent from the Core configuration compiler so
//! protocol-specific parsers can reuse them without depending on its internals.

use std::borrow::Cow;
use std::collections::HashMap;

use base64::Engine as _;
use base64::engine::general_purpose::{STANDARD as B64_STD, URL_SAFE_NO_PAD as B64_URL};

fn hex_nibble(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn decode_component(value: &str, plus_as_space: bool) -> String {
    let raw = value.as_bytes();
    let needs_decoding = raw
        .iter()
        .any(|&byte| byte == b'%' || (plus_as_space && byte == b'+'));
    if !needs_decoding {
        // Avoid allocating an intermediate byte vector for the common plain-text case.
        return value.to_owned();
    }

    let mut bytes = Vec::with_capacity(raw.len());
    let mut index = 0;
    while index < raw.len() {
        if raw[index] == b'%' && index + 2 < raw.len() {
            // Preserve the legacy form decoder's acceptance of a leading '+'
            // in the radix input; percent-only decoding requires two hex digits.
            let decoded = if plus_as_space {
                std::str::from_utf8(&raw[index + 1..index + 3])
                    .ok()
                    .and_then(|hex| u8::from_str_radix(hex, 16).ok())
            } else {
                hex_nibble(raw[index + 1])
                    .zip(hex_nibble(raw[index + 2]))
                    .map(|(high, low)| (high << 4) | low)
            };
            if let Some(byte) = decoded {
                bytes.push(byte);
                index += 3;
                continue;
            }
        } else if plus_as_space && raw[index] == b'+' {
            bytes.push(b' ');
            index += 1;
            continue;
        }
        bytes.push(raw[index]);
        index += 1;
    }
    String::from_utf8(bytes)
        .unwrap_or_else(|error| String::from_utf8_lossy(error.as_bytes()).into_owned())
}

pub(crate) fn decode_b64_flex(s: &str) -> Option<Vec<u8>> {
    let trimmed = s.trim().trim_end_matches('/');
    let clean = if trimmed.chars().any(char::is_whitespace) {
        let compact: String = trimmed.chars().filter(|c| !c.is_whitespace()).collect();
        Cow::Owned(compact)
    } else {
        Cow::Borrowed(trimmed)
    };
    if clean.is_empty() {
        return None;
    }
    let padded =
        if clean.len().is_multiple_of(4) && !clean.bytes().any(|b| matches!(b, b'-' | b'_')) {
            Cow::Borrowed(clean.as_ref())
        } else {
            let mut normalized = String::with_capacity(clean.len().next_multiple_of(4));
            for ch in clean.chars() {
                normalized.push(match ch {
                    '-' => '+',
                    '_' => '/',
                    _ => ch,
                });
            }
            while !normalized.len().is_multiple_of(4) {
                normalized.push('=');
            }
            Cow::Owned(normalized)
        };
    B64_STD
        .decode(padded.as_bytes())
        .or_else(|_| B64_URL.decode(clean.trim_end_matches('=')))
        .ok()
}

/// Percent-decode a URI component without applying form-style plus conversion.
pub(crate) fn url_decode_percent(value: &str) -> String {
    decode_component(value, false)
}

/// Decode a form-style URI component, converting plus signs to spaces.
pub(crate) fn url_decode(value: &str) -> String {
    decode_component(value, true)
}

fn parse_first_port_str(raw: &str) -> Option<u16> {
    raw.split([',', '-'])
        .next()
        .map(str::trim)
        .and_then(|value| value.parse::<u16>().ok())
        .filter(|&port| port >= 1)
}

pub(crate) fn split_host_port(host_port: &str, default_port: u16) -> Option<(String, u16)> {
    if let Some(rest) = host_port.strip_prefix('[') {
        let (ipv6, after) = rest.split_once(']')?;
        if ipv6.is_empty() {
            return None;
        }
        let port = if after.is_empty() {
            default_port
        } else {
            let raw_port = after.strip_prefix(':')?;
            parse_first_port_str(raw_port)?
        };
        return Some((ipv6.to_string(), port));
    }
    if let Some((host, raw_port)) = host_port.rsplit_once(':')
        && !host.contains(':')
    {
        if host.is_empty() {
            return None;
        }
        return Some((host.to_string(), parse_first_port_str(raw_port)?));
    }
    if host_port.is_empty() {
        return None;
    }
    Some((host_port.to_string(), default_port))
}

pub(crate) fn parse_query_params(query: &str) -> HashMap<String, String> {
    let normalized = if query.contains("&amp;") {
        Cow::Owned(query.replace("&amp;", "&"))
    } else {
        Cow::Borrowed(query)
    };
    let mut params = HashMap::new();
    for pair in normalized.split('&') {
        if pair.is_empty() {
            continue;
        }
        let (raw_key, raw_value) = pair.split_once('=').unwrap_or((pair, ""));
        let original_key = url_decode_percent(raw_key);
        let value = url_decode_percent(raw_value);
        if original_key.bytes().any(|byte| byte.is_ascii_uppercase()) {
            let normalized_key = original_key.to_ascii_lowercase();
            params.insert(original_key, value.clone());
            params.insert(normalized_key, value);
        } else {
            params.insert(original_key, value);
        }
    }
    params
}

#[cfg(test)]
mod tests {
    use super::{parse_query_params, split_host_port, url_decode, url_decode_percent};

    #[test]
    fn flexible_base64_preserves_legacy_normalization() {
        fn legacy(s: &str) -> Option<Vec<u8>> {
            use super::{B64_STD, B64_URL};
            use base64::Engine as _;

            let clean: String = s
                .trim()
                .trim_end_matches('/')
                .chars()
                .filter(|c| !c.is_whitespace())
                .collect();
            if clean.is_empty() {
                return None;
            }
            let mut padded = clean.replace('-', "+").replace('_', "/");
            while !padded.len().is_multiple_of(4) {
                padded.push('=');
            }
            B64_STD
                .decode(&padded)
                .or_else(|_| B64_URL.decode(clean.trim_end_matches('=')))
                .ok()
        }

        let groups: &[&[&str]] = &[
            &["", "  ", "/", "TQ==", "TQ", "TWE=", "TWFu"],
            &["+w==", "-w", "AA_/", "YW Jj", "YW\nJj", "YW\u{2003}Jj"],
            &["TQ==///", "TQ==/ ", "TQ== /", "Z", "!!!!", "é", "TQ==="],
        ];
        for input in groups.iter().flat_map(|group| group.iter()) {
            assert_eq!(super::decode_b64_flex(input), legacy(input), "{input:?}");
        }
    }

    #[test]
    fn percent_decoder_preserves_plus_and_plain_utf8() {
        assert_eq!(url_decode_percent("plain-例え+value"), "plain-例え+value");
        assert_eq!(url_decode_percent("name%20value+tail"), "name value+tail");
    }

    #[test]
    fn form_decoder_converts_plus_to_space() {
        assert_eq!(url_decode("name+value%20tail"), "name value tail");
        assert_eq!(url_decode("plain-例え"), "plain-例え");
        assert_eq!(url_decode("%+A"), "\n");
        assert_eq!(url_decode("%+G"), "% G");
        assert_eq!(url_decode_percent("%+A"), "%+A");
        assert_eq!(url_decode("%FF"), "�");
    }

    #[test]
    fn decoders_preserve_invalid_escape_and_lossy_utf8_behavior() {
        assert_eq!(url_decode_percent("bad%2G%"), "bad%2G%");
        assert_eq!(url_decode_percent("%FF"), "�");
        assert_eq!(url_decode_percent("%E4%BE%8B%E3%81%88"), "例え");
        assert_eq!(url_decode_percent("%F0%9F%87%B3%F0%9F%87%B1"), "🇳🇱");
        assert_eq!(url_decode_percent("%FF%41"), "�A");
    }

    #[test]
    fn query_parser_keeps_original_and_lowercase_keys() {
        let params = parse_query_params("Host=example.org&password=a%2Bb&amp;path=%2Fetc");
        assert_eq!(params.get("Host").map(String::as_str), Some("example.org"));
        assert_eq!(params.get("host").map(String::as_str), Some("example.org"));
        assert_eq!(params.get("password").map(String::as_str), Some("a+b"));
        assert_eq!(params.get("path").map(String::as_str), Some("/etc"));
    }

    #[test]
    fn query_parser_preserves_duplicate_and_case_sensitive_keys() {
        let params = parse_query_params("Host=first&host=last&%C3%84=unicode&=empty");
        assert_eq!(params.get("Host").map(String::as_str), Some("first"));
        assert_eq!(params.get("host").map(String::as_str), Some("last"));
        assert_eq!(params.get("Ä").map(String::as_str), Some("unicode"));
        assert_eq!(params.get("").map(String::as_str), Some("empty"));
        assert_eq!(params.len(), 4);
    }

    #[test]
    fn host_port_parser_handles_ipv4_ipv6_and_ranges() {
        assert_eq!(
            split_host_port("example.org:443-8443", 80),
            Some(("example.org".to_string(), 443))
        );
        assert_eq!(
            split_host_port("[2001:db8::1]:443", 80),
            Some(("2001:db8::1".to_string(), 443))
        );
        assert_eq!(
            split_host_port("example.org", 80),
            Some(("example.org".to_string(), 80))
        );
        assert!(split_host_port("example.org:99999", 80).is_none());
    }
}
