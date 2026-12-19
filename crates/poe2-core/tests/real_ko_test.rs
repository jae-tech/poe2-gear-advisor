//! Item text copied from the real Korean client (`fixtures/ko/real_*.txt`).
//! `real_extra_*` files are slots outside the ring/amulet verification scope.

use poe2_core::model::{Locale, ModKind, Rarity};
use poe2_core::parse_item;

#[test]
fn real_ko_items_are_fully_read() {
    let base = format!("{}/tests/fixtures/ko", env!("CARGO_MANIFEST_DIR"));
    let mut seen = 0;
    for entry in std::fs::read_dir(base).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if !name.starts_with("real_") {
            continue;
        }
        seen += 1;
        let item = parse_item(&std::fs::read_to_string(&path).unwrap())
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(item.locale, Locale::Ko, "{name}");
        if !name.starts_with("real_extra_") {
            assert!(
                matches!(item.slot.as_deref(), Some("ring" | "amulet")),
                "{name}"
            );
        }
        assert!(item.item_level.is_some(), "{name}");
        // Unique flavour text is expected to stay in `unknown_lines`, and
        // unique-only effects have no catalog entry.
        let (flavour, uncatalogued) = match name.as_str() {
            "real_01.txt" => (2, 3),
            "real_04.txt" => (4, 1),
            "real_extra_staff_01.txt" => (0, 2),
            _ => (0, 0),
        };
        assert_eq!(
            item.unknown_lines.len(),
            flavour,
            "{name}: {:?}",
            item.unknown_lines
        );
        let unread: Vec<_> = item
            .mods
            .iter()
            .filter(|m| m.canonical_stat_id.is_none())
            .map(|m| &m.text)
            .collect();
        assert_eq!(unread.len(), uncatalogued, "{name}: {unread:?}");
        // Unique advanced headers carry no prefix/suffix.
        if item.raw_text.contains('{') && item.rarity != Rarity::Unique {
            assert!(item.mods.iter().any(|m| m.affix.is_some()), "{name}");
        }
    }
    assert!(seen > 0, "no real fixtures found");
}

#[test]
fn unique_ring_implicit_negative_and_fixed_effects() {
    let path = format!(
        "{}/tests/fixtures/ko/real_01.txt",
        env!("CARGO_MANIFEST_DIR")
    );
    let item = parse_item(&std::fs::read_to_string(path).unwrap()).unwrap();
    let read: Vec<_> = item
        .mods
        .iter()
        .filter_map(|m| Some((m.canonical_stat_id.as_deref()?, m.kind, m.values[0])))
        .collect();
    assert_eq!(
        read,
        [
            ("fire_resistance", ModKind::Implicit, 26.0),
            ("maximum_life", ModKind::Explicit, 52.0),
            ("fire_resistance", ModKind::Explicit, 30.0),
            ("cold_resistance", ModKind::Explicit, -10.0),
        ]
    );
    assert_eq!(item.mods[4].text, "출혈을 물리 피해 대신 화염 피해로 받음");
}

#[test]
fn rare_amulet_reads_mana_crit_damage_and_life_regen() {
    let path = format!(
        "{}/tests/fixtures/ko/real_02.txt",
        env!("CARGO_MANIFEST_DIR")
    );
    let item = parse_item(&std::fs::read_to_string(path).unwrap()).unwrap();
    let read: Vec<_> = item
        .mods
        .iter()
        .map(|m| (m.canonical_stat_id.as_deref(), m.values.clone()))
        .collect();
    assert_eq!(
        read,
        [
            (Some("dexterity"), vec![10.0]),
            (Some("maximum_mana"), vec![18.0]),
            (Some("spirit"), vec![30.0]),
            (Some("critical_damage_bonus"), vec![15.0]),
            (Some("life_regeneration"), vec![4.7]),
        ]
    );
}

#[test]
fn rare_ring_reads_increased_fire_damage() {
    let path = format!(
        "{}/tests/fixtures/ko/real_03.txt",
        env!("CARGO_MANIFEST_DIR")
    );
    let item = parse_item(&std::fs::read_to_string(path).unwrap()).unwrap();
    assert_eq!(
        item.mods[1].canonical_stat_id.as_deref(),
        Some("increased_fire_damage")
    );
    assert_eq!(item.mods[1].values, [12.0]);
}

#[test]
fn rare_ring_reads_life_leech_and_life_on_kill() {
    let path = format!(
        "{}/tests/fixtures/ko/real_05.txt",
        env!("CARGO_MANIFEST_DIR")
    );
    let item = parse_item(&std::fs::read_to_string(path).unwrap()).unwrap();
    let read: Vec<_> = item.mods[4..6]
        .iter()
        .map(|m| (m.canonical_stat_id.as_deref(), m.values.clone()))
        .collect();
    assert_eq!(
        read,
        [
            (Some("physical_attack_life_leech"), vec![6.87]),
            (Some("life_on_kill"), vec![8.0]),
        ]
    );
}

#[test]
fn energy_shield_body_armour_is_fully_read() {
    let path = format!(
        "{}/tests/fixtures/ko/real_extra_body_02.txt",
        env!("CARGO_MANIFEST_DIR")
    );
    let item = parse_item(&std::fs::read_to_string(path).unwrap()).unwrap();
    assert_eq!(item.requirements.int, Some(54));
    let ids: Vec<_> = item
        .mods
        .iter()
        .map(|m| m.canonical_stat_id.as_deref().unwrap_or("?"))
        .collect();
    assert_eq!(
        ids,
        [
            "maximum_energy_shield",
            "physical_thorns",
            "maximum_energy_shield",
            "increased_energy_shield",
            "life_regeneration",
            "cold_resistance",
            "lightning_resistance",
        ]
    );
}

#[test]
fn unmet_requirement_is_still_read() {
    let path = format!(
        "{}/tests/fixtures/ko/real_extra_staff_01.txt",
        env!("CARGO_MANIFEST_DIR")
    );
    let item = parse_item(&std::fs::read_to_string(path).unwrap()).unwrap();
    assert_eq!(item.requirements.level, Some(25));
    assert_eq!(item.requirements.int, Some(46));
}
