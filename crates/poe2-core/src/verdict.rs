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
                Some(d) => dps_line(d.before, d.after),
                None => format!("{}보다 {:+.2}", slot_label_ko(&cmp.slot), score),
            }];
            if !cmp.unsupported.is_empty() {
                reasons.push(format!("모르는 옵션 {}개 제외", cmp.unsupported.len()));
            }
            if !cmp.unscored.is_empty() {
                reasons.push(format!(
                    "점수 제외: {}",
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
        let reasons = if value.reasons.is_empty() {
            vec!["점수 없음".to_string()]
        } else {
            value.reasons.clone()
        };
        return make(VerdictKind::Hold, "보류", None, Confidence::Low, reasons);
    };

    let mut reasons = Vec::new();
    if let Some((cmp, s)) = best {
        reasons.push(match cmp.dps {
            Some(d) => dps_line(d.before, d.after),
            None => format!("{}보다 {:+.2} (부족)", slot_label_ko(&cmp.slot), s),
        });
    } else if ctx.comparisons.is_empty() {
        reasons.push("장착 장비 없음 (비교 안 함)".to_string());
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
                reasons.push(format!("{score:.0}점 · 내 빌드용"));
                make(VerdictKind::Keep, "보관", None, value.confidence, reasons)
            } else {
                let note = if ctx.profile_archetype.is_some() {
                    "다른 빌드용"
                } else {
                    "옵션 좋음"
                };
                reasons.push(format!("{score:.0}점 · {note}, 시세 확인"));
                make(VerdictKind::Sell, "판매", None, value.confidence, reasons)
            }
        }
        Grade::C => {
            reasons.push(format!("{score:.0}점 · 애매, 시세 확인"));
            make(VerdictKind::Hold, "보류", None, value.confidence, reasons)
        }
        Grade::D => {
            if value.unknowns.is_empty() && value.confidence >= Confidence::Medium {
                let method = salvage_method(item);
                reasons.push(format!(
                    "{score:.0}점 · 낮음 · {}",
                    match method {
                        SalvageMethod::SalvageBench => "회수 작업대",
                        SalvageMethod::Disenchant => "마법사 상인 분해",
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
                reasons.push(format!("{score:.0}점 · 낮지만 확실치 않음"));
                make(VerdictKind::Hold, "보류", None, Confidence::Low, reasons)
            }
        }
    }
}

/// `DPS 54 → 93 (+72%)`
fn dps_line(before: f64, after: f64) -> String {
    format!(
        "DPS {before:.0} → {after:.0} ({:+.0}%)",
        (after - before) / before * 100.0
    )
}

/// A better item that cannot be worn yet is kept for later, not swapped in.
pub fn apply_wear(verdict: &mut Verdict, wear: &WearCheck) {
    let swap = matches!(verdict.kind, VerdictKind::Equip | VerdictKind::EquipCaution);
    if swap && wear.status == WearStatus::Blocked {
        verdict.kind = VerdictKind::Keep;
        verdict.label_ko = "보관".to_string();
        verdict
            .reasons
            .insert(0, format!("착용 불가: {}", wear.reasons.join(" · ")));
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
