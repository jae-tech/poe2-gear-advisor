//! Trade-site search helper: turns an item into a checklist the player can
//! copy and use on the official trade site by hand.
//!
//! No trade URL or query is generated and nothing is sent anywhere. The
//! suggested minimums are a starting point for the player to loosen or
//! tighten; they are not prices and not a statement about demand.

use serde::{Deserialize, Serialize};

use crate::catalog::ModCatalog;
use crate::model::*;
use crate::value::ItemValueResult;

/// Suggested minimum = current value × this, rounded down.
pub const DEFAULT_MARGIN: f64 = 0.8;
const MAX_MODS: usize = 6;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TradeMod {
    pub canonical_stat_id: String,
    pub text_ko: String,
    pub text_en: String,
    pub current: f64,
    pub suggested_min: f64,
    pub tier: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TradeChecklist {
    pub name: Option<String>,
    pub base_type: String,
    pub slot: Option<String>,
    pub item_level: Option<u32>,
    pub mods: Vec<TradeMod>,
    /// Modifier lines the catalog does not know (cannot be searched by id here).
    pub unrecognized: Vec<String>,
    pub corrupted: bool,
}

fn floor_min(v: f64, margin: f64) -> f64 {
    let m = (v * margin).floor();
    if v > 0.0 {
        m.max(1.0)
    } else {
        v.floor()
    }
}

/// Picks the explicit modifiers worth searching: those the best build type
/// counts as effective, or every recognised explicit one when the value
/// engine produced no score.
pub fn build_checklist(
    item: &Item,
    value: &ItemValueResult,
    catalog: &ModCatalog,
    margin: f64,
) -> TradeChecklist {
    let margin = margin.clamp(0.1, 1.0);
    let effective_ids: Vec<&str> = value
        .per_mod
        .iter()
        .filter(|m| m.effective)
        .filter_map(|m| m.canonical_stat_id.as_deref())
        .collect();
    let use_effective_only = !effective_ids.is_empty();

    let mut mods = Vec::new();
    let mut unrecognized: Vec<String> = item
        .mods
        .iter()
        .filter(|m| {
            m.canonical_stat_id.is_none()
                && !matches!(m.kind, ModKind::Implicit | ModKind::Rune | ModKind::Enchant)
        })
        .map(|m| m.text.clone())
        .collect();
    for m in item.explicit_mods() {
        let Some(id) = m.canonical_stat_id.as_deref() else {
            continue; // already listed above
        };
        if use_effective_only && !effective_ids.contains(&id) {
            continue;
        }
        let Some(def) = catalog.get(id) else {
            unrecognized.push(m.text.clone());
            continue;
        };
        if m.values.is_empty() {
            continue;
        }
        let current = m.values.iter().sum::<f64>() / m.values.len() as f64;
        // A penalty roll (e.g. -10% resistance) is nothing to search for.
        if current <= 0.0 {
            continue;
        }
        mods.push(TradeMod {
            canonical_stat_id: id.to_string(),
            text_ko: def.templates.ko.first().cloned().unwrap_or_default(),
            text_en: def.templates.en.first().cloned().unwrap_or_default(),
            current,
            suggested_min: floor_min(current, margin),
            tier: m.tier,
        });
        if mods.len() == MAX_MODS {
            break;
        }
    }
    TradeChecklist {
        name: item.name.clone(),
        base_type: item.base_type.clone(),
        slot: item.slot.clone(),
        item_level: item.item_level,
        mods,
        unrecognized,
        corrupted: item.corrupted,
    }
}

fn num(v: f64) -> String {
    if (v - v.round()).abs() < 1e-9 {
        format!("{}", v as i64)
    } else {
        format!("{v:.1}")
    }
}

impl TradeChecklist {
    /// Plain text for the clipboard. Deliberately does not look like copied
    /// item text (no `Rarity:` line) so the overlay never mistakes it for one.
    pub fn to_text(&self) -> String {
        let mut t = String::from("[거래소 검색 조건 체크리스트]\n");
        t.push_str(&format!("베이스: {}\n", self.base_type));
        if let Some(n) = &self.name {
            if n != &self.base_type {
                t.push_str(&format!("이름(참고, 희귀는 이름으로 검색하지 않음): {n}\n"));
            }
        }
        if let Some(l) = self.item_level {
            t.push_str(&format!("아이템 레벨: {l} (참고)\n"));
        }
        t.push_str("리그: 직접 선택\n");
        if self.corrupted {
            t.push_str("타락 여부: 타락한 아이템 (거래소에서 타락 조건 확인)\n");
        }
        t.push_str("\n옵션 (최소값은 현재 값의 약 80%, 시장 상황에 맞게 직접 조정):\n");
        if self.mods.is_empty() {
            t.push_str("- (검색에 쓸 만큼 인식된 옵션이 없습니다)\n");
        }
        for m in &self.mods {
            let tier = m.tier.map_or(String::new(), |t| format!(", 티어 {t}"));
            let min = num(m.suggested_min);
            // "Adds # to #" has two numbers: ask for an average instead.
            let (ko, en) = if m.text_en.matches('#').count() > 1 {
                (
                    format!("{} (평균 {min} 이상)", m.text_ko.replace('#', "□")),
                    format!("{} (average {min}+)", m.text_en),
                )
            } else {
                (m.text_ko.replace('#', &min), m.text_en.replace('#', &min))
            };
            t.push_str(&format!(
                "- {ko} | {en}\n    최소 {min} (현재 {}{tier})\n",
                num(m.current),
            ));
        }
        if !self.unrecognized.is_empty() {
            t.push_str("\n인식하지 못한 옵션 (직접 확인):\n");
            for u in &self.unrecognized {
                t.push_str(&format!("- {u}\n"));
            }
        }
        t.push_str("\n※ 시세 미확인. 이 목록은 검색 출발점이며 가격을 뜻하지 않습니다.\n");
        t
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{parse_item, ItemValueEngine};

    fn checklist(text: &str) -> TradeChecklist {
        let item = parse_item(text).unwrap();
        let e = ItemValueEngine::default();
        build_checklist(&item, &e.assess(&item), &e.catalog, DEFAULT_MARGIN)
    }

    const RING: &str = "Item Class: Rings\nRarity: Rare\nDoom Loop\nRuby Ring\n--------\nItem Level: 75\n--------\n+24% to Fire Resistance (implicit)\n--------\n+70 to maximum Life\n+25% to Fire Resistance\n+20% to Cold Resistance\n";

    #[test]
    fn suggests_eighty_percent_floor_and_skips_implicit() {
        let c = checklist(RING);
        assert_eq!(c.base_type, "Ruby Ring");
        let life = c
            .mods
            .iter()
            .find(|m| m.canonical_stat_id == "maximum_life")
            .unwrap();
        assert_eq!((life.current, life.suggested_min), (70.0, 56.0));
        let fire = c
            .mods
            .iter()
            .find(|m| m.canonical_stat_id == "fire_resistance")
            .unwrap();
        assert_eq!(fire.current, 25.0, "implicit 24% must not be added in");
        assert_eq!(fire.suggested_min, 20.0);
    }

    #[test]
    fn text_has_both_languages_and_a_price_disclaimer() {
        let t = checklist(RING).to_text();
        assert!(
            t.contains("- 생명력 최대치 +56 | +56 to maximum Life\n"),
            "{t}"
        );
        assert!(
            t.contains("- 화염 저항 +20% | +20% to Fire Resistance\n"),
            "{t}"
        );
        assert!(t.contains("시세 미확인"));
        assert!(t.contains("리그: 직접 선택"));
    }

    #[test]
    fn checklist_text_is_not_mistaken_for_an_item() {
        assert!(parse_item(&checklist(RING).to_text()).is_err());
    }

    #[test]
    fn unrecognized_lines_are_listed_not_searched() {
        let text = RING.replace("+20% to Cold Resistance", "Gain 4 Mana per Enemy Killed");
        let c = checklist(&text);
        assert_eq!(c.unrecognized, ["Gain 4 Mana per Enemy Killed"]);
        assert!(c
            .mods
            .iter()
            .all(|m| m.canonical_stat_id != "cold_resistance"));
    }

    #[test]
    fn two_value_mods_use_the_average() {
        let text = "Item Class: Rings\nRarity: Rare\nX\nIron Ring\n--------\nItem Level: 70\n--------\nAdds 8 to 14 Physical Damage to Attacks\n+260 to Accuracy Rating\n+48 to maximum Life\n+18% to Lightning Resistance\n";
        let c = checklist(text);
        let p = c
            .mods
            .iter()
            .find(|m| m.canonical_stat_id == "added_physical_to_attacks");
        let p = p.expect("physical damage is searchable");
        assert_eq!((p.current, p.suggested_min), (11.0, 8.0));
        let t = c.to_text();
        assert!(
            t.contains("공격 시 물리 피해 □~□ 추가 (평균 8 이상)"),
            "{t}"
        );
    }

    #[test]
    fn no_score_still_lists_recognised_mods() {
        // Boots are unsupported by the value engine but still searchable.
        let text = "Item Class: Boots\nRarity: Rare\nGale Stride\nLeatherplate Boots\n--------\nItem Level: 72\n--------\n+60 to maximum Life\n+30% to Fire Resistance\n";
        let c = checklist(text);
        assert_eq!(c.mods.len(), 2);
    }

    #[test]
    fn negative_rolls_are_not_searched() {
        let text = RING.replace("+20% to Cold Resistance", "-10% to Cold Resistance");
        let c = checklist(&text);
        assert!(c
            .mods
            .iter()
            .all(|m| m.canonical_stat_id != "cold_resistance"));
    }

    #[test]
    fn margin_is_clamped_and_minimum_is_at_least_one() {
        assert_eq!(floor_min(1.0, 0.1), 1.0);
        assert_eq!(floor_min(10.0, 5.0f64.clamp(0.1, 1.0)), 10.0);
    }
}
