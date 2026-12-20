//! Modifier catalog: maps localized modifier lines to canonical stat ids.
//!
//! Templates use `#` for a number, e.g. `+#% to Fire Resistance`. The bundled
//! catalog is a hand-curated starter set (rings and amulets first). Numbers in
//! it are heuristics, not game tier data; see `source_ref` on each entry.

use serde::{Deserialize, Serialize};

use crate::model::Locale;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocaleTemplates {
    #[serde(default)]
    pub en: Vec<String>,
    #[serde(default)]
    pub ko: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Polarity {
    /// Higher value is better.
    Positive,
    /// Lower value is better (e.g. reduced requirements is positive, but
    /// "increased requirements" is negative).
    Negative,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModDefinition {
    pub canonical_stat_id: String,
    pub templates: LocaleTemplates,
    /// Slot groups this modifier is evaluated for (`ring`, `amulet`, ...).
    pub applicable_slots: Vec<String>,
    pub tags: Vec<String>,
    pub polarity: Polarity,
    /// Heuristic "very good" value used to estimate roll quality when the
    /// item text carries no roll range. Not a verified tier maximum.
    pub reference_max: Option<f64>,
    /// Overrides `reference_max` where a slot rolls much bigger numbers.
    #[serde(default)]
    pub reference_by_slot: std::collections::BTreeMap<String, f64>,
    pub source_ref: String,
}

const TEXT_ONLY: &str = "text:";

impl ModDefinition {
    /// The line is read and can be compared, but no score rule covers it.
    pub fn is_text_only(id: &str) -> bool {
        id.starts_with(TEXT_ONLY)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModCatalog {
    pub version: String,
    pub game_version: String,
    pub provisional_ko: bool,
    pub mods: Vec<ModDefinition>,
}

#[derive(Debug, Clone)]
pub struct CatalogMatch<'a> {
    pub definition: &'a ModDefinition,
    pub values: Vec<f64>,
}

impl ModCatalog {
    /// The starter catalog bundled with the crate, followed by the option lines
    /// that are only recognised (see [`ModDefinition::is_text_only`]).
    pub fn bundled() -> Self {
        let mut catalog: Self = serde_json::from_str(include_str!("../data/mod_catalog.json"))
            .expect("bundled mod catalog must be valid JSON");
        let lines: Vec<String> = serde_json::from_str(include_str!("../data/mod_lines_ko.json"))
            .expect("bundled option lines must be valid JSON");
        catalog
            .mods
            .extend(lines.into_iter().map(|line| ModDefinition {
                canonical_stat_id: format!("{TEXT_ONLY}{line}"),
                templates: LocaleTemplates {
                    en: Vec::new(),
                    ko: vec![line],
                },
                applicable_slots: Vec::new(),
                tags: Vec::new(),
                polarity: Polarity::Positive,
                reference_max: None,
                reference_by_slot: Default::default(),
                source_ref: "text only".to_string(),
            }));
        catalog
    }

    pub fn get(&self, id: &str) -> Option<&ModDefinition> {
        self.mods.iter().find(|m| m.canonical_stat_id == id)
    }

    /// The stat's Korean name without the number placeholders.
    pub fn label_ko(&self, id: &str) -> String {
        let Some(template) = self.get(id).and_then(|m| m.templates.ko.first()) else {
            return "알 수 없는 옵션".to_string();
        };
        let mut s = template.replace("#%를", "일부를");
        for mark in ["+#%", "#~#", "#%", "+#개", "#개", "+#", "#"] {
            s = s.replace(mark, "");
        }
        s.split_whitespace().collect::<Vec<_>>().join(" ")
    }

    /// Finds the first template that matches `line` exactly. Tries the given
    /// locale first, then the other one, because players sometimes paste
    /// English text into a Korean client setup.
    pub fn match_line(&self, line: &str, locale: Locale) -> Option<CatalogMatch<'_>> {
        let order = match locale {
            Locale::En => [Locale::En, Locale::Ko],
            Locale::Ko => [Locale::Ko, Locale::En],
        };
        for loc in order {
            for def in &self.mods {
                let templates = match loc {
                    Locale::En => &def.templates.en,
                    Locale::Ko => &def.templates.ko,
                };
                for t in templates {
                    if let Some(values) = match_template(t, line) {
                        return Some(CatalogMatch {
                            definition: def,
                            values,
                        });
                    }
                }
            }
        }
        None
    }
}

/// Matches `line` against a template with `#` number placeholders.
/// Returns the captured numbers, or `None` if the line does not fit.
pub fn match_template(template: &str, line: &str) -> Option<Vec<f64>> {
    let parts: Vec<&str> = template.split('#').collect();
    let mut rest = line.trim();
    let mut values = Vec::with_capacity(parts.len().saturating_sub(1));

    for (i, literal) in parts.iter().enumerate() {
        rest = rest.strip_prefix(literal).or_else(|| {
            // A `+#` template also reads a negative roll such as `-10%`.
            let head = literal.strip_suffix('+')?;
            rest.strip_prefix(head).filter(|r| r.starts_with('-'))
        })?;
        if i + 1 == parts.len() {
            break;
        }
        let (value, remaining) = take_number(rest)?;
        values.push(value);
        rest = remaining;
    }
    if rest.is_empty() {
        Some(values)
    } else {
        None
    }
}

/// Reads a leading number (`-`, digits, one `.`). A leading `+` is left for the
/// template literal to consume, so templates spell out `+#`.
pub(crate) fn take_number(s: &str) -> Option<(f64, &str)> {
    let bytes = s.as_bytes();
    let mut end = 0;
    if bytes.first() == Some(&b'-') {
        end = 1;
    }
    let digits_start = end;
    let mut seen_dot = false;
    while end < bytes.len() {
        match bytes[end] {
            b'0'..=b'9' => end += 1,
            b'.' if !seen_dot && end > digits_start => {
                // Only treat as decimal point if a digit follows.
                if bytes.get(end + 1).is_some_and(|b| b.is_ascii_digit()) {
                    seen_dot = true;
                    end += 1;
                } else {
                    break;
                }
            }
            _ => break,
        }
    }
    if end == digits_start {
        return None;
    }
    let value: f64 = s[..end].parse().ok()?;
    Some((value, &s[end..]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_simple_template() {
        assert_eq!(
            match_template("+#% to Fire Resistance", "+25% to Fire Resistance"),
            Some(vec![25.0])
        );
    }

    #[test]
    fn matches_two_numbers() {
        assert_eq!(
            match_template(
                "Adds # to # Physical Damage to Attacks",
                "Adds 7 to 12 Physical Damage to Attacks"
            ),
            Some(vec![7.0, 12.0])
        );
    }

    #[test]
    fn rejects_trailing_text() {
        assert_eq!(
            match_template("+# to maximum Life", "+70 to maximum Life per Level"),
            None
        );
    }

    #[test]
    fn negative_and_decimal() {
        assert_eq!(
            match_template("#% increased Attack Speed", "-5.5% increased Attack Speed"),
            Some(vec![-5.5])
        );
    }

    #[test]
    fn bundled_catalog_loads_and_ids_are_unique() {
        let c = ModCatalog::bundled();
        let mut ids: Vec<_> = c.mods.iter().map(|m| &m.canonical_stat_id).collect();
        let n = ids.len();
        ids.sort();
        ids.dedup();
        assert_eq!(n, ids.len(), "duplicate canonical ids in catalog");
    }
}
