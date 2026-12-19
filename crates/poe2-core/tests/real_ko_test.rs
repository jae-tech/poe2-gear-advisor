//! Item text copied from the real Korean client (`fixtures/ko/real_*.txt`).
//! `real_extra_*` files are slots outside the ring/amulet verification scope.

use poe2_core::model::Locale;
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
        assert!(
            item.unknown_lines.is_empty(),
            "{name}: {:?}",
            item.unknown_lines
        );
        let unread: Vec<_> = item
            .mods
            .iter()
            .filter(|m| m.canonical_stat_id.is_none())
            .map(|m| &m.text)
            .collect();
        assert!(unread.is_empty(), "{name}: {unread:?}");
        if item.raw_text.contains('{') {
            assert!(item.mods.iter().any(|m| m.affix.is_some()), "{name}");
        }
    }
    assert!(seen > 0, "no real fixtures found");
}
