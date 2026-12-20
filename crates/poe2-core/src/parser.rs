//! Parser for the text the game puts on the clipboard when the player copies
//! an item (Ctrl+C, or Ctrl+Alt+C for the advanced view).
//!
//! Steps: normalise line endings → split on `--------` → read the header →
//! classify every other line as meta, property, modifier or unknown → map
//! modifiers to catalog ids. Nothing is silently dropped: lines the parser
//! does not understand end up in `Item::unknown_lines` or as `ModKind::Unknown`.
//!
//! Korean labels are provisional until checked against real client text.

use thiserror::Error;

use crate::catalog::{take_number, ModCatalog};
use crate::model::*;

pub const PARSER_VERSION: &str = "parser-0.1.0";

const SEPARATOR: &str = "--------";

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ParseError {
    #[error("복사한 글이 비어 있습니다. 게임에서 아이템에 마우스를 올리고 Ctrl+C를 누르세요.")]
    Empty,
    #[error("아이템 글이 아닙니다. 게임에서 Ctrl+C로 복사한 글 전체를 붙여넣으세요.")]
    NotAnItem,
    #[error("아이템 종류 줄이 없습니다. 게임에서 Ctrl+C로 복사한 글 전체를 붙여넣으세요.")]
    MissingBaseType,
}

/// Parse copied item text with the bundled catalog.
pub fn parse_item(text: &str) -> Result<Item, ParseError> {
    parse_item_with(text, &ModCatalog::bundled())
}

pub fn parse_item_with(text: &str, catalog: &ModCatalog) -> Result<Item, ParseError> {
    let normalized = text.replace("\r\n", "\n").replace('\r', "\n");
    if normalized.trim().is_empty() {
        return Err(ParseError::Empty);
    }
    let locale = detect_locale(&normalized);
    let sections = split_sections(&normalized);

    let header = sections.first().ok_or(ParseError::NotAnItem)?;
    let mut item_class = None;
    let mut rarity = None;
    let mut names: Vec<String> = Vec::new();
    for line in header {
        if let Some(v) = strip_label(line, &["Item Class:", "아이템 종류:", "아이템 분류:"])
        {
            item_class = Some(v.to_string());
        } else if let Some(v) = strip_label(line, &["Rarity:", "아이템 희귀도:", "희귀도:"])
        {
            rarity = Some(parse_rarity(v));
        } else {
            names.push(line.to_string());
        }
    }
    let rarity = rarity.ok_or(ParseError::NotAnItem)?;
    let (name, base_type) = match (rarity, names.len()) {
        (_, 0) => return Err(ParseError::MissingBaseType),
        (Rarity::Rare | Rarity::Unique, n) if n >= 2 => (Some(names[0].clone()), names[1].clone()),
        (Rarity::Magic, _) => (Some(names[0].clone()), names[0].clone()),
        _ => (None, names[0].clone()),
    };

    let mut item = Item {
        locale,
        slot: item_class.as_deref().and_then(slot_from_class),
        item_class,
        rarity,
        name,
        base_type,
        item_level: None,
        quality: None,
        requirements: Requirements::default(),
        properties: Vec::new(),
        mods: Vec::new(),
        unknown_lines: Vec::new(),
        identified: true,
        corrupted: false,
        requires_bow: false,
        raw_text: text.to_string(),
        parser_version: PARSER_VERSION.to_string(),
    };

    for section in sections.iter().skip(1) {
        parse_section(section, &mut item, catalog);
    }
    Ok(item)
}

fn detect_locale(text: &str) -> Locale {
    let hangul = text.chars().any(|c| ('\u{AC00}'..='\u{D7A3}').contains(&c));
    if hangul {
        Locale::Ko
    } else {
        Locale::En
    }
}

fn split_sections(text: &str) -> Vec<Vec<&str>> {
    let mut sections = vec![Vec::new()];
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with(SEPARATOR) {
            sections.push(Vec::new());
        } else {
            sections.last_mut().expect("non-empty").push(line);
        }
    }
    sections.retain(|s| !s.is_empty());
    sections
}

fn strip_label<'a>(line: &'a str, labels: &[&str]) -> Option<&'a str> {
    labels
        .iter()
        .find_map(|l| line.strip_prefix(l))
        .map(str::trim)
}

