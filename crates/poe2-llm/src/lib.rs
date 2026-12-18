//! Local LLM provider for optional item explanations.
//!
//! Only loopback and private-LAN endpoints are accepted, redirects and
//! system proxies are off, and the model only receives the structured result
//! computed by `poe2-core`. The LLM never changes scores, prices or verdicts.

pub mod client;
pub mod config;
pub mod prompt;
pub mod stream;

pub use client::{stream_chat, test_connection, LlmError, LlmEvent};
pub use config::{validate_endpoint, ConfigError, LlmConfig, Provider};
pub use prompt::{build_messages, ChatMessage, PromptInput, PROMPT_VERSION};
