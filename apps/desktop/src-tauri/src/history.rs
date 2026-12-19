//! The items appraised lately, newest first. Kept on this PC only.

use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const LIMIT: usize = 50;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Entry {
    /// Seconds since the Unix epoch.
    pub at: u64,
    pub assessment: Value,
}

/// An item already listed moves to the top with its new result.
pub fn add(history: &mut Vec<Entry>, at: u64, assessment: Value) {
    history.retain(|e| {
        e.assessment.get("item") != assessment.get("item") || assessment.get("item").is_none()
    });
    history.insert(0, Entry { at, assessment });
    history.truncate(LIMIT);
}

pub fn parse(text: &str) -> Vec<Entry> {
    serde_json::from_str(text).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn newest_comes_first_and_only_fifty_are_kept() {
        let mut h = Vec::new();
        for i in 0..60 {
            add(&mut h, i, json!({ "n": i }));
        }
        assert_eq!(h.len(), LIMIT);
        assert_eq!(h[0].at, 59);
        assert_eq!(h[LIMIT - 1].at, 10);
    }

    #[test]
    fn appraising_the_same_item_again_moves_it_up_instead_of_repeating_it() {
        let item = |n: u32| json!({ "item": { "name": n }, "score": 1 });
        let mut h = Vec::new();
        add(&mut h, 1, item(1));
        add(&mut h, 2, item(2));
        add(&mut h, 3, json!({ "item": { "name": 1 }, "score": 9 }));
        assert_eq!(h.len(), 2);
        assert_eq!(h[0].at, 3);
        assert_eq!(h[0].assessment["score"], 9);
    }

    #[test]
    fn a_missing_or_broken_file_is_an_empty_history() {
        assert!(parse("").is_empty());
        assert!(parse("{not json").is_empty());
    }
}
