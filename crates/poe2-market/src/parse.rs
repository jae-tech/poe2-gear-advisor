//! Parsers for the search and fetch responses. Only prices are kept: seller
//! account names are not read.

use serde_json::Value;

#[derive(Debug, Clone, PartialEq)]
pub struct SearchResult {
    pub id: String,
    pub result_ids: Vec<String>,
    pub total: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Listing {
    pub amount: f64,
    pub currency: String,
}

pub fn parse_search(body: &Value) -> Result<SearchResult, String> {
    if let Some(msg) = body["error"]["message"].as_str() {
        return Err(msg.to_string());
    }
    let id = body["id"]
        .as_str()
        .ok_or("검색 응답에 id가 없습니다")?
        .to_string();
    let result_ids = body["result"]
        .as_array()
        .ok_or("검색 응답에 result가 없습니다")?
        .iter()
        .filter_map(|v| v.as_str().map(String::from))
        .collect();
    Ok(SearchResult {
        id,
        result_ids,
        total: body["total"].as_u64().unwrap_or(0),
    })
}

/// Listings with a usable price. Entries without a price (or with a
/// non-positive one) are skipped, and the count of skipped ones is returned.
pub fn parse_fetch(body: &Value) -> Result<(Vec<Listing>, usize), String> {
    if let Some(msg) = body["error"]["message"].as_str() {
        return Err(msg.to_string());
    }
    let items = body["result"]
        .as_array()
        .ok_or("가격 응답에 result가 없습니다")?;
    let mut listings = Vec::new();
    let mut skipped = 0;
    for it in items {
        let price = &it["listing"]["price"];
        match (price["amount"].as_f64(), price["currency"].as_str()) {
            (Some(a), Some(c)) if a > 0.0 && !c.is_empty() => listings.push(Listing {
                amount: a,
                currency: c.to_string(),
            }),
            _ => skipped += 1,
        }
    }
    Ok((listings, skipped))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn search_ok_and_error() {
        let r = parse_search(&json!({"id":"abc","result":["1","2"],"total":57})).unwrap();
        assert_eq!((r.id.as_str(), r.result_ids.len(), r.total), ("abc", 2, 57));
        assert_eq!(
            parse_search(&json!({"error":{"code":2,"message":"Query is too complex"}})),
            Err("Query is too complex".into())
        );
        assert!(parse_search(&json!({"id":"x"})).is_err());
    }

    #[test]
    fn fetch_skips_unpriced_and_nulls() {
        let body = json!({"result":[
            {"id":"1","listing":{"price":{"type":"~price","amount":2,"currency":"divine"},"account":{"name":"someone"}}},
            {"id":"2","listing":{"price":null}},
            null,
            {"id":"3","listing":{"price":{"amount":0,"currency":"chaos"}}},
            {"id":"4","listing":{"price":{"amount":1.5,"currency":"exalted"}}}
        ]});
        let (l, skipped) = parse_fetch(&body).unwrap();
        assert_eq!(l.len(), 2);
        assert_eq!(skipped, 3);
        assert_eq!(
            l[1],
            Listing {
                amount: 1.5,
                currency: "exalted".into()
            }
        );
    }
}
