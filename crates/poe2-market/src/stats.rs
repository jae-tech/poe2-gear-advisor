//! Maps our canonical stat ids to the trade site's stat ids by matching the
//! text of the site's own stat list (`/api/trade2/data/stats`), so no id is
//! hard-coded and a changed id is picked up on the next lookup.

use std::collections::HashMap;

use serde_json::Value;

/// Lowercases, drops a leading `+`, and collapses whitespace so
/// `+# to maximum Life` and `# to maximum Life` compare equal.
pub fn normalize(text: &str) -> String {
    // The site writes `#% increased ...`, we may write `+#` after a label too
    // (Korean: `최대 생명력 +#`), so every `+#` becomes `#`.
    let t = text.trim().trim_start_matches('+').replace("+#", "#");
    t.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

#[derive(Debug, Default, Clone)]
pub struct StatIndex {
    /// normalised text → trade id (`explicit.stat_...`)
    explicit: HashMap<String, String>,
}

impl StatIndex {
    /// Parses the `/data/stats` response. Only `explicit` entries are used.
    pub fn from_response(body: &Value) -> StatIndex {
        let mut idx = StatIndex::default();
        let groups = body["result"].as_array().cloned().unwrap_or_default();
        for g in groups {
            for e in g["entries"].as_array().cloned().unwrap_or_default() {
                if e["type"].as_str() != Some("explicit") {
                    continue;
                }
                if let (Some(id), Some(text)) = (e["id"].as_str(), e["text"].as_str()) {
                    // Keep the first entry when texts collide.
                    idx.explicit
                        .entry(normalize(text))
                        .or_insert_with(|| id.to_string());
                }
            }
        }
        idx
    }

    pub fn find(&self, template: &str) -> Option<&str> {
        self.explicit.get(&normalize(template)).map(String::as_str)
    }

    pub fn len(&self) -> usize {
        self.explicit.len()
    }

    pub fn is_empty(&self) -> bool {
        self.explicit.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn sample() -> Value {
        json!({"result":[
            {"id":"pseudo","entries":[{"id":"pseudo.pseudo_total_life","text":"+# total maximum Life","type":"pseudo"}]},
            {"id":"explicit","entries":[
                {"id":"explicit.stat_3299347043","text":"# to maximum Life","type":"explicit"},
                {"id":"explicit.stat_3372524247","text":"#% to Fire Resistance","type":"explicit"},
                {"id":"explicit.stat_dup","text":"# to maximum Life","type":"explicit"}
            ]}
        ]})
    }

    #[test]
    fn normalises_signs_and_case() {
        assert_eq!(
            normalize("+#% to Fire  Resistance "),
            "#% to fire resistance"
        );
    }

    #[test]
    fn finds_explicit_ids_and_ignores_pseudo() {
        let idx = StatIndex::from_response(&sample());
        assert_eq!(
            idx.find("+# to maximum Life"),
            Some("explicit.stat_3299347043")
        );
        assert_eq!(
            idx.find("+#% to Fire Resistance"),
            Some("explicit.stat_3372524247")
        );
        assert_eq!(idx.find("+# total maximum Life"), None);
        assert_eq!(idx.len(), 2);
    }

    #[test]
    fn garbage_gives_empty_index() {
        assert!(StatIndex::from_response(&json!({"nope":1})).is_empty());
    }
}
