//! Item Value Engine: rates a rare item on its own, without the player's
//! build or market prices.
//!
//! Score (0–100, per build archetype) = 30% modifier quality + 30% effective
//! modifiers + 25% synergy + 15% base fit. The weights and every number in
//! the bundled rule set are a starting hypothesis to be tuned on reviewed
//! samples. The score is not a price and must not be converted into one.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use crate::catalog::{ModCatalog, ModDefinition};
use crate::model::*;

pub const ENGINE_VERSION: &str = "value-engine-0.1.0";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ComponentWeights {
    pub quality: f64,
    pub effective: f64,
    pub synergy: f64,
    pub base: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Archetype {
    pub id: String,
    pub label_ko: String,
    /// canonical stat id → importance 0..1 for this archetype.
    pub mod_weights: BTreeMap<String, f64>,
    /// slot → base type → fit 0..1. Missing base falls back to `defaultBaseFit`.
    #[serde(default)]
    pub base_fit: BTreeMap<String, BTreeMap<String, f64>>,
}

/// Bonus when the item has at least `minCount` modifiers whose ids are in
/// `anyOf` (and, if set, every id in `allOf`).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ComboRule {
    pub id: String,
    /// Empty means the rule applies to every archetype.
    #[serde(default)]
    pub archetypes: Vec<String>,
    #[serde(default)]
    pub all_of: Vec<String>,
    #[serde(default)]
    pub any_of: Vec<String>,
    #[serde(default)]
    pub min_count: usize,
    pub amount: f64,
    pub reason_ko: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum BaseStatKind {
    /// Weapon damage per second.
    Dps,
    /// Armour + evasion + energy shield.
    Defence,
}

/// The item's own numbers, compared with `flat + perLevel * itemLevel^power`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BaseStat {
    pub kind: BaseStatKind,
    pub flat: f64,
    pub per_level: f64,
    pub power: i32,
}

/// How some slots are scored differently from jewellery.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SlotGroup {
    pub slots: Vec<String>,
    /// Empty means every archetype.
    #[serde(default)]
    pub archetypes: Vec<String>,
    #[serde(default)]
    pub components: Option<ComponentWeights>,
    #[serde(default)]
    pub base_stat: Option<BaseStat>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ValueRuleSet {
    pub version: String,
    pub game_version: String,
    pub league_scope: String,
    pub supported_slots: Vec<String>,
    /// Slots whose numbers have been looked at; the rest stay low confidence.
    #[serde(default)]
    pub validated_slots: Vec<String>,
    #[serde(default)]
    pub slot_groups: Vec<SlotGroup>,
    pub components: ComponentWeights,
    /// A modifier counts as effective when its archetype weight is at least this.
    pub effective_threshold: f64,
    /// Effective modifier count that earns the full effective component.
    pub effective_target: usize,
    pub default_base_fit: f64,
    pub relevant_archetype_min_score: f64,
    pub archetypes: Vec<Archetype>,
    pub synergy_rules: Vec<ComboRule>,
    pub conflict_rules: Vec<ComboRule>,
    /// Free text: where the numbers come from.
    pub provenance: String,
    /// True while weights are hand-made guesses and not validated on data.
    pub heuristic: bool,
}

