//! Builds the search request body.

use serde_json::{json, Value};

/// One searchable modifier with the trade site's id already resolved.
#[derive(Debug, Clone, PartialEq)]
pub struct StatFilter {
    pub trade_id: String,
    pub min: f64,
}

/// `online` listings of the same base with the given minimums, cheapest first.
/// With four or more filters, one miss is tolerated (a `count` group) so a
/// single odd roll does not empty the results.
pub fn build_search_body(base_type: &str, filters: &[StatFilter]) -> Value {
    let entries: Vec<Value> = filters
        .iter()
        .map(|f| json!({ "id": f.trade_id, "value": { "min": f.min }, "disabled": false }))
        .collect();
    let stats = if filters.len() >= 4 {
        json!([{ "type": "count", "filters": entries, "value": { "min": filters.len() - 1 } }])
    } else if filters.is_empty() {
        json!([])
    } else {
        json!([{ "type": "and", "filters": entries }])
    };
    json!({
        "query": {
            "status": { "option": "online" },
            "type": base_type,
            "stats": stats
        },
        "sort": { "price": "asc" }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn f(id: &str, min: f64) -> StatFilter {
        StatFilter {
            trade_id: id.into(),
            min,
        }
    }

    #[test]
    fn and_group_for_few_filters() {
        let b = build_search_body(
            "Ruby Ring",
            &[f("explicit.stat_1", 56.0), f("explicit.stat_2", 20.0)],
        );
        assert_eq!(b["query"]["type"], "Ruby Ring");
        assert_eq!(b["query"]["status"]["option"], "online");
        assert_eq!(b["query"]["stats"][0]["type"], "and");
        assert_eq!(b["query"]["stats"][0]["filters"][0]["value"]["min"], 56.0);
        assert_eq!(b["sort"]["price"], "asc");
    }

    #[test]
    fn count_group_tolerates_one_miss() {
        let fs: Vec<_> = (0..5)
            .map(|i| f(&format!("explicit.stat_{i}"), 10.0))
            .collect();
        let b = build_search_body("Iron Ring", &fs);
        assert_eq!(b["query"]["stats"][0]["type"], "count");
        assert_eq!(b["query"]["stats"][0]["value"]["min"], 4);
    }

    #[test]
    fn base_type_is_data_not_structure() {
        let b = build_search_body("Ring\", \"evil\": \"x", &[]);
        assert_eq!(b["query"]["type"], "Ring\", \"evil\": \"x");
        assert!(b["query"].get("evil").is_none());
    }
}
