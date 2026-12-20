//! Build Fit Engine (stage 2B): compares a candidate item with the equipped
//! item in the same slot, against a user-written build profile.
//!
//! Only plain, summable stats are compared. Final character resistances or
//! DPS are never computed: totals cover just the equipment the player has
//! registered, and warnings say so.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use crate::catalog::ModCatalog;
use crate::model::*;
use crate::value::weapon_dps;

pub const COMPARE_VERSION: &str = "compare-0.1.0";

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildProfile {
    pub id: String,
    pub name: String,
    pub league: String,
    pub main_skill: Option<String>,
    /// Archetype id from the value rules (e.g. `life_resist`) the build follows.
    #[serde(default)]
    pub archetype: Option<String>,
    /// canonical stat id → how much the player cares (any positive number).
    pub weights: BTreeMap<String, f64>,
    /// canonical stat id → minimum total wanted across registered equipment.
    pub thresholds: BTreeMap<String, f64>,
    /// Equipment slot key (`ring1`, `ring2`, `amulet`, ...) → item.
    pub equipment: BTreeMap<String, Item>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StatDelta {
    pub canonical_stat_id: String,
    /// Korean name; empty in history saved before it existed.
    #[serde(default)]
    pub label_ko: String,
    pub before: f64,
    pub after: f64,
    pub delta: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TargetWarning {
    pub canonical_stat_id: String,
    pub target: f64,
    pub total_before: f64,
    pub total_after: f64,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ComparisonResult {
    /// Set when both weapons print their damage and attack speed.
    #[serde(default)]
    pub dps: Option<DpsChange>,
    /// Equipment slot key that was compared.
    pub slot: String,
    /// False when the candidate cannot go in that slot; other fields are empty.
    pub compatible: bool,
    pub raw_delta: Vec<StatDelta>,
    pub target_warnings: Vec<TargetWarning>,
    /// Weighted sum of normalised deltas; `None` when nothing is weighted.
    pub score: Option<f64>,
    pub reasons: Vec<String>,
    /// Modifier lines that could not be compared (not in the catalog).
    pub unsupported: Vec<String>,
    /// Changed stats that have no reference value, so the score ignores them.
    pub unscored: Vec<String>,
    pub engine_version: String,
}

/// Returns the slot group (`ring`) for an equipment key (`ring2`).
pub fn slot_group(key: &str) -> &str {
    key.trim_end_matches(|c: char| c.is_ascii_digit())
}

/// The one equipment key that takes any kind of weapon.
pub const WEAPON_SLOT: &str = "weapon";

fn is_weapon(group: &str) -> bool {
    matches!(
        group,
        "bow"
            | "crossbow"
            | "mace1"
            | "mace2"
            | "quarterstaff"
            | "spear"
            | "wand"
            | "staff"
            | "sceptre"
    )
}

/// Whether an item of `item_slot` can be worn in the equipment key `key`.
pub fn fits(key: &str, item_slot: &str) -> bool {
    if key == WEAPON_SLOT {
        is_weapon(item_slot)
    } else {
        slot_group(key) == item_slot
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DpsChange {
    pub before: f64,
    pub after: f64,
}

/// Stats already counted in a weapon's printed damage and attack speed.
const IN_DPS: [&str; 6] = [
    "local_physical_percent",
    "local_physical_added",
    "local_fire_added",
    "local_cold_added",
    "local_lightning_added",
    "attack_speed",
];

/// The name of an equipment key as the player knows it.
pub fn slot_label_ko(key: &str) -> String {
    let name = match slot_group(key) {
        "weapon" => "무기",
        "ring" => "반지",
        "amulet" => "목걸이",
        "belt" => "허리띠",
        "helmet" => "투구",
        "body" => "갑옷",
        "gloves" => "장갑",
        "boots" => "장화",
        "shield" => "방패",
        _ => return key.to_string(),
    };
    match &key[slot_group(key).len()..] {
        "" => name.to_string(),
        n => format!("{name} {n}"),
    }
}

/// Equipment slot keys a candidate of this slot group can go into.
pub fn candidate_slot_keys(group: &str) -> Vec<String> {
    match group {
        "ring" => vec!["ring1".into(), "ring2".into()],
        "amulet" | "belt" | "helmet" | "body" | "gloves" | "boots" | "shield" => {
            vec![group.to_string()]
        }
        weapon if is_weapon(weapon) => vec![WEAPON_SLOT.to_string()],
        // Nothing can be registered there yet, so there is nothing to beat.
        _ => Vec::new(),
    }
}

/// Compares the candidate with every slot it could replace.
pub fn compare_all_slots(
    profile: &BuildProfile,
    candidate: &Item,
    catalog: &ModCatalog,
) -> Vec<ComparisonResult> {
    let Some(group) = candidate.slot.as_deref() else {
        return Vec::new();
    };
    candidate_slot_keys(group)
        .iter()
        // An unregistered weapon is unknown, not empty: nothing to claim.
        .filter(|key| key.as_str() != WEAPON_SLOT || profile.equipment.contains_key(WEAPON_SLOT))
        .map(|key| compare_item(profile, key, candidate, catalog))
        .collect()
}

/// Sums supported stats of an item. Two-value mods ("Adds 3 to 5") count as
/// their average. Implicit modifiers are included; they are part of the item.
pub fn stat_totals(item: &Item) -> BTreeMap<String, f64> {
    let mut totals = BTreeMap::new();
    for m in &item.mods {
        if matches!(m.kind, ModKind::Enchant | ModKind::Unknown) {
            continue;
        }
        let Some(id) = &m.canonical_stat_id else {
            continue;
        };
        if m.values.is_empty() {
            continue;
        }
        let v = m.values.iter().sum::<f64>() / m.values.len() as f64;
        *totals.entry(id.clone()).or_insert(0.0) += v;
    }
    totals
}

fn unsupported_lines(item: &Item) -> Vec<String> {
    item.mods
        .iter()
        .filter(|m| m.canonical_stat_id.is_none())
        .map(|m| m.text.clone())
        .chain(item.unknown_lines.iter().cloned())
        .collect()
}

pub fn compare_item(
    profile: &BuildProfile,
    slot_key: &str,
    candidate: &Item,
    catalog: &ModCatalog,
) -> ComparisonResult {
    let mut result = ComparisonResult {
        dps: None,
        slot: slot_key.to_string(),
        compatible: true,
        raw_delta: Vec::new(),
        target_warnings: Vec::new(),
        score: None,
        reasons: Vec::new(),
        unsupported: unsupported_lines(candidate),
        unscored: Vec::new(),
        engine_version: COMPARE_VERSION.to_string(),
    };

    if !candidate.slot.as_deref().is_some_and(|s| fits(slot_key, s)) {
        result.compatible = false;
        result.unsupported.clear();
        result.reasons.push(format!(
            "이 아이템({})은 {} 칸에 낄 수 없습니다.",
            candidate.item_class.as_deref().unwrap_or("알 수 없음"),
            slot_label_ko(slot_key)
        ));
        return result;
    }

    let current = profile.equipment.get(slot_key);
    if slot_key == WEAPON_SLOT && current.is_some_and(|c| c.slot != candidate.slot) {
        // Skills need their own kind of weapon, so the numbers do not compare.
        result.compatible = false;
        result.unsupported.clear();
        result
            .reasons
            .push("지금 낀 무기와 종류가 달라 비교하지 않습니다.".to_string());
        return result;
    }
    let before_item = current.map(stat_totals).unwrap_or_default();
    let after_item = stat_totals(candidate);
    if let Some(cur) = current {
        for l in unsupported_lines(cur) {
            result.unsupported.push(format!("(현재 장비) {l}"));
        }
    } else {
        result.reasons.push(format!(
            "{} 칸에 등록된 장비가 없어 빈 칸과 비교합니다.",
            slot_label_ko(slot_key)
        ));
    }

    // Per-stat deltas.
    let mut ids: Vec<&String> = before_item.keys().chain(after_item.keys()).collect();
    ids.sort();
    ids.dedup();
    for id in ids {
        let before = before_item.get(id).copied().unwrap_or(0.0);
        let after = after_item.get(id).copied().unwrap_or(0.0);
        if (after - before).abs() > f64::EPSILON {
            result.raw_delta.push(StatDelta {
                canonical_stat_id: id.clone(),
                label_ko: catalog.label_ko(id),
                before,
                after,
                delta: after - before,
            });
        }
    }

    // Totals across all registered equipment, with this slot swapped.
    let mut totals_before: BTreeMap<String, f64> = BTreeMap::new();
    for item in profile.equipment.values() {
        for (id, v) in stat_totals(item) {
            *totals_before.entry(id).or_insert(0.0) += v;
        }
    }
    let mut totals_after = totals_before.clone();
    for d in &result.raw_delta {
        *totals_after
            .entry(d.canonical_stat_id.clone())
            .or_insert(0.0) += d.delta;
    }
    for (id, &target) in &profile.thresholds {
        let b = totals_before.get(id).copied().unwrap_or(0.0);
        let a = totals_after.get(id).copied().unwrap_or(0.0);
        let msg = if a < target && a < b {
            Some(format!(
                "{}: 등록 장비 합계 {b:.0} → {a:.0}, 목표 {target:.0}에 {:.0} 부족합니다.",
                catalog.label_ko(id),
                target - a
            ))
        } else if a < target && b >= target {
            Some(format!(
                "{}: 목표 {target:.0} 아래로 내려갑니다 ({a:.0}).",
                catalog.label_ko(id)
            ))
        } else {
            None
        };
        if let Some(message) = msg {
            result.target_warnings.push(TargetWarning {
                canonical_stat_id: id.clone(),
                target,
                total_before: b,
                total_after: a,
                message,
            });
        }
    }
    if !result.target_warnings.is_empty() || !profile.thresholds.is_empty() {
        result.reasons.push(
            "목표 합계는 등록한 장비만 더한 값이며 캐릭터의 최종 수치가 아닙니다.".to_string(),
        );
    }

    result.unscored = result
        .raw_delta
        .iter()
        .map(|d| &d.canonical_stat_id)
        .filter(|id| {
            catalog
                .get(id)
                .and_then(|def| def.reference_max)
                .map_or(true, |r| r <= 0.0)
        })
        .cloned()
        .collect();

    // Score: normalise by the catalog reference value so units do not mix.
    let mut weighted = false;
    let mut score = 0.0;
    for d in &result.raw_delta {
        let Some(&w) = profile.weights.get(&d.canonical_stat_id) else {
            continue;
        };
        let reference = catalog
            .get(&d.canonical_stat_id)
            .and_then(|def| def.reference_max)
            .filter(|r| *r > 0.0);
        let Some(reference) = reference else {
            continue;
        };
        weighted = true;
        score += w * d.delta / reference;
    }
    if weighted {
        result.score = Some((score * 100.0).round() / 100.0);
    }

    if slot_key == WEAPON_SLOT {
        let before = current.and_then(weapon_dps);
        if let (Some(before), Some(after)) = (before, weapon_dps(candidate)) {
            result.dps = Some(DpsChange { before, after });
            result.score = Some(((after - before) / before * 100.0).round() / 100.0);
            result.unscored = result
                .raw_delta
                .iter()
                .map(|d| d.canonical_stat_id.clone())
                .filter(|id| !IN_DPS.contains(&id.as_str()))
                .collect();
        }
    }

    // Deterministic reason lines.
    let better = result.raw_delta.iter().filter(|d| d.delta > 0.0).count();
    let worse = result.raw_delta.iter().filter(|d| d.delta < 0.0).count();
    result
        .reasons
        .push(format!("변화: 증가 {better}개, 감소 {worse}개."));
    if let Some(s) = result.score {
        result.reasons.push(if s > 0.0 {
            "프로필 가중치 기준으로 후보가 더 낫습니다.".to_string()
        } else if s < 0.0 {
            "프로필 가중치 기준으로 현재 장비가 더 낫습니다.".to_string()
        } else {
            "프로필 가중치 기준으로 차이가 없습니다.".to_string()
        });
    } else {
        result
            .reasons
            .push("가중치를 둔 옵션이 없어 점수를 내지 않았습니다.".to_string());
    }
    if !result.target_warnings.is_empty() {
        result
            .reasons
            .push("목표 미달 경고가 있으면 점수보다 먼저 확인하세요.".to_string());
    }
    result
}
