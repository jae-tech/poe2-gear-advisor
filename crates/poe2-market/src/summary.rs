use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use crate::parse::Listing;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CurrencyStat {
    pub currency: String,
    pub count: usize,
    pub min: f64,
    pub median: f64,
    pub max: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MarketSummary {
    /// Always "asking": listing prices, not what items sold for.
    pub kind: String,
    pub league: String,
    pub host: String,
    /// Unix seconds of the lookup.
    pub looked_up_at: u64,
    /// Listings the search reports in total.
    pub total_matches: u64,
    /// Listings whose price was read (the sample).
    pub sample_count: usize,
    pub unpriced_skipped: usize,
    /// Per currency, most common first.
    pub by_currency: Vec<CurrencyStat>,
    /// Mods used in the query, and mods that could not be searched.
    pub searched_mods: Vec<String>,
    pub skipped_mods: Vec<String>,
    /// Set when the numbers should not be trusted much.
    pub caution: Option<String>,
    pub from_cache: bool,
}

pub const MIN_SAMPLE: usize = 3;

fn median(sorted: &[f64]) -> f64 {
    let n = sorted.len();
    if n % 2 == 1 {
        sorted[n / 2]
    } else {
        (sorted[n / 2 - 1] + sorted[n / 2]) / 2.0
    }
}

pub fn per_currency(listings: &[Listing]) -> Vec<CurrencyStat> {
    let mut groups: BTreeMap<&str, Vec<f64>> = BTreeMap::new();
    for l in listings {
        groups.entry(&l.currency).or_default().push(l.amount);
    }
    let mut stats: Vec<CurrencyStat> = groups
        .into_iter()
        .map(|(c, mut v)| {
            v.sort_by(f64::total_cmp);
            CurrencyStat {
                currency: c.to_string(),
                count: v.len(),
                min: v[0],
                median: median(&v),
                max: v[v.len() - 1],
            }
        })
        .collect();
    stats.sort_by(|a, b| b.count.cmp(&a.count).then(a.currency.cmp(&b.currency)));
    stats
}

/// Explains why a result should be read with care ("판단 보류" in the plan).
pub fn caution_for(
    sample: usize,
    total: u64,
    skipped_mods: usize,
    currencies: usize,
) -> Option<String> {
    if sample == 0 {
        return Some("가격이 붙은 매물이 없습니다. 시세 판단 보류.".into());
    }
    let mut notes = Vec::new();
    if sample < MIN_SAMPLE {
        notes.push(format!("표본이 {sample}개뿐이라 시세 판단을 보류합니다."));
    }
    if total <= 1 && sample > 0 {
        notes.push("비슷한 매물이 거의 없어 가격이 부풀려졌을 수 있습니다.".to_string());
    }
    if skipped_mods > 0 {
        notes.push(format!(
            "검색하지 못한 옵션 {skipped_mods}개가 있어 실제보다 넓게 찾은 결과입니다."
        ));
    }
    if currencies > 1 {
        notes.push("통화가 섞여 있어 통화별로 따로 봐야 합니다.".into());
    }
    if notes.is_empty() {
        None
    } else {
        Some(notes.join(" "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn l(a: f64, c: &str) -> Listing {
        Listing {
            amount: a,
            currency: c.into(),
        }
    }

    #[test]
    fn groups_and_orders_by_count() {
        let s = per_currency(&[
            l(3.0, "chaos"),
            l(1.0, "chaos"),
            l(2.0, "chaos"),
            l(1.0, "divine"),
            l(4.0, "chaos"),
        ]);
        assert_eq!(s[0].currency, "chaos");
        assert_eq!(
            (s[0].count, s[0].min, s[0].median, s[0].max),
            (4, 1.0, 2.5, 4.0)
        );
        assert_eq!(s[1].currency, "divine");
    }

    #[test]
    fn caution_cases() {
        assert!(caution_for(0, 0, 0, 0).unwrap().contains("보류"));
        assert!(caution_for(2, 10, 0, 1).unwrap().contains("표본이 2개"));
        assert!(caution_for(5, 1, 0, 1).unwrap().contains("거의 없어"));
        assert!(caution_for(5, 50, 2, 1).unwrap().contains("검색하지 못한"));
        assert!(caution_for(5, 50, 0, 2).unwrap().contains("통화가 섞여"));
        assert!(caution_for(8, 50, 0, 1).is_none());
    }
}
