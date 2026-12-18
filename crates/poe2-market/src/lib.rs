//! Optional price lookup on the official trade site.
//!
//! WARNING: this uses the trade site's internal `/api/trade2` endpoints,
//! which GGG's developer documentation does not cover and describes as
//! against the Terms of Use (section 7i). It is off by default, runs only when
//! the player clicks, sends no login data, and follows the server's
//! rate-limit headers. Results are asking prices of similar listings, never
//! sale prices, and never feed into the item value score.

pub mod client;
pub mod config;
pub mod parse;
pub mod query;
pub mod ratelimit;
pub mod stats;
pub mod summary;

pub use client::{MarketClient, MarketError};
pub use config::{MarketConfig, TradeHost};
pub use summary::MarketSummary;