fn parse_rarity(v: &str) -> Rarity {
    match v.trim() {
        "Normal" | "일반" => Rarity::Normal,
        "Magic" | "마법" => Rarity::Magic,
        "Rare" | "희귀" => Rarity::Rare,
        "Unique" | "고유" => Rarity::Unique,
        "Currency" | "화폐" => Rarity::Currency,
        "Gem" | "젬" => Rarity::Gem,
        _ => Rarity::Other,
    }
}

fn slot_from_class(class: &str) -> Option<String> {
    let slot = match class.trim() {
        "Rings" | "반지" => "ring",
        "Amulets" | "목걸이" => "amulet",
        "Belts" | "허리띠" => "belt",
        "Body Armours" | "갑옷" => "body",
        "Helmets" | "투구" => "helmet",
        "Gloves" | "장갑" => "gloves",
        "Boots" | "장화" => "boots",
        "Shields" | "방패" => "shield",
        "Quivers" | "화살통" => "quiver",
        "Sceptres" | "셉터" => "sceptre",
        "Bows" | "활" => "bow",
        "Crossbows" | "쇠뇌" => "crossbow",
        "One Hand Maces" | "한손 철퇴" => "mace1",
        "Two Hand Maces" | "양손 철퇴" => "mace2",
        "Quarterstaves" | "육척봉" => "quarterstaff",
        "Spears" | "창" => "spear",
        "Staves" | "지팡이" => "staff",
        "Wands" | "마법봉" => "wand",
        "Foci" | "집중구" => "focus",
        "Bucklers" | "버클러" | "거대 방패" | "타지" | "문양 방패" => "shield",
        _ => return None,
    };
    Some(slot.to_string())
}

/// Advanced-copy header waiting to be attached to the next modifier line.
#[derive(Default)]
struct PendingHeader {
    kind: Option<ModKind>,
    affix: Option<AffixType>,
    affix_name: Option<String>,
    tier: Option<u32>,
}

fn parse_section(lines: &[&str], item: &mut Item, catalog: &ModCatalog) {
    let mut pending: Option<PendingHeader> = None;
    let mut in_requirements_block = false;

    for &line in lines {
        if line.starts_with('{') {
            pending = Some(parse_advanced_header(line));
            continue;
        }
        if parse_meta(line, item, &mut in_requirements_block) {
            continue;
        }

        let header = pending.take();
        let (body, annotation) = split_annotation(line);
        let body = body.strip_suffix(UNSCALABLE_KO).unwrap_or(body);
        let (clean, roll_range) = strip_roll_ranges(body);

        if let Some(m) = catalog.match_line(&clean, item.locale) {
            item.mods.push(Mod {
                canonical_stat_id: Some(m.definition.canonical_stat_id.clone()),
                values: m.values,
                text: clean,
                tags: m.definition.tags.clone(),
                kind: resolve_kind(annotation, header.as_ref()),
                parse_confidence: Confidence::High,
                affix: header.as_ref().and_then(|h| h.affix),
                affix_name: header.as_ref().and_then(|h| h.affix_name.clone()),
                tier: header.as_ref().and_then(|h| h.tier),
                roll_range,
            });
            continue;
        }

        let looks_like_property = clean.contains(": ") && annotation.is_none() && header.is_none();
        if looks_like_property {
            let (k, v) = clean.split_once(": ").expect("checked contains");
            item.properties.push(Property {
                name: k.trim().to_string(),
                value: v.trim().to_string(),
            });
            continue;
        }

        let is_modifier_like =
            annotation.is_some() || header.is_some() || clean.chars().any(|c| c.is_ascii_digit());
        // A line under an advanced header is a modifier even without numbers.
        let is_flavour = header.is_none()
            && item.rarity == Rarity::Unique
            && !clean.chars().any(|c| c.is_ascii_digit());
        if is_modifier_like && !is_flavour {
            item.mods.push(Mod {
                canonical_stat_id: None,
                values: numbers_in(&clean),
                text: clean,
                tags: Vec::new(),
                kind: match resolve_kind(annotation, header.as_ref()) {
                    ModKind::Explicit if annotation.is_none() && header.is_none() => {
                        ModKind::Unknown
                    }
                    k => k,
                },
                parse_confidence: Confidence::Low,
                affix: header.as_ref().and_then(|h| h.affix),
                affix_name: header.as_ref().and_then(|h| h.affix_name.clone()),
                tier: header.as_ref().and_then(|h| h.tier),
                roll_range,
            });
        } else {
            item.unknown_lines.push(line.to_string());
        }
    }
}

