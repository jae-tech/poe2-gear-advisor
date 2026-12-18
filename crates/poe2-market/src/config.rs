use serde::{Deserialize, Serialize};

use crate::client::MarketError;

/// Fixed list of sites; the address cannot be typed in, so a stored config
/// can never point the client somewhere else.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TradeHost {
    /// pathofexile.com (international)
    Global,
    /// poe.kakaogames.com (Korea, current)
    #[default]
    KoKakao,
    /// poe.game.daum.net (Korea, previous address)
    KoDaum,
}

impl TradeHost {
    pub fn base_url(self) -> &'static str {
        match self {
            TradeHost::Global => "https://www.pathofexile.com",
            TradeHost::KoKakao => "https://poe.kakaogames.com",
            TradeHost::KoDaum => "https://poe.game.daum.net",
        }
    }

    /// Korean sites list stats in Korean.
    pub fn is_korean(self) -> bool {
        !matches!(self, TradeHost::Global)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct MarketConfig {
    /// Off until the player turns it on after reading the warning.
    pub enabled: bool,
    pub host: TradeHost,
    pub league: String,
    /// Listings to fetch per lookup (1..=10).
    pub max_listings: u8,
}

impl Default for MarketConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            host: TradeHost::KoKakao,
            league: "Standard".into(),
            max_listings: 10,
        }
    }
}

/// Characters allowed in a league name. Everything else (slashes, `?`, `#`,
/// `%`, control characters) is refused so the name cannot alter the URL.
pub fn validate_league(name: &str) -> Result<String, MarketError> {
    let name = name.trim();
    let ok = !name.is_empty()
        && name.chars().count() <= 40
        && name
            .chars()
            .all(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_' | ':' | '\''));
    if ok {
        Ok(name.to_string())
    } else {
        Err(MarketError::Config(
            "리그 이름에는 글자, 숫자, 공백, - _ : ' 만 쓸 수 있습니다 (최대 40자).".into(),
        ))
    }
}

/// Percent-encodes everything except unreserved characters.
pub fn encode_path_segment(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn league_validation() {
        assert!(validate_league("Dawn of the Hunt").is_ok());
        assert!(validate_league("Hardcore Dawn-of_the:Hunt").is_ok());
        assert!(validate_league("표준").is_ok());
        for bad in [
            "",
            "a/b",
            "a?b",
            "a#b",
            "a%20b",
            "a\nb",
            "../x",
            &"x".repeat(41),
        ] {
            assert!(validate_league(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn path_encoding() {
        assert_eq!(
            encode_path_segment("Dawn of the Hunt"),
            "Dawn%20of%20the%20Hunt"
        );
        assert_eq!(encode_path_segment("a'b"), "a%27b");
        assert_eq!(encode_path_segment("표"), "%ED%91%9C");
    }

    #[test]
    fn disabled_by_default() {
        assert!(!MarketConfig::default().enabled);
    }
}
