//! POE2 Gear Advisor domain core.
//!
//! This crate has no Tauri, network, clipboard or file-system access. The
//! desktop app passes it the text the player copied and shows what it returns.
//!
//! - [`parser`]: copied item text → [`model::Item`]
//! - [`catalog`]: localized modifier templates → canonical stat ids
//! - [`compare`]: Build Fit Engine (candidate vs equipped item)
//! - [`trade`]: copyable trade-site search checklist
//! - [`verdict`]: equip / sell / salvage / keep / hold decision
//! - [`value`]: Item Value Engine (item on its own, no build, no price)

pub mod catalog;
pub mod compare;
pub mod model;
pub mod parser;
pub mod trade;
pub mod value;
pub mod verdict;
pub mod wear;

pub use catalog::ModCatalog;
pub use compare::{compare_all_slots, compare_item, BuildProfile, ComparisonResult};
pub use model::Item;
pub use parser::{parse_item, parse_item_with, ParseError};
pub use value::{ItemValueEngine, ItemValueResult, ValueRuleSet};
pub use verdict::{decide, Verdict, VerdictContext, VerdictKind};
