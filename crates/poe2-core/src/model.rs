//! Domain types shared by the parser and the engines.
//!
//! These are plain serde DTOs so the Tauri layer can pass them to the UI
//! unchanged. Optional fields stay `None` unless the item text itself (or a
//! verified catalog entry) gives evidence for them.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Locale {
    En,
    Ko,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Rarity {
    Normal,
    Magic,
    Rare,
    Unique,
    Currency,
    Gem,
    Other,
}

/// Where a modifier line came from, as marked by the game's suffix
/// annotations, e.g. `(implicit)`, or the advanced-copy header.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ModKind {
    Implicit,
    Explicit,
    Rune,
    Enchant,
    Crafted,
    Desecrated,
    Fractured,
    /// Line kept from a modifier section that the parser could not classify.
    Unknown,
}

/// Prefix or suffix, known only from advanced copy (Ctrl+Alt+C) headers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AffixType {
    Prefix,
    Suffix,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Confidence {
    Low,
    Medium,
    High,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RollRange {
    pub min: f64,
    pub max: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Mod {
    /// Catalog id, `None` when no catalog template matched.
    pub canonical_stat_id: Option<String>,
    /// Numbers in the order they appear (e.g. `[7, 12]` for "Adds 7 to 12").
    pub values: Vec<f64>,
    /// Original line without annotations or roll ranges.
    pub text: String,
    pub tags: Vec<String>,
    pub kind: ModKind,
    pub parse_confidence: Confidence,
    pub affix: Option<AffixType>,
    pub affix_name: Option<String>,
    /// Tier number as printed by the game (POE2: tier 1 is the best roll).
    pub tier: Option<u32>,
    /// Roll range printed by advanced copy, for the first value.
    pub roll_range: Option<RollRange>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Requirements {
    pub level: Option<u32>,
    pub str: Option<u32>,
    pub dex: Option<u32>,
    pub int: Option<u32>,
    /// Requirements the client marked `(unmet)`: "level", "str", "dex", "int".
    #[serde(default)]
    pub unmet: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Property {
    pub name: String,
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Item {
    pub locale: Locale,
    pub item_class: Option<String>,
    pub rarity: Rarity,
    pub name: Option<String>,
    pub base_type: String,
    /// Normalised slot group, e.g. `ring`, `amulet`; `None` if unknown.
    pub slot: Option<String>,
    pub item_level: Option<u32>,
    pub quality: Option<u32>,
    pub requirements: Requirements,
    pub properties: Vec<Property>,
    pub mods: Vec<Mod>,
    /// Lines that are neither properties nor modifiers. Never dropped.
    pub unknown_lines: Vec<String>,
    pub identified: bool,
    pub corrupted: bool,
    pub raw_text: String,
    /// A quiver: it only works while a bow is equipped.
    #[serde(default)]
    pub requires_bow: bool,
    pub parser_version: String,
}

impl Item {
    pub fn explicit_mods(&self) -> impl Iterator<Item = &Mod> {
        self.mods.iter().filter(|m| {
            matches!(
                m.kind,
                ModKind::Explicit | ModKind::Crafted | ModKind::Desecrated | ModKind::Fractured
            )
        })
    }
}
