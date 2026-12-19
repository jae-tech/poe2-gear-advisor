//! Item Value Engine: rates a rare item on its own, without the player's
//! build or market prices.
//!
//! Score (0–100, per build archetype) = 30% modifier quality + 30% effective
//! modifiers + 25% synergy + 15% base fit. The weights and every number in
//! the bundled rule set are a starting hypothesis to be tuned on reviewed
//! samples. The score is not a price and must not be converted into one.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use crate::catalog::ModCatalog;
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

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ValueRuleSet {
    pub version: String,
    pub game_version: String,
    pub league_scope: String,
    pub supported_slots: Vec<String>,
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
            blockers.push("희귀(노란색) 아이템만 감정합니다.".to_string());
        }
        if !item.identified {
            blockers.push("미확인 아이템이라 옵션을 알 수 없습니다.".to_string());
        }
        if !slot_supported {
            blockers.push(format!(
                "아직 지원하지 않는 장비 유형입니다: {}",
                item.item_class.as_deref().unwrap_or("알 수 없음")
            ));
        }
        if supported.is_empty() && blockers.is_empty() {
            blockers.push("인식한 옵션이 없습니다.".to_string());
        }
        let unknown_explicit = unknown_mods
            .iter()
            .filter(|m| m.kind != ModKind::Implicit && m.kind != ModKind::Rune)
            .count();
        let explicit_total = supported.len() + unknown_explicit;
        let unknown_ratio = if explicit_total == 0 {
            0.0
        } else {
            unknown_explicit as f64 / explicit_total as f64
        };
        if unknown_ratio > 1.0 / 3.0 {
            blockers.push(format!(
                "인식하지 못한 옵션이 많습니다({unknown_explicit}/{explicit_total}). 점수를 생략합니다."
            ));
        }

        if !blockers.is_empty() {
            return ItemValueResult {
                grade: None,
                score: None,
                best_archetype: None,
                supported_mod_count: supported.len(),
                effective_mod_count: None,
                per_mod: self.per_mod(&explicit, None),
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
            reasons.push(
                "감정 규칙이 아직 검증 전 가설 값이라 신뢰도를 '중간'으로 제한합니다.".to_string(),
            );
        }
        if unknown_explicit > 0 {
            reasons.push(format!(
                "인식하지 못한 옵션 {unknown_explicit}개는 점수에서 빠졌습니다."
            ));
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
            .count();
        if unweighted > 0 {
            confidence = Confidence::Low;
            reasons.push(format!(
                "아직 평가 기준이 없는 옵션 {unweighted}개가 있어 점수가 낮게 나올 수 있습니다."
            ));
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

        reasons.insert(
            0,
            format!(
                "가장 잘 맞는 빌드 유형: {} (유효 옵션 {}개)",
                best.label_ko, best.effective_mod_count
            ),
        );
        reasons.extend(synergies.iter().cloned());
        reasons.extend(conflicts.iter().cloned());

        ItemValueResult {
            grade: Some(grade),
            score: Some(score),
            best_archetype: Some(best.archetype_id.clone()),
            supported_mod_count: supported.len(),
            effective_mod_count: Some(best.effective_mod_count),
            per_mod: self.per_mod(&explicit, Some(best_arch)),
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

    fn mod_applies(&self, m: &Mod, slot: Option<&str>) -> bool {
        let Some(id) = &m.canonical_stat_id else {
            return false;
        };
        let Some(def) = self.catalog.get(id) else {
            return false;
        };
        slot.is_some_and(|s| def.applicable_slots.iter().any(|x| x == s))
    }

    fn mod_quality(&self, m: &Mod) -> Option<f64> {
        let def = self.catalog.get(m.canonical_stat_id.as_deref()?)?;
        let reference = def.reference_max?;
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
                if let Some(q) = self.mod_quality(m) {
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

        let base = arch
            .base_fit
            .get(slot)
            .and_then(|m| m.get(&item.base_type))
            .copied()
            .unwrap_or(self.rules.default_base_fit);

        let c = &self.rules.components;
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

    fn per_mod(&self, mods: &[&Mod], arch: Option<&Archetype>) -> Vec<PerModAssessment> {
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
                    quality: self.mod_quality(m),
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
