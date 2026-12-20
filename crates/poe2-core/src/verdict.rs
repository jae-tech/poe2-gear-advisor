//! Final verdict for one item: equip, sell on the trade site, salvage, keep,
//! or hold. It combines the Item Value Engine result with the slot
//! comparisons, and it never invents a price: "sell" only means the item looks
//! valuable enough to look up on the trade site.

use serde::{Deserialize, Serialize};

use crate::compare::{slot_label_ko, ComparisonResult};
use crate::model::{Confidence, Item};
use crate::value::{Grade, ItemValueResult};
use crate::wear::{WearCheck, WearStatus};

pub const VERDICT_VERSION: &str = "verdict-0.1.0";

/// Minimum compare score (sum of weight × delta / reference value) that
/// counts as a real upgrade. Heuristic, to be tuned on reviewed samples.
pub const MIN_UPGRADE_SCORE: f64 = 0.15;
/// For weapons the score is the relative change in damage per second.
pub const MIN_DPS_GAIN: f64 = 0.05;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum VerdictKind {
    /// Better than what is equipped in a slot.
    Equip,
    /// Better in some stats but misses a target; check before swapping.
    EquipCaution,
    /// Valuable on its own but not an upgrade: look it up on the trade site.
    Sell,
    /// Low value: break it down (disenchant or salvage) for materials.
    Salvage,
    /// Not an upgrade now, but fits the build's archetype.
    Keep,
    /// Not enough evidence either way.
    Hold,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SalvageMethod {
    /// Salvage Bench: items with quality or rune sockets.
    SalvageBench,
    /// Caster vendor disenchant: Magic and Rare items give shards.
    Disenchant,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Verdict {
    pub kind: VerdictKind,
    pub label_ko: String,
    /// Equipment slot key for `Equip` and `EquipCaution`.
    pub slot: Option<String>,
    pub salvage_method: Option<SalvageMethod>,
    pub confidence: Confidence,
    pub reasons: Vec<String>,
    pub version: String,
}

/// What the build profile contributes to the verdict.
#[derive(Debug, Clone, Default)]
pub struct VerdictContext<'a> {
    /// Archetype id the player is building, if set.
    pub profile_archetype: Option<&'a str>,
    /// One comparison per candidate slot (e.g. `ring1`, `ring2`).
    pub comparisons: &'a [ComparisonResult],
}

pub fn decide(item: &Item, value: &ItemValueResult, ctx: &VerdictContext) -> Verdict {
    let make =
        |kind, label: &str, slot: Option<String>, confidence, reasons: Vec<String>| Verdict {
            kind,
            label_ko: label.to_string(),
            slot,
            salvage_method: None,
            confidence,
            reasons,
            version: VERDICT_VERSION.to_string(),
        };

    // 1. Best upgrade among compatible slots.
    let best = ctx
        .comparisons
        .iter()
        .filter(|c| c.compatible)
        .filter_map(|c| c.score.map(|s| (c, s)))
        .max_by(|a, b| a.1.total_cmp(&b.1));

    if let Some((cmp, score)) = best {
        let needed = if cmp.dps.is_some() {
            MIN_DPS_GAIN
        } else {
            MIN_UPGRADE_SCORE
        };
        if score >= needed {
            let mut reasons = vec![match cmp.dps {
                Some(d) => format!(
                    "지금 낀 무기보다 DPS가 {:.0}에서 {:.0}으로 {:.0}% 높습니다.",
                    d.before,
                    d.after,
                    score * 100.0
                ),
                None => format!(
                    "지금 낀 {}보다 내 빌드 기준 점수가 {:+.2} 높습니다.",
                    slot_label_ko(&cmp.slot),
                    score
                ),
            }];
            if !cmp.unsupported.is_empty() {
                reasons.push(format!(
                    "인식하지 못한 옵션 {}개는 비교에서 빠졌습니다.",
                    cmp.unsupported.len()
                ));
            }
            if !cmp.unscored.is_empty() {
                reasons.push(format!(
                    "점수에 반영하지 못한 변화가 있습니다: {}",
                    cmp.unscored
                        .iter()
                        .map(|id| {
                            cmp.raw_delta
                                .iter()
                                .find(|d| &d.canonical_stat_id == id)
                                .map_or(id.as_str(), |d| d.label_ko.as_str())
                        })
                        .collect::<Vec<_>>()
                        .join(", ")
                ));
            }
            return if cmp.target_warnings.is_empty() {
                let conf = if cmp.unsupported.is_empty() && cmp.unscored.is_empty() {
                    Confidence::Medium
                } else {
                    Confidence::Low
                };
                make(
                    VerdictKind::Equip,
                    "교체",
                    Some(cmp.slot.clone()),
                    conf,
                    reasons,
                )
            } else {
                reasons.extend(cmp.target_warnings.iter().map(|w| w.message.clone()));
                make(
                    VerdictKind::EquipCaution,
                    "교체 주의",
                    Some(cmp.slot.clone()),
                    Confidence::Low,
                    reasons,
                )
            };
        }
    }

    // 2. Without a score from the Item Value Engine there is no basis.
    let (Some(grade), Some(score)) = (value.grade, value.score) else {
        let mut reasons = vec!["감정 점수를 낼 수 없어 판단을 보류합니다.".to_string()];
        reasons.extend(value.reasons.iter().cloned());
        return make(VerdictKind::Hold, "보류", None, Confidence::Low, reasons);
    };

    let mut reasons = Vec::new();
    if let Some((cmp, s)) = best {
        reasons.push(match cmp.dps {
            Some(d) => format!(
                "DPS가 {:.0}에서 {:.0}: 지금 낀 무기를 바꿀 만큼 오르지 않습니다.",
                d.before, d.after
            ),
            None => format!(
                "{} 비교 점수 {:+.2}: 교체할 만큼 좋아지지는 않습니다.",
                slot_label_ko(&cmp.slot),
                s
            ),
        });
    } else if ctx.comparisons.is_empty() {
        reasons.push("빌드 프로필/장착 장비가 없어 교체 여부는 비교하지 않았습니다.".to_string());
    }

    let fits_my_build = ctx.profile_archetype.is_some_and(|a| {
        value
            .relevant_archetypes
            .iter()
            .any(|r| r.archetype_id == a)
    });

    match grade {
        Grade::A | Grade::B => {
            if fits_my_build {
                reasons.push(format!(
                    "감정 {score:.0}점이고 내 빌드 유형과 맞아 부캐·교체용으로 보관할 만합니다."
                ));
                make(VerdictKind::Keep, "보관", None, value.confidence, reasons)
            } else {
                reasons.push(format!(
                    "감정 {score:.0}점으로 옵션 조합이 좋지만 내 빌드에는 쓰이지 않습니다. 거래소에서 비슷한 매물 시세를 확인해 보세요 (시세는 알 수 없음)."
                ));
                make(VerdictKind::Sell, "판매", None, value.confidence, reasons)
            }
        }
        Grade::C => {
            reasons.push(format!(
                "감정 {score:.0}점으로 애매합니다. 거래소 시세를 보고 정하거나, 급하면 보관하세요."
            ));
            make(VerdictKind::Hold, "보류", None, value.confidence, reasons)
        }
        Grade::D => {
            if value.unknowns.is_empty() && value.confidence >= Confidence::Medium {
                let method = salvage_method(item);
                reasons.push(format!(
                    "감정 {score:.0}점으로 활용도가 낮습니다. {}",
                    match method {
                        SalvageMethod::SalvageBench =>
                            "퀄리티나 룬 홈이 있어 회수 작업대에서 재료로 바꿀 수 있습니다.",
                        SalvageMethod::Disenchant =>
                            "마법사 상인에게 분해해 조각(희귀 → 리갈 조각)을 얻을 수 있습니다.",
                    }
                ));
                let mut v = make(
                    VerdictKind::Salvage,
                    "분해",
                    None,
                    value.confidence,
                    reasons,
                );
                v.salvage_method = Some(method);
                v
            } else {
                reasons.push(format!(
                    "감정 {score:.0}점으로 낮지만 기준이 확실하지 않아 분해를 권하지 않습니다."
                ));
                make(VerdictKind::Hold, "보류", None, Confidence::Low, reasons)
            }
        }
    }
}

/// A better item that cannot be worn yet is kept for later, not swapped in.
pub fn apply_wear(verdict: &mut Verdict, wear: &WearCheck) {
    let swap = matches!(verdict.kind, VerdictKind::Equip | VerdictKind::EquipCaution);
    if swap && wear.status == WearStatus::Blocked {
        verdict.kind = VerdictKind::Keep;
        verdict.label_ko = "보관".to_string();
        verdict.reasons.insert(
            0,
            format!(
                "지금은 착용할 수 없어 보관합니다: {}",
                wear.reasons.join(" · ")
            ),
        );
    }
}

/// Items with quality or rune sockets go to the Salvage Bench; salvaging
/// there replaces disenchanting (they are mutually exclusive). Socket
/// detection is best effort until real item text confirms the label.
pub fn salvage_method(item: &Item) -> SalvageMethod {
    let has_quality = item.quality.is_some_and(|q| q > 0);
    let has_sockets = item.properties.iter().any(|p| {
        let n = p.name.to_lowercase();
        n.contains("socket") || n.contains("홈") || n.contains("소켓")
    });
    if has_quality || has_sockets {
        SalvageMethod::SalvageBench
    } else {
        SalvageMethod::Disenchant
    }
}
