//! Every kind of rare gear gets a score.

use poe2_core::model::Confidence;
use poe2_core::{
    compare_all_slots, decide, parse_item, BuildProfile, ItemValueEngine, VerdictContext,
    VerdictKind,
};

const SAMPLES: [&str; 6] = [
    include_str!("fixtures/ko/sample_crossbow_01.txt"),
    include_str!("fixtures/ko/sample_crossbow_02.txt"),
    include_str!("fixtures/ko/real_extra_body_01.txt"),
    include_str!("fixtures/ko/real_extra_body_02.txt"),
    include_str!("fixtures/ko/real_extra_gloves_01.txt"),
    include_str!("fixtures/ko/real_extra_staff_01.txt"),
];

#[test]
fn real_weapons_and_armour_are_scored() {
    let engine = ItemValueEngine::default();
    for text in SAMPLES {
        let item = parse_item(text).unwrap();
        let r = engine.assess(&item);
        assert!(
            r.score.is_some(),
            "{}: {:?} {:?}",
            item.base_type,
            r.reasons,
            r.unknowns
        );
        assert_eq!(r.confidence, Confidence::Low, "{}", item.base_type);
    }
}

#[test]
fn a_crossbow_is_judged_by_its_damage() {
    let engine = ItemValueEngine::default();
    let strong = engine.assess(&parse_item(SAMPLES[0]).unwrap());
    let weak = SAMPLES[0]
        .replace("23-80", "5-12")
        .replace("1-9 (lightning)", "1-2 (lightning)");
    let weak = engine.assess(&parse_item(&weak).unwrap());
    assert!(
        strong.score.unwrap() > weak.score.unwrap() + 15.0,
        "{:?} {:?}",
        strong.score,
        weak.score
    );
    assert_eq!(strong.best_archetype.as_deref(), Some("attack_physical"));
}

#[test]
fn a_guess_never_tells_the_player_to_destroy_an_item() {
    let engine = ItemValueEngine::default();
    let weak = SAMPLES[1].replace("21-50", "1-3");
    let item = parse_item(&weak).unwrap();
    let v = decide(&item, &engine.assess(&item), &VerdictContext::default());
    assert_ne!(v.kind, VerdictKind::Salvage);
}

#[test]
fn a_weapon_is_not_an_upgrade_over_a_slot_nobody_can_register() {
    let item = parse_item(SAMPLES[0]).unwrap();
    let mut p = BuildProfile::default();
    p.weights.insert("dexterity".into(), 1.0);
    let catalog = ItemValueEngine::default().catalog;
    assert!(compare_all_slots(&p, &item, &catalog).is_empty());
}

#[test]
fn a_bow_quiver_is_fully_read() {
    let item = parse_item(include_str!("fixtures/ko/real_extra_quiver_01.txt")).unwrap();
    assert!(item.requires_bow);
    assert!(item.unknown_lines.is_empty(), "{:?}", item.unknown_lines);
    assert!(
        item.mods.iter().all(|m| m.canonical_stat_id.is_some()),
        "{:?}",
        item.mods
    );
    assert!(ItemValueEngine::default().assess(&item).score.is_some());
}