impl ValueRuleSet {
    pub fn bundled() -> Self {
        serde_json::from_str(include_str!("../data/value_rules.json"))
            .expect("bundled value rules must be valid JSON")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Grade {
    A,
    B,
    C,
    D,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SuggestedAction {
    /// Worth checking on the trade site or keeping.
    SellOrKeepReview,
    /// Not enough evidence; show the reasons and let the player decide.
    Hold,
    /// Shown only with enough evidence and no unknown lines.
    VendorCandidate,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PerModAssessment {
    pub canonical_stat_id: Option<String>,
    pub text: String,
    pub supported: bool,
    /// Weight in the best archetype.
    pub weight: f64,
    pub effective: bool,
    /// 0..1 estimate from the heuristic reference value; `None` if unknown.
    pub quality: Option<f64>,
    pub tier: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScoreBreakdown {
    pub quality: f64,
    pub effective: f64,
    pub synergy: f64,
    pub base: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchetypeScore {
    pub archetype_id: String,
    pub label_ko: String,
    pub score: f64,
    pub effective_mod_count: usize,
    pub breakdown: ScoreBreakdown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemValueResult {
    pub grade: Option<Grade>,
    pub score: Option<f64>,
    pub best_archetype: Option<String>,
    pub supported_mod_count: usize,
    pub effective_mod_count: Option<usize>,
    pub per_mod: Vec<PerModAssessment>,
    pub relevant_archetypes: Vec<ArchetypeScore>,
    pub synergies: Vec<String>,
    pub conflicts: Vec<String>,
    pub suggested_action: SuggestedAction,
    pub confidence: Confidence,
    pub reasons: Vec<String>,
    pub unknowns: Vec<String>,
    pub rule_version: String,
    pub catalog_version: String,
    pub engine_version: String,
    /// Always "시세 미확인" from this engine: prices come from a separate engine.
    pub market_note: String,
}

pub struct ItemValueEngine {
    pub catalog: ModCatalog,
    pub rules: ValueRuleSet,
}

impl Default for ItemValueEngine {
    fn default() -> Self {
        Self {
            catalog: ModCatalog::bundled(),
            rules: ValueRuleSet::bundled(),
        }
    }
}

impl ItemValueEngine {
    pub fn new(catalog: ModCatalog, rules: ValueRuleSet) -> Self {
        Self { catalog, rules }
    }

    pub fn assess(&self, item: &Item) -> ItemValueResult {
        let mut reasons = Vec::new();
        let explicit: Vec<&Mod> = item.explicit_mods().collect();
        let unknown_mods: Vec<&Mod> = item
            .mods
            .iter()
            .filter(|m| m.canonical_stat_id.is_none())
            .collect();
        let unknowns: Vec<String> = unknown_mods
            .iter()
            .map(|m| m.text.clone())
            .chain(item.unknown_lines.iter().cloned())
            .collect();

        let slot_supported = item
            .slot
            .as_ref()
            .is_some_and(|s| self.rules.supported_slots.contains(s));
        let supported: Vec<&Mod> = explicit
            .iter()
            .copied()
            .filter(|m| self.mod_applies(m, item.slot.as_deref()))
            .collect();

        let mut blockers = Vec::new();
        if item.rarity != Rarity::Rare {
            blockers.push("희귀만 점수 냄".to_string());
        }
        if !item.identified {
            blockers.push("미확인 아이템".to_string());
        }
        if !slot_supported {
            blockers.push(format!(
                "지원 안 하는 종류: {}",
                item.item_class.as_deref().unwrap_or("알 수 없음")
            ));
        }
        if supported.is_empty() && blockers.is_empty() {
            blockers.push("아는 옵션 없음".to_string());
        }
        let unknown_explicit = unknown_mods
            .iter()
            .filter(|m| m.kind != ModKind::Implicit && m.kind != ModKind::Rune)
            .count();
        // Read, but without a score rule: as blind to the score as an unread line.
        let text_only = explicit
            .iter()
            .filter(|m| {
                m.canonical_stat_id
                    .as_deref()
                    .is_some_and(ModDefinition::is_text_only)
            })
            .count();
        let unscored = unknown_explicit + text_only;
        let explicit_total = supported.len() + unscored;
        let unknown_ratio = if explicit_total == 0 {
            0.0
        } else {
            unscored as f64 / explicit_total as f64
        };
        if unknown_ratio > 1.0 / 3.0 && item.rarity == Rarity::Rare {
            blockers.push(format!("기준 없는 옵션 많음 ({unscored}/{explicit_total})"));
        }

        if !blockers.is_empty() {
            return ItemValueResult {
                grade: None,
                score: None,
                best_archetype: None,
                supported_mod_count: supported.len(),
                effective_mod_count: None,
                per_mod: self.per_mod(&explicit, None, item.slot.as_deref()),
                relevant_archetypes: Vec::new(),
                synergies: Vec::new(),
                conflicts: Vec::new(),
                suggested_action: SuggestedAction::Hold,
                confidence: Confidence::Low,
                reasons: blockers,
                unknowns,
                rule_version: self.rules.version.clone(),
                catalog_version: self.catalog.version.clone(),
                engine_version: ENGINE_VERSION.to_string(),
                market_note: "시세 미확인".to_string(),
            };
        }

        let slot = item.slot.as_deref().expect("slot checked above");
        let mut scores: Vec<(ArchetypeScore, Vec<String>, Vec<String>)> = self
            .rules
            .archetypes
            .iter()
            .filter(|a| {
                self.group(slot).map_or(true, |g| {
                    g.archetypes.is_empty() || g.archetypes.contains(&a.id)
                })
            })
            .map(|a| self.score_archetype(a, item, slot, &supported))
            .collect();
        scores.sort_by(|a, b| b.0.score.total_cmp(&a.0.score));
        let (best, synergies, conflicts) = scores[0].clone();
        let best_arch = self
            .rules
            .archetypes
            .iter()
            .find(|a| a.id == best.archetype_id)
            .expect("best archetype exists");

        let relevant: Vec<ArchetypeScore> = scores
            .iter()
            .map(|s| s.0.clone())
            .filter(|s| s.score >= self.rules.relevant_archetype_min_score)
            .collect();

        let mut confidence = if unknown_explicit == 0 {
            Confidence::High
        } else {
            Confidence::Medium
        };
        if self.rules.heuristic && confidence > Confidence::Medium {
            confidence = Confidence::Medium;
            reasons.push("검증 전 규칙".to_string());
        }
        if unknown_explicit > 0 {
            reasons.push(format!("모르는 옵션 {unknown_explicit}개 제외"));
        }

        // A stat no build rule weighs would only drag the score down; the
        // result is then too weak a basis for discarding the item.
        let unweighted = supported
            .iter()
            .filter_map(|m| m.canonical_stat_id.as_ref())
            .filter(|id| {
                !self
                    .rules
                    .archetypes
                    .iter()
                    .any(|a| a.mod_weights.contains_key(*id))
            })
            .count()
            + text_only;
        if unweighted > 0 {
            confidence = Confidence::Low;
            reasons.push(format!("기준 없는 옵션 {unweighted}개"));
        }

        let score = (best.score * 10.0).round() / 10.0;
        let grade = match score {
            s if s >= 80.0 => Grade::A,
            s if s >= 65.0 => Grade::B,
            s if s >= 45.0 => Grade::C,
            _ => Grade::D,
        };
        let action = if score >= 65.0 {
            SuggestedAction::SellOrKeepReview
        } else if score < 30.0 && unknowns.is_empty() && confidence >= Confidence::Medium {
            SuggestedAction::VendorCandidate
        } else {
            SuggestedAction::Hold
        };

        if !self.rules.validated_slots.iter().any(|s| s == slot) {
            confidence = Confidence::Low;
            reasons.push("추정 기준 (참고용)".to_string());
        }
        reasons.insert(
            0,
            format!("{} · 유효 {}개", best.label_ko, best.effective_mod_count),
        );
        reasons.extend(synergies.iter().cloned());
        reasons.extend(conflicts.iter().cloned());

        ItemValueResult {
            grade: Some(grade),
            score: Some(score),
            best_archetype: Some(best.archetype_id.clone()),
            supported_mod_count: supported.len(),
            effective_mod_count: Some(best.effective_mod_count),
            per_mod: self.per_mod(&explicit, Some(best_arch), item.slot.as_deref()),
            relevant_archetypes: relevant,
            synergies,
            conflicts,
            suggested_action: action,
            confidence,
            reasons,
            unknowns,
            rule_version: self.rules.version.clone(),
            catalog_version: self.catalog.version.clone(),
            engine_version: ENGINE_VERSION.to_string(),
            market_note: "시세 미확인".to_string(),
        }
    }

    fn group(&self, slot: &str) -> Option<&SlotGroup> {
        self.rules
            .slot_groups
            .iter()
            .find(|g| g.slots.iter().any(|s| s == slot))
    }

    fn mod_applies(&self, m: &Mod, slot: Option<&str>) -> bool {
        let Some(id) = &m.canonical_stat_id else {
            return false;
        };
        let Some(def) = self.catalog.get(id) else {
            return false;
        };
        slot.is_some_and(|s| def.applicable_slots.iter().any(|x| x == s))
    }

    fn mod_quality(&self, m: &Mod, slot: Option<&str>) -> Option<f64> {
        let def = self.catalog.get(m.canonical_stat_id.as_deref()?)?;
        let reference = slot
            .and_then(|s| def.reference_by_slot.get(s).copied())
            .or(def.reference_max)?;
        if m.values.is_empty() || reference <= 0.0 {
            return None;
        }
        let avg = m.values.iter().sum::<f64>() / m.values.len() as f64;
        Some((avg / reference).clamp(0.0, 1.0))
    }

    fn score_archetype(
        &self,
        arch: &Archetype,
        item: &Item,
        slot: &str,
        supported: &[&Mod],
    ) -> (ArchetypeScore, Vec<String>, Vec<String>) {
        let weight = |m: &Mod| -> f64 {
            m.canonical_stat_id
                .as_ref()
                .and_then(|id| arch.mod_weights.get(id))
                .copied()
                .unwrap_or(0.0)
        };

        // Quality: weight-averaged roll quality of the modifiers this archetype uses.
        let (mut wsum, mut qsum) = (0.0, 0.0);
        for m in supported {
            let w = weight(m);
            if w > 0.0 {
                if let Some(q) = self.mod_quality(m, Some(slot)) {
                    wsum += w;
                    qsum += w * q;
                }
            }
        }
        let quality = if wsum > 0.0 { qsum / wsum } else { 0.0 };

        let effective_count = supported
            .iter()
            .filter(|m| weight(m) >= self.rules.effective_threshold)
            .count();
        let effective =
            (effective_count as f64 / self.rules.effective_target.max(1) as f64).min(1.0);

        let ids: Vec<&str> = supported
            .iter()
            .filter_map(|m| m.canonical_stat_id.as_deref())
            .collect();
        let mut synergy_reasons = Vec::new();
        let mut synergy = 0.0;
        for rule in &self.rules.synergy_rules {
            if rule_applies(rule, &arch.id, &ids) {
                synergy += rule.amount;
                synergy_reasons.push(rule.reason_ko.clone());
            }
        }
        let mut conflict_reasons = Vec::new();
        for rule in &self.rules.conflict_rules {
            if rule_applies(rule, &arch.id, &ids) {
                synergy -= rule.amount;
                conflict_reasons.push(rule.reason_ko.clone());
            }
        }
        let synergy = synergy.clamp(0.0, 1.0);

        let measured = self
            .group(slot)
            .and_then(|g| g.base_stat.as_ref())
            .and_then(|b| base_ratio(b, item));
        let base = measured.unwrap_or_else(|| {
            arch.base_fit
                .get(slot)
                .and_then(|m| m.get(&item.base_type))
                .copied()
                .unwrap_or(self.rules.default_base_fit)
        });

        let c = self
            .group(slot)
            .and_then(|g| g.components.as_ref())
            .unwrap_or(&self.rules.components);
        let score = 100.0
            * (c.quality * quality + c.effective * effective + c.synergy * synergy + c.base * base);

        (
            ArchetypeScore {
                archetype_id: arch.id.clone(),
                label_ko: arch.label_ko.clone(),
                score: (score * 10.0).round() / 10.0,
                effective_mod_count: effective_count,
                breakdown: ScoreBreakdown {
                    quality,
                    effective,
                    synergy,
                    base,
                },
            },
            synergy_reasons,
            conflict_reasons,
        )
    }

    fn per_mod(
        &self,
        mods: &[&Mod],
        arch: Option<&Archetype>,
        slot: Option<&str>,
    ) -> Vec<PerModAssessment> {
        mods.iter()
            .map(|m| {
                let supported = m.canonical_stat_id.is_some();
                let weight = arch
                    .zip(m.canonical_stat_id.as_ref())
                    .and_then(|(a, id)| a.mod_weights.get(id))
                    .copied()
                    .unwrap_or(0.0);
                PerModAssessment {
                    canonical_stat_id: m.canonical_stat_id.clone(),
                    text: m.text.clone(),
                    supported,
                    weight,
                    effective: weight >= self.rules.effective_threshold,
                    quality: self.mod_quality(m, slot),
                    tier: m.tier,
                }
            })
            .collect()
    }
}

fn rule_applies(rule: &ComboRule, archetype: &str, ids: &[&str]) -> bool {
    if !rule.archetypes.is_empty() && !rule.archetypes.iter().any(|a| a == archetype) {
        return false;
    }
    if !rule.all_of.iter().all(|id| ids.contains(&id.as_str())) {
        return false;
    }
    if rule.min_count > 0 {
        let n = ids
            .iter()
            .filter(|id| rule.any_of.iter().any(|a| a == **id))
            .count();
        if n < rule.min_count {
            return false;
        }
    }
    true
}

/// Every number range in a property such as `23-80` or `1-9, 3-5`, averaged.
fn average_of(item: &Item, names: &[&str]) -> f64 {
    item.properties
        .iter()
        .filter(|p| names.contains(&p.name.as_str()))
        .flat_map(|p| p.value.split(','))
        .filter_map(|range| {
            let numbers: Vec<f64> = range
                .split(['-', '~', ' '])
                .filter_map(|n| n.trim().trim_end_matches('%').parse().ok())
                .collect();
            (!numbers.is_empty()).then(|| numbers.iter().sum::<f64>() / numbers.len() as f64)
        })
        .sum()
}

/// Damage per second from the numbers the game prints on a weapon.
pub fn weapon_dps(item: &Item) -> Option<f64> {
    let damage = average_of(
        item,
        &[
            "물리 피해",
            "화염 피해",
            "냉기 피해",
            "번개 피해",
            "원소 피해",
            "카오스 피해",
            "Physical Damage",
            "Fire Damage",
            "Cold Damage",
            "Lightning Damage",
            "Elemental Damage",
            "Chaos Damage",
        ],
    );
    let dps = damage * average_of(item, &["초당 공격 횟수", "Attacks per Second"]);
    (dps > 0.0).then_some(dps)
}

/// How good the item's own damage or defence is for its item level, 0..1.
fn base_ratio(rule: &BaseStat, item: &Item) -> Option<f64> {
    let level = f64::from(item.item_level?);
    let value = match rule.kind {
        BaseStatKind::Dps => weapon_dps(item)?,
        BaseStatKind::Defence => {
            average_of(item, &["방어도", "Armour"])
                + average_of(item, &["회피", "Evasion Rating", "Evasion"])
                // Energy shield numbers run much smaller than the other two.
                + 2.5 * average_of(item, &["에너지 보호막", "Energy Shield"])
        }
    };
    let reference = rule.flat + rule.per_level * level.powi(rule.power);
    (value > 0.0 && reference > 0.0).then(|| (value / reference).clamp(0.0, 1.0))
}
