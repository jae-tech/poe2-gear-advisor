use poe2_core::compare::{compare_all_slots, BuildProfile};
use poe2_core::verdict::{decide, SalvageMethod, VerdictContext, VerdictKind};
use poe2_core::{parse_item, Item, ItemValueEngine, ModCatalog};

fn fixture(path: &str) -> Item {
    let full = format!("{}/tests/fixtures/{path}", env!("CARGO_MANIFEST_DIR"));
    parse_item(&std::fs::read_to_string(full).unwrap()).unwrap()
}

fn verdict_for(item: &Item, profile: Option<&BuildProfile>) -> poe2_core::Verdict {
    let engine = ItemValueEngine::default();
    let value = engine.assess(item);
    let comparisons = profile
        .map(|p| compare_all_slots(p, item, &ModCatalog::bundled()))
        .unwrap_or_default();
    decide(
        item,
        &value,
        &VerdictContext {
            profile_archetype: profile.and_then(|p| p.archetype.as_deref()),
            comparisons: &comparisons,
        },
    )
}

fn profile_with(equipped: Item, archetype: Option<&str>) -> BuildProfile {
    let mut p = BuildProfile {
        id: "b".into(),
        name: "t".into(),
        archetype: archetype.map(str::to_string),
        ..Default::default()
    };
    for (k, w) in [
        ("maximum_life", 1.0),
        ("fire_resistance", 1.0),
        ("cold_resistance", 1.0),
        ("lightning_resistance", 1.0),
    ] {
        p.weights.insert(k.into(), w);
    }
    p.equipment.insert("ring1".into(), equipped.clone());
    p.equipment.insert("ring2".into(), equipped);
    p
}

#[test]
fn upgrade_over_weak_ring_is_equip() {
    let p = profile_with(fixture("en/ring_low_value.txt"), Some("life_resist"));
    let v = verdict_for(&fixture("en/ring_life_res_rare.txt"), Some(&p));
    assert_eq!(v.kind, VerdictKind::Equip);
    assert!(v.slot.as_deref().is_some_and(|s| s.starts_with("ring")));
}

#[test]
fn upgrade_that_breaks_a_target_is_caution() {
    // Both rings give 49 fire resistance (98 total). The candidate adds a lot
    // of lightning resistance but only 38 fire, so the total drops to 87.
    let mut p = profile_with(fixture("en/ring_life_res_rare.txt"), Some("life_resist"));
    p.thresholds.insert("fire_resistance".into(), 95.0);
    let v = verdict_for(&fixture("en/ring_advanced_copy.txt"), Some(&p));
    assert_eq!(v.kind, VerdictKind::EquipCaution);
    assert!(v.reasons.iter().any(|r| r.contains("화염 저항")));
}

#[test]
fn good_ring_for_other_build_is_sell() {
    // Strong ring, but it is not an upgrade over an identical strong ring,
    // and the player builds casters.
    let strong = fixture("en/ring_attack_phys.txt");
    let p = profile_with(strong.clone(), Some("caster"));
    let v = verdict_for(&strong, Some(&p));
    assert_eq!(v.kind, VerdictKind::Sell);
    assert!(v.reasons.iter().any(|r| r.contains("시세 확인")));
}

#[test]
fn good_ring_for_my_build_is_kept() {
    let strong = fixture("en/ring_attack_phys.txt");
    let p = profile_with(strong.clone(), Some("attack_physical"));
    let v = verdict_for(&strong, Some(&p));
    assert_eq!(v.kind, VerdictKind::Keep);
}

#[test]
fn weak_ring_is_salvaged_via_disenchant() {
    let v = verdict_for(&fixture("en/ring_low_value.txt"), None);
    assert_eq!(v.kind, VerdictKind::Salvage);
    assert_eq!(v.salvage_method, Some(SalvageMethod::Disenchant));
}

#[test]
fn weak_ring_with_quality_uses_salvage_bench() {
    let mut item = fixture("en/ring_low_value.txt");
    item.quality = Some(12);
    let v = verdict_for(&item, None);
    assert_eq!(v.kind, VerdictKind::Salvage);
    assert_eq!(v.salvage_method, Some(SalvageMethod::SalvageBench));
}

#[test]
fn unscored_items_are_held() {
    for path in [
        "en/ring_unknown_mods.txt",
        "en/boots_unsupported.txt",
        "en/ring_magic.txt",
    ] {
        let v = verdict_for(&fixture(path), None);
        assert_eq!(v.kind, VerdictKind::Hold, "{path}");
    }
}

#[test]
fn no_profile_still_gives_value_based_verdict() {
    let v = verdict_for(&fixture("en/ring_attack_phys.txt"), None);
    assert_eq!(v.kind, VerdictKind::Sell);
    assert!(v.reasons.iter().any(|r| r.contains("비교 안 함")));
}

#[test]
fn salvage_is_withheld_when_unknown_lines_exist() {
    let mut item = fixture("en/ring_low_value.txt");
    item.unknown_lines.push("mystery".into());
    let v = verdict_for(&item, None);
    assert_eq!(v.kind, VerdictKind::Hold);
}

#[test]
fn stats_without_a_scoring_weight_block_salvage() {
    // Crit damage and life regeneration are read but no build rule scores them,
    // so a low score is not evidence that the amulet is worthless.
    let v = verdict_for(&fixture("ko/real_02.txt"), None);
    assert_eq!(v.kind, VerdictKind::Hold, "{:?}", v.reasons);
}

#[test]
fn losing_stats_the_comparison_cannot_score_lowers_equip_confidence() {
    // The equipped ring has leech, life on kill, regen and fire damage, none of
    // which have a reference value, so the score cannot see them being lost.
    let p = profile_with(fixture("ko/real_05.txt"), Some("life_resist"));
    let v = verdict_for(&fixture("en/ring_life_res_rare.txt"), Some(&p));
    assert_eq!(v.kind, VerdictKind::Equip, "{:?}", v.reasons);
    assert_eq!(v.confidence, poe2_core::model::Confidence::Low);
    assert!(
        v.reasons
            .iter()
            .any(|r| r.contains("처치한 적 하나당 생명력")),
        "{:?}",
        v.reasons
    );
}

#[test]
fn without_a_build_type_nothing_is_said_about_the_players_build() {
    let v = verdict_for(&fixture("en/ring_life_res_rare.txt"), None);
    assert!(
        v.reasons.iter().all(|r| !r.contains("빌드")),
        "{:?}",
        v.reasons
    );
}
