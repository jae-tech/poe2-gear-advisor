//! Fixture tests: copied item text → parsed item → value assessment.
//!
//! Korean fixtures use provisional labels and must be replaced with real
//! client text before their results are trusted.

use poe2_core::model::*;
use poe2_core::value::{Grade, SuggestedAction};
use poe2_core::{parse_item, ItemValueEngine};

fn fixture(path: &str) -> String {
    let full = format!("{}/tests/fixtures/{path}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&full).unwrap_or_else(|e| panic!("{full}: {e}"))
}

fn parse(path: &str) -> Item {
    parse_item(&fixture(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn ids(item: &Item, kind: ModKind) -> Vec<&str> {
    item.mods
        .iter()
        .filter(|m| m.kind == kind)
        .filter_map(|m| m.canonical_stat_id.as_deref())
        .collect()
}

#[test]
fn every_fixture_parses_and_keeps_raw_text() {
    for dir in ["en", "ko"] {
        let base = format!("{}/tests/fixtures/{dir}", env!("CARGO_MANIFEST_DIR"));
        for entry in std::fs::read_dir(base).unwrap() {
            let path = entry.unwrap().path();
            let text = std::fs::read_to_string(&path).unwrap();
            let item = parse_item(&text).unwrap_or_else(|e| panic!("{path:?}: {e}"));
            assert_eq!(item.raw_text, text);
            assert!(!item.base_type.is_empty());
        }
    }
}

#[test]
fn rare_ring_header_and_meta() {
    let item = parse("en/ring_life_res_rare.txt");
    assert_eq!(item.locale, Locale::En);
    assert_eq!(item.rarity, Rarity::Rare);
    assert_eq!(item.name.as_deref(), Some("Doom Loop"));
    assert_eq!(item.base_type, "Ruby Ring");
    assert_eq!(item.slot.as_deref(), Some("ring"));
    assert_eq!(item.item_level, Some(75));
    assert_eq!(item.requirements.level, Some(40));
    assert_eq!(ids(&item, ModKind::Implicit), ["fire_resistance"]);
    assert_eq!(
        ids(&item, ModKind::Explicit),
        ["maximum_life", "fire_resistance", "cold_resistance"]
    );
    let life = &item.mods[1];
    assert_eq!(life.values, [70.0]);
    assert_eq!(life.parse_confidence, Confidence::High);
}

#[test]
fn korean_ring_matches_english_ids() {
    let en = parse("en/ring_life_res_rare.txt");
    let ko = parse("ko/ring_life_res_rare.txt");
    assert_eq!(ko.locale, Locale::Ko);
    assert_eq!(ko.slot.as_deref(), Some("ring"));
    assert_eq!(ko.requirements.level, Some(40));
    assert_eq!(ids(&ko, ModKind::Explicit), ids(&en, ModKind::Explicit));
    assert_eq!(ids(&ko, ModKind::Implicit), ids(&en, ModKind::Implicit));
}

#[test]
fn advanced_copy_reads_tier_affix_and_range() {
    let item = parse("en/ring_advanced_copy.txt");
    let life = item
        .mods
        .iter()
        .find(|m| m.canonical_stat_id.as_deref() == Some("maximum_life"))
        .unwrap();
    assert_eq!(life.values, [84.0]);
    assert_eq!(life.tier, Some(3));
    assert_eq!(life.affix, Some(AffixType::Prefix));
    assert_eq!(life.affix_name.as_deref(), Some("Virile"));
    assert_eq!(
        life.roll_range,
        Some(RollRange {
            min: 80.0,
            max: 89.0
        })
    );
    assert_eq!(life.text, "+84 to maximum Life");
    let implicit = &item.mods[0];
    assert_eq!(implicit.kind, ModKind::Implicit);
    assert_eq!(implicit.tier, None);
    assert_eq!(item.explicit_mods().count(), 4);
}

#[test]
fn requirements_with_attributes_and_properties() {
    let item = parse("en/boots_unsupported.txt");
    assert_eq!(item.requirements.level, Some(45));
    assert_eq!(item.requirements.str, Some(30));
    assert_eq!(item.requirements.dex, Some(30));
    assert_eq!(item.properties.len(), 2);
    assert_eq!(item.properties[0].name, "Armour");
    let ko = parse("ko/amulet_spirit.txt");
    assert_eq!(ko.requirements.int, Some(60));
}

#[test]
fn unknown_mods_are_kept_not_dropped() {
    let item = parse("en/ring_unknown_mods.txt");
    let unknown: Vec<_> = item
        .mods
        .iter()
        .filter(|m| m.canonical_stat_id.is_none())
        .collect();
    assert_eq!(unknown.len(), 3);
    assert!(unknown.iter().all(|m| m.kind == ModKind::Unknown));
    assert!(unknown
        .iter()
        .all(|m| m.parse_confidence == Confidence::Low));
    assert_eq!(unknown[2].values, [6.5]);
}

#[test]
fn state_flags_quality_and_note() {
    let item = parse("en/ring_corrupted_quality_note.txt");
    assert!(item.corrupted);
    assert_eq!(item.quality, Some(10));
    assert_eq!(item.unknown_lines, ["Note: ~price 5 exalted"]);
    assert!(!parse("en/ring_unidentified.txt").identified);
}

#[test]
fn unique_flavour_text_goes_to_unknown_lines() {
    let item = parse("en/unique_ring_flavour.txt");
    assert_eq!(item.name.as_deref(), Some("Blackheart"));
    assert_eq!(item.unknown_lines, ["Fear is the heart of darkness."]);
}

#[test]
fn crlf_input_is_normalised() {
    let text = fixture("en/ring_life_res_rare.txt").replace('\n', "\r\n");
    let item = parse_item(&text).unwrap();
    assert_eq!(item.explicit_mods().count(), 3);
}

// ---- Item Value Engine ----

fn assess(path: &str) -> poe2_core::ItemValueResult {
    ItemValueEngine::default().assess(&parse(path))
}

#[test]
fn life_res_ring_is_rated_for_survival_builds() {
    let r = assess("en/ring_life_res_rare.txt");
    assert_eq!(r.best_archetype.as_deref(), Some("life_resist"));
    assert!(r.score.is_some());
    assert_eq!(r.effective_mod_count, Some(3));
    assert!(!r.synergies.is_empty());
    assert_eq!(r.market_note, "시세 미확인");
    // Heuristic rules cap confidence.
    assert_eq!(r.confidence, Confidence::Medium);
}

#[test]
fn korean_ring_gets_same_assessment_as_english() {
    let en = assess("en/ring_life_res_rare.txt");
    let ko = assess("ko/ring_life_res_rare.txt");
    assert_eq!(en.best_archetype, ko.best_archetype);
    assert_eq!(en.score, ko.score);
}

#[test]
fn advanced_copy_ring_is_survival_and_worth_review() {
    let r = assess("en/ring_advanced_copy.txt");
    assert_eq!(r.best_archetype.as_deref(), Some("life_resist"));
    assert_eq!(r.suggested_action, SuggestedAction::SellOrKeepReview);
    assert!(r.per_mod.iter().any(|m| m.tier == Some(3)));
}

#[test]
fn physical_attack_ring() {
    let r = assess("en/ring_attack_phys.txt");
    assert_eq!(r.best_archetype.as_deref(), Some("attack_physical"));
    assert!(matches!(r.grade, Some(Grade::A | Grade::B)));
}

#[test]
fn caster_amulet() {
    let r = assess("en/amulet_caster.txt");
    assert_eq!(r.best_archetype.as_deref(), Some("caster"));
    assert!(r.conflicts.is_empty());
}

#[test]
fn spirit_amulet_korean() {
    let r = assess("ko/amulet_spirit.txt");
    assert_eq!(r.best_archetype.as_deref(), Some("minion_spirit"));
}

#[test]
fn low_value_ring_is_never_scored_high() {
    let r = assess("en/ring_low_value.txt");
    assert!(matches!(r.grade, Some(Grade::C | Grade::D)));
    assert_ne!(r.suggested_action, SuggestedAction::SellOrKeepReview);
}

#[test]
fn too_many_unknowns_withholds_score() {
    let r = assess("en/ring_unknown_mods.txt");
    assert_eq!(r.score, None);
    assert_eq!(r.grade, None);
    assert_eq!(r.suggested_action, SuggestedAction::Hold);
    assert_eq!(r.confidence, Confidence::Low);
    assert_eq!(r.unknowns.len(), 3);
}

#[test]
fn blocked_cases_hold_without_score() {
    for path in [
        "en/ring_unidentified.txt",
        "en/boots_unsupported.txt",
        "en/ring_magic.txt",
        "en/unique_ring_flavour.txt",
    ] {
        let r = assess(path);
        assert_eq!(r.score, None, "{path}");
        assert_eq!(r.suggested_action, SuggestedAction::Hold, "{path}");
        assert!(!r.reasons.is_empty(), "{path}");
    }
}

#[test]
fn engine_never_suggests_vendor_with_unknowns() {
    let mut item = parse("en/ring_low_value.txt");
    item.unknown_lines.push("mystery line".into());
    let r = ItemValueEngine::default().assess(&item);
    assert_ne!(r.suggested_action, SuggestedAction::VendorCandidate);
}

#[test]
fn rule_set_is_well_formed() {
    let e = ItemValueEngine::default();
    let c = &e.rules.components;
    assert!((c.quality + c.effective + c.synergy + c.base - 1.0).abs() < 1e-9);
    for a in &e.rules.archetypes {
        for id in a.mod_weights.keys() {
            assert!(e.catalog.get(id).is_some(), "{} uses unknown id {id}", a.id);
        }
    }
    for r in e.rules.synergy_rules.iter().chain(&e.rules.conflict_rules) {
        assert!(
            !r.all_of.is_empty() || r.min_count > 0,
            "rule {} would always apply",
            r.id
        );
        for id in r.all_of.iter().chain(&r.any_of) {
            assert!(
                e.catalog.get(id).is_some(),
                "rule {} uses unknown id {id}",
                r.id
            );
        }
    }
}
