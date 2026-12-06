//! Pure geographic metadata helpers shared by the store and config compiler.

/// Extract the first two consecutive Unicode regional-indicator symbols as an ISO country code.
pub(crate) fn extract_flag_emoji_country_code(label: &str) -> String {
    let mut previous = None;
    for ch in label.chars() {
        if let Some(first) = previous {
            let c0 = first as u32;
            let c1 = ch as u32;
            if (0x1F1E6..=0x1F1FF).contains(&c0) && (0x1F1E6..=0x1F1FF).contains(&c1) {
                let a = (b'A' + (c0 - 0x1F1E6) as u8) as char;
                let b = (b'A' + (c1 - 0x1F1E6) as u8) as char;
                return format!("{a}{b}");
            }
        }
        previous = Some(ch);
    }
    String::new()
}

fn contains_ascii_case_insensitive(haystack: &str, needle: &str) -> bool {
    let haystack = haystack.as_bytes();
    let needle = needle.as_bytes();
    !needle.is_empty()
        && needle.is_ascii()
        && haystack
            .windows(needle.len())
            .any(|candidate| candidate.eq_ignore_ascii_case(needle))
}

fn standalone_iso_country_code(token: &str) -> Option<&'static str> {
    let [first, second] = token.as_bytes() else {
        return None;
    };
    match (first.to_ascii_uppercase(), second.to_ascii_uppercase()) {
        (b'N', b'L') => Some("NL"),
        (b'D', b'E') => Some("DE"),
        (b'F', b'I') => Some("FI"),
        (b'U', b'S') => Some("US"),
        (b'G', b'B') => Some("GB"),
        (b'U', b'K') => Some("UK"),
        (b'F', b'R') => Some("FR"),
        (b'S', b'E') => Some("SE"),
        (b'P', b'L') => Some("PL"),
        (b'T', b'R') => Some("TR"),
        (b'S', b'G') => Some("SG"),
        (b'J', b'P') => Some("JP"),
        (b'K', b'R') => Some("KR"),
        (b'H', b'K') => Some("HK"),
        (b'K', b'Z') => Some("KZ"),
        (b'R', b'U') => Some("RU"),
        (b'A', b'T') => Some("AT"),
        (b'C', b'H') => Some("CH"),
        (b'E', b'E') => Some("EE"),
        (b'L', b'V') => Some("LV"),
        (b'L', b'T') => Some("LT"),
        (b'I', b'E') => Some("IE"),
        (b'B', b'E') => Some("BE"),
        (b'N', b'O') => Some("NO"),
        (b'D', b'K') => Some("DK"),
        (b'I', b'T') => Some("IT"),
        (b'E', b'S') => Some("ES"),
        (b'C', b'Z') => Some("CZ"),
        (b'A', b'E') => Some("AE"),
        (b'C', b'A') => Some("CA"),
        (b'B', b'R') => Some("BR"),
        (b'I', b'N') => Some("IN"),
        (b'A', b'U') => Some("AU"),
        (b'U', b'A') => Some("UA"),
        (b'M', b'D') => Some("MD"),
        (b'R', b'O') => Some("RO"),
        (b'B', b'G') => Some("BG"),
        (b'G', b'R') => Some("GR"),
        (b'P', b'T') => Some("PT"),
        (b'H', b'U') => Some("HU"),
        (b'S', b'K') => Some("SK"),
        (b'S', b'I') => Some("SI"),
        (b'H', b'R') => Some("HR"),
        (b'R', b'S') => Some("RS"),
        (b'I', b'L') => Some("IL"),
        _ => None,
    }
}

/// Detect a two-letter ISO country code from a flag emoji, Russian/English country or city name,
/// or a standalone ISO token.
pub fn detect_country_code(label: &str) -> String {
    // 1. Decode any Unicode regional indicator symbol pair (U+1F1E6..=U+1F1FF).
    let ascii = label.is_ascii();
    if !ascii {
        let flag_cc = extract_flag_emoji_country_code(label);
        if !flag_cc.is_empty() {
            return flag_cc;
        }
    }

    // 2. Check Russian and English country names and common city aliases.
    // ASCII labels can be searched case-insensitively without allocating a lowercase copy.
    let lower = (!ascii).then(|| label.to_lowercase());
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
        let contains = match lower.as_deref() {
            Some(lower) => lower.contains(kw),
            None => contains_ascii_case_insensitive(label, kw),
        };
        if contains {
            return cc.to_string();
        }
    }

    // 3. Check standalone two-letter ISO codes without allocating an uppercase String per token.
    for token in label.split(|c: char| !c.is_ascii_alphabetic()) {
        if let Some(code) = standalone_iso_country_code(token) {
            return if code == "UK" {
                "GB".to_string()
            } else {
                code.to_string()
            };
        }
    }
    String::new()
}

#[cfg(test)]
mod tests {
    use super::{
        detect_country_code, extract_flag_emoji_country_code, standalone_iso_country_code,
    };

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
        assert_eq!(detect_country_code("nL Edge"), "NL");
        assert_eq!(detect_country_code("uK"), "GB");
        assert_eq!(detect_country_code("uK London"), "GB");
    }

    #[test]
    fn ascii_fast_path_preserves_alias_precedence_and_unicode_fallback() {
        assert_eq!(detect_country_code("germany NL"), "DE");
        assert_eq!(detect_country_code("Netherlands Germany"), "NL");
        assert_eq!(detect_country_code("Node Германия"), "DE");
        assert_eq!(detect_country_code("DE 🇳🇱"), "NL");
        assert_eq!(detect_country_code(""), "");
        assert_eq!(detect_country_code("unknown endpoint"), "");
    }

    #[test]
    fn country_name_matching_is_ascii_case_insensitive() {
        assert_eq!(detect_country_code("nEtHeRlAnDs node"), "NL");
        assert_eq!(detect_country_code("fRaNkFuRt"), "DE");
        assert_eq!(detect_country_code("uNiTeD kInGdOm"), "GB");
    }

    #[test]
    fn standalone_iso_country_code_covers_supported_codes_case_insensitively() {
        let codes = [
            "NL", "DE", "FI", "US", "GB", "UK", "FR", "SE", "PL", "TR", "SG", "JP", "KR", "HK",
            "KZ", "RU", "AT", "CH", "EE", "LV", "LT", "IE", "BE", "NO", "DK", "IT", "ES", "CZ",
            "AE", "CA", "BR", "IN", "AU", "UA", "MD", "RO", "BG", "GR", "PT", "HU", "SK", "SI",
            "HR", "RS", "IL",
        ];
        for code in codes {
            assert_eq!(standalone_iso_country_code(code), Some(code));
            assert_eq!(
                standalone_iso_country_code(&code.to_ascii_lowercase()),
                Some(code)
            );
        }
    }

    #[test]
    fn flag_country_takes_precedence_over_other_label_tokens() {
        assert_eq!(detect_country_code("🇳🇱 Germany"), "NL");
    }
}