/// Handles requirement, item level, quality and state lines. Returns true when
/// the line was consumed.
fn parse_meta(line: &str, item: &mut Item, in_req_block: &mut bool) -> bool {
    match line {
        "활 장착 시에만 장착할 수 있습니다." => {
            item.requires_bow = true;
            return true;
        }
        "Unidentified" | "미확인" => {
            item.identified = false;
            return true;
        }
        "Corrupted" | "타락" | "타락함" | "분열된 아이템" | "Fractured Item" => {
            item.corrupted |= line != "분열된 아이템" && line != "Fractured Item";
            return true;
        }
        "Requirements:" | "요구 사항:" | "요구사항:" => {
            *in_req_block = true;
            return true;
        }
        _ => {}
    }
    if let Some(v) = strip_label(line, &["Item Level:", "아이템 레벨:"]) {
        item.item_level = leading_u32(v);
        return true;
    }
    if let Some(v) = strip_label(line, &["Quality:", "퀄리티:", "품질:"]) {
        item.quality = leading_u32(v.trim_start_matches('+'));
        return true;
    }
    if let Some(v) = strip_label(
        line,
        &["Requires:", "Requires", "요구 사항:", "요구사항:", "요구:"],
    ) {
        parse_requirement_list(v, &mut item.requirements);
        return true;
    }
    if *in_req_block {
        if let Some((k, v)) = line.split_once(':') {
            if apply_requirement(
                k.trim(),
                v.trim(),
                v.contains("(unmet)"),
                &mut item.requirements,
            ) {
                return true;
            }
        }
    }
    if strip_label(line, &["Note:", "메모:"]).is_some() {
        item.unknown_lines.push(line.to_string());
        return true;
    }
    false
}

/// "Level 40, 50 Str, 30 Dex" or "레벨 40, 힘 50".
fn parse_requirement_list(v: &str, req: &mut Requirements) {
    for part in v.split(',') {
        // The client marks a requirement the character does not meet yet.
        let unmet = part.contains("(unmet)");
        let tokens: Vec<&str> = part
            .split_whitespace()
            .filter(|t| *t != "(unmet)")
            .collect();
        if let [a, b] = tokens.as_slice() {
            let (key, value) = match leading_u32(a) {
                Some(n) => (*b, n.to_string()),
                None => (*a, b.to_string()),
            };
            apply_requirement(key, &value, unmet, req);
        }
    }
}

fn apply_requirement(key: &str, value: &str, unmet: bool, req: &mut Requirements) -> bool {
    let n = leading_u32(value);
    let (name, slot) = match key {
        "Level" | "레벨" => ("level", &mut req.level),
        "Str" | "Strength" | "힘" => ("str", &mut req.str),
        "Dex" | "Dexterity" | "민첩" => ("dex", &mut req.dex),
        "Int" | "Intelligence" | "지능" => ("int", &mut req.int),
        _ => return false,
    };
    *slot = n;
    if unmet {
        req.unmet.push(name.to_string());
    }
    true
}

fn leading_u32(s: &str) -> Option<u32> {
    let digits: String = s
        .trim()
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .collect();
    digits.parse().ok()
}

fn parse_advanced_header(line: &str) -> PendingHeader {
    let mut h = PendingHeader::default();
    let lower = line.to_lowercase();
    if lower.contains("prefix") || line.contains("접두") {
        h.affix = Some(AffixType::Prefix);
        h.kind = Some(ModKind::Explicit);
    } else if lower.contains("suffix") || line.contains("접미") {
        h.affix = Some(AffixType::Suffix);
        h.kind = Some(ModKind::Explicit);
    } else if lower.contains("implicit") || line.contains("내재") || line.contains("고정") {
        h.kind = Some(ModKind::Implicit);
    } else if lower.contains("rune") || line.contains("룬") {
        h.kind = Some(ModKind::Rune);
    }
    if let Some(start) = line.find('"') {
        if let Some(len) = line[start + 1..].find('"') {
            h.affix_name = Some(line[start + 1..start + 1 + len].to_string());
        }
    }
    for marker in ["Tier:", "등급:", "티어:"] {
        if let Some(pos) = line.find(marker) {
            h.tier = leading_u32(&line[pos + marker.len()..]);
        }
    }
    h
}

