use serde::{Deserialize, Serialize};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use thiserror::Error;
use url::{Host, Url};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Provider {
    /// Default: no AI, everything else works.
    #[default]
    Disabled,
    Ollama,
    /// llama.cpp server or any local OpenAI-compatible server.
    OpenAiCompatible,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct LlmConfig {
    pub provider: Provider,
    pub endpoint: String,
    pub model_id: String,
    pub max_output_tokens: u32,
    pub timeout_secs: u64,
    pub language: String,
}

impl Default for LlmConfig {
    fn default() -> Self {
        Self {
            provider: Provider::Disabled,
            endpoint: "http://127.0.0.1:11434".into(),
            model_id: String::new(),
            max_output_tokens: 400,
            timeout_secs: 60,
            language: "ko".into(),
        }
    }
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ConfigError {
    #[error("주소 형식이 올바르지 않습니다: {0}")]
    Invalid(String),
    #[error("http:// 또는 https:// 주소만 사용할 수 있습니다.")]
    Scheme,
    #[error("주소에 아이디/비밀번호를 넣을 수 없습니다.")]
    UserInfo,
    #[error("IP 주소(예: 192.168.0.20) 또는 localhost만 사용할 수 있습니다. 도메인 이름은 허용하지 않습니다.")]
    HostNotIp,
    #[error("로컬(127.x, ::1)이나 사설망(10.x, 172.16-31.x, 192.168.x, fc00::/7) 주소만 사용할 수 있습니다. 외부 인터넷 주소는 막혀 있습니다.")]
    NotPrivate,
    #[error("AI 제공자를 선택하세요.")]
    Disabled,
    #[error("모델 이름을 입력하세요.")]
    NoModel,
}

fn ipv4_ok(ip: Ipv4Addr) -> bool {
    ip.is_loopback() || ip.is_private()
}

fn ipv6_ok(ip: Ipv6Addr) -> bool {
    ip.is_loopback() || (ip.octets()[0] & 0xfe) == 0xfc
}

pub fn is_allowed_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => ipv4_ok(v4),
        IpAddr::V6(v6) => ipv6_ok(v6),
    }
}

/// Checks an endpoint and returns the normalised base URL
/// (`scheme://host:port[/prefix]`, `localhost` rewritten to `127.0.0.1` so
/// no DNS lookup can ever redirect the request elsewhere).
pub fn validate_endpoint(input: &str) -> Result<String, ConfigError> {
    let url = Url::parse(input.trim()).map_err(|e| ConfigError::Invalid(e.to_string()))?;
    if !matches!(url.scheme(), "http" | "https") {
        return Err(ConfigError::Scheme);
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err(ConfigError::UserInfo);
    }
    let host = match url
        .host()
        .ok_or_else(|| ConfigError::Invalid("호스트 없음".into()))?
    {
        Host::Ipv4(ip) => {
            if !ipv4_ok(ip) {
                return Err(ConfigError::NotPrivate);
            }
            ip.to_string()
        }
        Host::Ipv6(ip) => {
            if !ipv6_ok(ip) {
                return Err(ConfigError::NotPrivate);
            }
            format!("[{ip}]")
        }
        Host::Domain(d) => {
            if d.eq_ignore_ascii_case("localhost") {
                "127.0.0.1".to_string()
            } else {
                return Err(ConfigError::HostNotIp);
            }
        }
    };
    let mut base = format!("{}://{host}", url.scheme());
    if let Some(port) = url.port() {
        base.push_str(&format!(":{port}"));
    }
    let path = url.path().trim_end_matches('/');
    if !path.is_empty() {
        base.push_str(path);
    }
    Ok(base)
}

impl LlmConfig {
    /// Validates everything needed to send a request.
    pub fn validated_base(&self) -> Result<String, ConfigError> {
        if self.provider == Provider::Disabled {
            return Err(ConfigError::Disabled);
        }
        validate_endpoint(&self.endpoint)
    }

    pub fn validate_for_chat(&self) -> Result<String, ConfigError> {
        let base = self.validated_base()?;
        if self.model_id.trim().is_empty() {
            return Err(ConfigError::NoModel);
        }
        Ok(base)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_loopback_and_private() {
        for (input, want) in [
            ("http://127.0.0.1:11434", "http://127.0.0.1:11434"),
            ("http://localhost:8080/", "http://127.0.0.1:8080"),
            ("http://192.168.0.20:8080", "http://192.168.0.20:8080"),
            ("http://10.1.2.3:11434/", "http://10.1.2.3:11434"),
            ("http://172.16.5.5:8080", "http://172.16.5.5:8080"),
            ("http://[::1]:8080", "http://[::1]:8080"),
            ("http://[fd12:3456::1]:8080", "http://[fd12:3456::1]:8080"),
            ("https://192.168.1.2/llm/", "https://192.168.1.2/llm"),
        ] {
            assert_eq!(validate_endpoint(input).as_deref(), Ok(want), "{input}");
        }
    }

    #[test]
    fn rejects_public_and_tricky_addresses() {
        assert_eq!(
            validate_endpoint("http://8.8.8.8:80"),
            Err(ConfigError::NotPrivate)
        );
        assert_eq!(
            validate_endpoint("http://172.32.0.1"),
            Err(ConfigError::NotPrivate)
        );
        assert_eq!(
            validate_endpoint("http://169.254.1.1"),
            Err(ConfigError::NotPrivate)
        );
        assert_eq!(
            validate_endpoint("http://0.0.0.0"),
            Err(ConfigError::NotPrivate)
        );
        assert_eq!(
            validate_endpoint("http://[2001:db8::1]"),
            Err(ConfigError::NotPrivate)
        );
        assert_eq!(
            validate_endpoint("http://example.com"),
            Err(ConfigError::HostNotIp)
        );
        assert_eq!(
            validate_endpoint("http://192.168.0.1.evil.com"),
            Err(ConfigError::HostNotIp)
        );
        assert_eq!(
            validate_endpoint("http://user:pw@192.168.0.2"),
            Err(ConfigError::UserInfo)
        );
        assert_eq!(
            validate_endpoint("ftp://192.168.0.2"),
            Err(ConfigError::Scheme)
        );
        assert!(validate_endpoint("not a url").is_err());
        assert!(validate_endpoint("").is_err());
    }

    #[test]
    fn decimal_and_hex_ip_tricks_are_normalised_by_the_parser() {
        // `url` converts 2130706433 to 127.0.0.1 and 0x08080808 to 8.8.8.8.
        assert_eq!(
            validate_endpoint("http://2130706433:80").as_deref(),
            Ok("http://127.0.0.1")
        );
        assert_eq!(
            validate_endpoint("http://0x08080808"),
            Err(ConfigError::NotPrivate)
        );
    }

    #[test]
    fn disabled_and_missing_model() {
        let mut c = LlmConfig::default();
        assert_eq!(c.validated_base(), Err(ConfigError::Disabled));
        c.provider = Provider::Ollama;
        assert_eq!(c.validate_for_chat(), Err(ConfigError::NoModel));
        c.model_id = "qwen2.5:1.5b".into();
        assert!(c.validate_for_chat().is_ok());
    }
}
