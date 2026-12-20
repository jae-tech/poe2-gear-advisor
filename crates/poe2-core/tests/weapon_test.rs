//! The equipped weapon against a new one, by damage per second.

use poe2_core::compare::{fits, slot_label_ko};
use poe2_core::{
    compare_all_slots, decide, parse_item, BuildProfile, ItemValueEngine, VerdictContext,
    VerdictKind,
};

const EQUIPPED: &str = include_str!("fixtures/ko/sample_crossbow_02.txt");
const BETTER: &str = include_str!("fixtures/ko/sample_crossbow_01.txt");
const STAFF: &str = include_str!("fixtures/ko/real_extra_staff_01.txt");

fn wearing(text: &str) -> BuildProfile {
    let mut p = BuildProfile::default();
    p.equipment
        .insert("weapon".into(), parse_item(text).unwrap());
    p
}

fn judge(p: &BuildProfile, text: &str) -> poe2_core::Verdict {
    let engine = ItemValueEngine::default();
    let item = parse_item(text).unwrap();
    let comparisons = compare_all_slots(p, &item, &engine.catalog);
    decide(
        &item,
        &engine.assess(&item),
        &VerdictContext {
            profile_archetype: None,
            comparisons: &comparisons,
        },
    )
}

#[test]
fn weapons_of_any_kind_go_in_the_weapon_slot() {
    assert!(fits("weapon", "crossbow") && fits("weapon", "staff"));
    assert!(!fits("weapon", "ring") && fits("ring2", "ring"));
    assert_eq!(slot_label_ko("weapon"), "무기");
}

#[test]
fn more_damage_per_second_is_an_upgrade() {
    let v = judge(&wearing(EQUIPPED), BETTER);
    assert_eq!(v.kind, VerdictKind::Equip, "{:?}", v.reasons);
    assert!(v.reasons[0].contains("DPS"), "{:?}", v.reasons);
}

#[test]
fn less_damage_per_second_is_not() {
    let v = judge(&wearing(BETTER), EQUIPPED);
    assert!(
        !matches!(v.kind, VerdictKind::Equip | VerdictKind::EquipCaution),
        "{:?}",
        v.reasons
    );
}

#[test]
fn a_different_kind_of_weapon_is_not_compared() {
    let v = judge(&wearing(EQUIPPED), STAFF);
    assert!(
        !matches!(v.kind, VerdictKind::Equip | VerdictKind::EquipCaution),
        "{:?}",
        v.reasons
    );
}
