//! Build Fit Engine tests, using the plan's example ring swap
//! (life +45 / fire +20 → life +70 / fire +12 / cold +18).

use poe2_core::compare::{compare_item, slot_group, BuildProfile};
use poe2_core::{parse_item, Item, ModCatalog};

fn ring(life: u32, fire: u32, cold: Option<u32>) -> Item {
    let mut t = format!(
        "Item Class: Rings\nRarity: Rare\nTest Loop\nRuby Ring\n--------\nItem Level: 70\n--------\n+{life} to maximum Life\n+{fire}% to Fire Resistance\n"
    );
    if let Some(c) = cold {
        t.push_str(&format!("+{c}% to Cold Resistance\n"));
    }
    parse_item(&t).unwrap()
}

fn profile(fire_target: f64) -> BuildProfile {
    let mut p = BuildProfile {
        id: "b1".into(),
        name: "test".into(),
        ..Default::default()
    };
    p.weights.insert("maximum_life".into(), 1.0);
    p.weights.insert("fire_resistance".into(), 1.0);
    p.weights.insert("cold_resistance".into(), 1.0);
    p.thresholds.insert("fire_resistance".into(), fire_target);
    p.equipment.insert("ring1".into(), ring(45, 20, None));
    p
}

fn delta(r: &poe2_core::ComparisonResult, id: &str) -> f64 {
    r.raw_delta
        .iter()
        .find(|d| d.canonical_stat_id == id)
        .map(|d| d.delta)
        .unwrap_or(0.0)
}

#[test]
fn plan_example_deltas() {
    let r = compare_item(
        &profile(0.0),
        "ring1",
        &ring(70, 12, Some(18)),
        &ModCatalog::bundled(),
    );
    assert!(r.compatible);
    assert_eq!(delta(&r, "maximum_life"), 25.0);
    assert_eq!(delta(&r, "fire_resistance"), -8.0);
    assert_eq!(delta(&r, "cold_resistance"), 18.0);
}

#[test]
fn warns_when_fire_target_is_missed() {
    let r = compare_item(
        &profile(20.0),
        "ring1",
        &ring(70, 12, Some(18)),
        &ModCatalog::bundled(),
    );
    assert_eq!(r.target_warnings.len(), 1);
    let w = &r.target_warnings[0];
    assert_eq!((w.total_before, w.total_after), (20.0, 12.0));
}

#[test]
fn no_warning_when_target_still_met() {
    let r = compare_item(
        &profile(10.0),
        "ring1",
        &ring(70, 12, Some(18)),
        &ModCatalog::bundled(),
    );
    assert!(r.target_warnings.is_empty());
}

#[test]
fn weighted_score_prefers_better_ring() {
    let c = ModCatalog::bundled();
    let up = compare_item(&profile(0.0), "ring1", &ring(70, 30, Some(18)), &c);
    assert!(up.score.unwrap() > 0.0);
    let down = compare_item(&profile(0.0), "ring1", &ring(20, 5, None), &c);
    assert!(down.score.unwrap() < 0.0);
}

#[test]
fn wrong_slot_is_incompatible() {
    let amulet = parse_item(
        "Item Class: Amulets\nRarity: Rare\nX\nLapis Amulet\n--------\nItem Level: 70\n--------\n+30 to maximum Life\n",
    )
    .unwrap();
    let r = compare_item(&profile(0.0), "ring1", &amulet, &ModCatalog::bundled());
    assert!(!r.compatible);
    assert!(r.raw_delta.is_empty());
    assert_eq!(r.score, None);
}

#[test]
fn empty_slot_compares_to_nothing() {
    let r = compare_item(
        &profile(0.0),
        "ring2",
        &ring(70, 12, None),
        &ModCatalog::bundled(),
    );
    assert!(r.compatible);
    assert_eq!(delta(&r, "maximum_life"), 70.0);
    assert!(r.reasons.iter().any(|x| x.contains("등록된 장비가 없어")));
}

#[test]
fn unsupported_mods_are_reported_not_scored() {
    let item = parse_item(
        "Item Class: Rings\nRarity: Rare\nX\nRuby Ring\n--------\nItem Level: 70\n--------\n+30 to maximum Life\nGain 4 Life per Enemy Killed\n",
    )
    .unwrap();
    let r = compare_item(&profile(0.0), "ring1", &item, &ModCatalog::bundled());
    assert!(r.unsupported.iter().any(|l| l.contains("Gain 4 Life")));
}

#[test]
fn no_weights_means_no_score() {
    let mut p = profile(0.0);
    p.weights.clear();
    let r = compare_item(&p, "ring1", &ring(70, 12, None), &ModCatalog::bundled());
    assert_eq!(r.score, None);
}

#[test]
fn slot_group_strips_index() {
    assert_eq!(slot_group("ring2"), "ring");
    assert_eq!(slot_group("amulet"), "amulet");
}
