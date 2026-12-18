//! Property tests: the parser must never panic and never drop a line.
use poe2_core::{parse_item, ItemValueEngine};
use proptest::prelude::*;

const BASE: &str = "Item Class: Rings\nRarity: Rare\nTest Loop\nRuby Ring\n--------\nItem Level: 70\n--------\n+50 to maximum Life\n";

proptest! {
    #[test]
    fn parser_never_panics(s in "\\PC{0,400}") {
        let _ = parse_item(&s);
    }

    #[test]
    fn parser_never_panics_on_item_like_text(lines in prop::collection::vec("[ -~가-힣]{0,40}", 0..12)) {
        let text = format!("{BASE}{}", lines.join("\n"));
        let _ = parse_item(&text);
    }

    /// Any extra line in a modifier section ends up as a modifier, a
    /// property or an unknown line.
    #[test]
    fn extra_lines_are_kept(line in "[A-Za-z][A-Za-z0-9 %+]{0,30}[A-Za-z0-9%]") {
        let text = format!("{BASE}{line}\n");
        let item = parse_item(&text).unwrap();
        let kept = item.mods.iter().any(|m| m.text == line)
            || item.unknown_lines.iter().any(|l| l == &line)
            || item.properties.iter().any(|p| format!("{}: {}", p.name, p.value) == line);
        prop_assert!(kept, "line lost: {line:?}");
    }

    #[test]
    fn score_is_bounded(life in 1u32..200, res in 1u32..60, extra in 0usize..3) {
        let mut text = format!("{BASE}+{res}% to Fire Resistance\n").replace("+50", &format!("+{life}"));
        for _ in 0..extra { text.push_str("+10% to Cold Resistance\n"); }
        let r = ItemValueEngine::default().assess(&parse_item(&text).unwrap());
        if let Some(s) = r.score { prop_assert!((0.0..=100.0).contains(&s)); }
    }
}
