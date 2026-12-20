//! What the player reads: Korean names, one word per verdict, no internal ids.

use poe2_core::compare::slot_label_ko;
use poe2_core::model::Confidence;
use poe2_core::verdict::{apply_wear, Verdict, VerdictKind};
use poe2_core::wear::{WearCheck, WearStatus};
use poe2_core::{parse_item, ModCatalog};

fn verdict(kind: VerdictKind) -> Verdict {
    Verdict {
        kind,
        label_ko: "교체".into(),
        slot: Some("ring1".into()),
        salvage_method: None,
        confidence: Confidence::Medium,
        reasons: vec!["점수가 높습니다.".into()],
        version: "t".into(),
    }
}

fn blocked() -> WearCheck {
    WearCheck {
        status: WearStatus::Blocked,
        reasons: vec!["힘 40 필요 (현재 20)".into()],
    }
}

#[test]
fn slots_and_stats_have_korean_names() {
    assert_eq!(slot_label_ko("ring2"), "반지 2");
    assert_eq!(slot_label_ko("body"), "갑옷");
    let c = ModCatalog::bundled();
    assert_eq!(c.label_ko("maximum_life"), "생명력 최대치");
    assert_eq!(
        c.label_ko("physical_attack_life_leech"),
        "물리 공격 피해의 일부를 생명력으로 흡수"
    );
    assert_eq!(
        c.label_ko("added_fire_to_attacks"),
        "공격 시 화염 피해 추가"
    );
    for m in &c.mods {
        let label = c.label_ko(&m.canonical_stat_id);
        // A text-only line may carry a fixed number, which is part of its name.
        if poe2_core::catalog::ModDefinition::is_text_only(&m.canonical_stat_id) {
            assert!(!label.contains('#'), "{label}");
        } else {
            assert!(!label.contains(['#', '+', '~', '_']), "{label}");
        }
    }
}

#[test]
fn an_item_that_cannot_be_worn_is_kept_not_swapped() {
    let mut v = verdict(VerdictKind::Equip);
    apply_wear(&mut v, &blocked());
    assert_eq!((v.kind, v.label_ko.as_str()), (VerdictKind::Keep, "보관"));
    assert!(v.reasons[0].contains("착용 불가") && v.reasons[0].contains("힘 40"));
}

#[test]
fn wear_leaves_other_verdicts_alone() {
    let mut v = verdict(VerdictKind::Salvage);
    apply_wear(&mut v, &blocked());
    assert_eq!(v.kind, VerdictKind::Salvage);
}

#[test]
fn parse_errors_are_korean() {
    let e = parse_item("hello").unwrap_err().to_string();
    assert!(e.contains("Ctrl+C"), "{e}");
}