/// Note the Korean client appends to fixed unique effects in advanced copy.
const UNSCALABLE_KO: &str = " — 변경이 불가능한 값";

const ANNOTATIONS: &[(&str, ModKind)] = &[
    ("(implicit)", ModKind::Implicit),
    ("(rune)", ModKind::Rune),
    ("(enchant)", ModKind::Enchant),
    ("(crafted)", ModKind::Crafted),
    ("(desecrated)", ModKind::Desecrated),
    ("(fractured)", ModKind::Fractured),
    // Korean annotations: provisional.
    ("(내재)", ModKind::Implicit),
    ("(룬)", ModKind::Rune),
    ("(인챈트)", ModKind::Enchant),
    ("(제작)", ModKind::Crafted),
    ("(모독)", ModKind::Desecrated),
    ("(분열)", ModKind::Fractured),
];

fn split_annotation(line: &str) -> (&str, Option<ModKind>) {
    for (suffix, kind) in ANNOTATIONS {
        if let Some(body) = line.strip_suffix(suffix) {
            return (body.trim_end(), Some(*kind));
        }
    }
    (line, None)
}

fn resolve_kind(annotation: Option<ModKind>, header: Option<&PendingHeader>) -> ModKind {
    annotation
        .or_else(|| header.and_then(|h| h.kind))
        .unwrap_or(ModKind::Explicit)
}

/// Removes advanced-copy roll ranges such as `+70(60-79) to maximum Life`,
/// returning the plain line and the first range found.
fn strip_roll_ranges(line: &str) -> (String, Option<RollRange>) {
    let mut out = String::with_capacity(line.len());
    let mut first: Option<RollRange> = None;
    let mut rest = line;
    while let Some(open) = rest.find('(') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        if let Some(range) = parse_range(after) {
            if first.is_none() {
                first = Some(range.0);
            }
            rest = range.1;
        } else {
            out.push('(');
            rest = after;
        }
    }
    out.push_str(rest);
    (out, first)
}

/// Parses `a-b)` (returns the range and what follows the `)`).
fn parse_range(s: &str) -> Option<(RollRange, &str)> {
    let (min, rest) = take_number(s)?;
    let rest = rest.strip_prefix('-').or_else(|| rest.strip_prefix('~'))?;
    let (max, rest) = take_number(rest)?;
    let rest = rest.strip_prefix(')')?;
    Some((RollRange { min, max }, rest))
}

fn numbers_in(s: &str) -> Vec<f64> {
    let mut values = Vec::new();
    let mut rest = s;
    while !rest.is_empty() {
        if let Some((v, r)) = take_number(rest) {
            values.push(v);
            rest = r;
        } else {
            let mut chars = rest.chars();
            chars.next();
            rest = chars.as_str();
        }
    }
    values
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_roll_range() {
        let (clean, range) = strip_roll_ranges("+70(60-79) to maximum Life");
        assert_eq!(clean, "+70 to maximum Life");
        assert_eq!(
            range,
            Some(RollRange {
                min: 60.0,
                max: 79.0
            })
        );
    }

    #[test]
    fn keeps_non_range_parentheses() {
        let (clean, range) = strip_roll_ranges("Something (special) here");
        assert_eq!(clean, "Something (special) here");
        assert_eq!(range, None);
    }

    #[test]
    fn advanced_header() {
        let h = parse_advanced_header(r#"{ Prefix Modifier "Virile" (Tier: 4) — Life }"#);
        assert_eq!(h.affix, Some(AffixType::Prefix));
        assert_eq!(h.affix_name.as_deref(), Some("Virile"));
        assert_eq!(h.tier, Some(4));
    }

    #[test]
    fn empty_and_non_item() {
        assert_eq!(parse_item("  \n"), Err(ParseError::Empty));
        assert_eq!(parse_item("hello world"), Err(ParseError::NotAnItem));
    }
}
