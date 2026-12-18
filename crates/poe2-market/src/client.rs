//! Blocking client. Call from a background thread.
//!
//! One lookup is at most three requests: the stat list (once per site and
//! run), one search and one fetch of up to ten listings. Every request waits
//! for the rate limiter, 429 is never retried automatically, and 401/403 stop
//! everything. Cookies and login data are never sent.

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde_json::Value;
use thiserror::Error;
use ureq::Agent;

use poe2_core::trade::TradeMod;

use crate::config::{encode_path_segment, validate_league, MarketConfig};
use crate::parse::{parse_fetch, parse_search};
use crate::query::{build_search_body, StatFilter};
use crate::ratelimit::RateLimiter;
use crate::stats::StatIndex;
use crate::summary::{caution_for, per_currency, MarketSummary};

const USER_AGENT: &str = concat!(
    "poe2-gear-advisor/",
    env!("CARGO_PKG_VERSION"),
    " (personal use; not affiliated with Grinding Gear Games)"
);
const CACHE_TTL: Duration = Duration::from_secs(300);
/// Longest we will sleep for the limiter before telling the player instead.
const MAX_WAIT: Duration = Duration::from_secs(20);
const MAX_BODY: u64 = 8 * 1024 * 1024;

#[derive(Debug, Error)]
pub enum MarketError {
    #[error("시세 조회가 꺼져 있습니다. 설정에서 켠 뒤 사용하세요.")]
    Disabled,
    #[error("{0}")]
    Config(String),
    #[error("요청 제한에 걸렸습니다. 약 {0}초 뒤에 다시 시도하세요.")]
    RateLimited(u64),
    #[error("거래소가 접근을 거부했습니다 (HTTP {0}). 더 시도하지 않습니다.")]
    Auth(u16),
    #[error("거래소가 요청을 받아들이지 않았습니다 (HTTP {0}){1}")]
    Rejected(u16, String),
    #[error("거래소 서버 오류 (HTTP {0}).")]
    Server(u16),
    #[error("리디렉션은 따라가지 않습니다 (HTTP {0}).")]
    Redirect(u16),
    #[error("거래소에 연결하지 못했습니다: {0}")]
    Connect(String),
    #[error("예상하지 못한 응답입니다: {0}")]
    Protocol(String),
    #[error("검색할 수 있는 옵션이 없어 조회하지 않았습니다. {0}")]
    NoSearchableMods(String),
}

pub struct MarketClient {
    agent: Agent,
    limiter: Mutex<RateLimiter>,
    stats: Mutex<HashMap<String, StatIndex>>,
    cache: Mutex<HashMap<String, (Instant, MarketSummary)>>,
}

impl Default for MarketClient {
    fn default() -> Self {
        Self::new()
    }
}

fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

impl MarketClient {
    pub fn new() -> Self {
        let agent: Agent = Agent::config_builder()
            .user_agent(USER_AGENT)
            .max_redirects(0)
            .http_status_as_error(false)
            .timeout_connect(Some(Duration::from_secs(8)))
            .timeout_global(Some(Duration::from_secs(25)))
            .build()
            .into();
        Self {
            agent,
            limiter: Mutex::new(RateLimiter::new()),
            stats: Mutex::new(HashMap::new()),
            cache: Mutex::new(HashMap::new()),
        }
    }

    /// Looks up listings similar to an item. `mods` are the searchable
    /// modifiers from the trade checklist.
    pub fn lookup(
        &self,
        cfg: &MarketConfig,
        base_type: &str,
        mods: &[TradeMod],
    ) -> Result<MarketSummary, MarketError> {
        if !cfg.enabled {
            return Err(MarketError::Disabled);
        }
        self.lookup_with_base(cfg.host.base_url(), cfg, base_type, mods)
    }

    /// Same as [`lookup`](Self::lookup) with an explicit base URL.
    /// Production code goes through `lookup`, which only uses the fixed hosts;
    /// this exists so tests can talk to a local mock server.
    #[doc(hidden)]
    pub fn lookup_with_base(
        &self,
        base: &str,
        cfg: &MarketConfig,
        base_type: &str,
        mods: &[TradeMod],
    ) -> Result<MarketSummary, MarketError> {
        let league = validate_league(&cfg.league)?;
        if base_type.trim().is_empty() {
            return Err(MarketError::Config("아이템 베이스 이름이 없습니다.".into()));
        }
        let max_listings = cfg.max_listings.clamp(1, 10) as usize;
        let index = self.stat_index(base, cfg.host.is_korean())?;

        // Resolve modifiers to trade ids; single-value mods only.
        let mut filters = Vec::new();
        let mut searched = Vec::new();
        let mut skipped = Vec::new();
        for m in mods {
            let label = if cfg.host.is_korean() {
                &m.text_ko
            } else {
                &m.text_en
            };
            if m.text_en.matches('#').count() != 1 {
                skipped.push(format!("{label} (두 값 옵션은 검색하지 않음)"));
                continue;
            }
            match index.find(label) {
                Some(id) => {
                    filters.push(StatFilter {
                        trade_id: id.to_string(),
                        min: m.suggested_min,
                    });
                    searched.push(format!("{} ≥ {}", label.replace('#', "□"), m.suggested_min));
                }
                None => skipped.push(format!("{label} (거래소 옵션 목록에서 찾지 못함)")),
            }
        }
        if filters.is_empty() {
            return Err(MarketError::NoSearchableMods(if skipped.is_empty() {
                String::new()
            } else {
                skipped.join(", ")
            }));
        }

        let cache_key = format!("{base}|{league}|{base_type}|{filters:?}|{max_listings}");
        if let Some((at, s)) = self.cache.lock().unwrap().get(&cache_key) {
            if at.elapsed() < CACHE_TTL {
                let mut s = s.clone();
                s.from_cache = true;
                return Ok(s);
            }
        }

        let body = build_search_body(base_type, &filters);
        let url = format!(
            "{base}/api/trade2/search/poe2/{}",
            encode_path_segment(&league)
        );
        let search_json = self.paced(|agent| agent.post(&url).send_json(&body))?;
        let search = parse_search(&search_json).map_err(MarketError::Protocol)?;

        let ids: Vec<&str> = search
            .result_ids
            .iter()
            .take(max_listings)
            .map(String::as_str)
            .collect();
        let (listings, unpriced) = if ids.is_empty() {
            (Vec::new(), 0)
        } else {
            let url = format!(
                "{base}/api/trade2/fetch/{}?query={}",
                ids.join(","),
                encode_path_segment(&search.id)
            );
            let json = self.paced(|agent| agent.get(&url).call())?;
            parse_fetch(&json).map_err(MarketError::Protocol)?
        };

        let by_currency = per_currency(&listings);
        let summary = MarketSummary {
            kind: "asking".into(),
            league,
            host: base.to_string(),
            looked_up_at: now_unix(),
            total_matches: search.total,
            sample_count: listings.len(),
            unpriced_skipped: unpriced,
            caution: caution_for(
                listings.len(),
                search.total,
                skipped.len(),
                by_currency.len(),
            ),
            by_currency,
            searched_mods: searched,
            skipped_mods: skipped,
            from_cache: false,
        };
        self.cache
            .lock()
            .unwrap()
            .insert(cache_key, (Instant::now(), summary.clone()));
        Ok(summary)
    }

    fn stat_index(&self, base: &str, korean: bool) -> Result<StatIndex, MarketError> {
        let key = format!("{base}|{korean}");
        if let Some(i) = self.stats.lock().unwrap().get(&key) {
            return Ok(i.clone());
        }
        let url = format!("{base}/api/trade2/data/stats");
        let json = self.paced(|agent| agent.get(&url).call())?;
        let index = StatIndex::from_response(&json);
        if index.is_empty() {
            return Err(MarketError::Protocol(
                "옵션 목록을 읽지 못했습니다. 거래소 형식이 바뀌었을 수 있습니다.".into(),
            ));
        }
        self.stats.lock().unwrap().insert(key, index.clone());
        Ok(index)
    }

    /// Waits for the limiter, sends one request, feeds the headers back and
    /// maps the status. Never retries.
    fn paced(
        &self,
        send: impl FnOnce(&Agent) -> Result<ureq::http::Response<ureq::Body>, ureq::Error>,
    ) -> Result<Value, MarketError> {
        {
            let mut lim = self.limiter.lock().unwrap();
            let now = Instant::now();
            let wait = lim.wait_needed(now);
            if wait > MAX_WAIT {
                return Err(MarketError::RateLimited(wait.as_secs().max(1)));
            }
            if !wait.is_zero() {
                drop(lim);
                std::thread::sleep(wait);
                lim = self.limiter.lock().unwrap();
            }
            lim.record_sent(Instant::now());
        }
        let mut resp = send(&self.agent).map_err(|e| MarketError::Connect(e.to_string()))?;
        let status = resp.status().as_u16();

        let headers: HashMap<String, String> = resp
            .headers()
            .iter()
            .filter_map(|(k, v)| {
                Some((
                    k.as_str().to_ascii_lowercase(),
                    v.to_str().ok()?.to_string(),
                ))
            })
            .collect();
        {
            let mut lim = self.limiter.lock().unwrap();
            lim.update(&headers, Instant::now());
            if status == 429 {
                // Honour Retry-After; fall back to a minute.
                let secs = headers
                    .get("retry-after")
                    .and_then(|v| v.trim().parse::<u64>().ok())
                    .unwrap_or(60);
                lim.block_for(Duration::from_secs(secs), Instant::now());
                return Err(MarketError::RateLimited(secs));
            }
        }
        let text = resp
            .body_mut()
            .with_config()
            .limit(MAX_BODY)
            .read_to_string()
            .map_err(|e| MarketError::Connect(e.to_string()))?;
        match status {
            200..=299 => serde_json::from_str(&text)
                .map_err(|_| MarketError::Protocol("JSON이 아닌 응답".into())),
            301 | 302 | 303 | 307 | 308 => Err(MarketError::Redirect(status)),
            401 | 403 => Err(MarketError::Auth(status)),
            400 | 404 | 422 => {
                let msg = serde_json::from_str::<Value>(&text)
                    .ok()
                    .and_then(|v| v["error"]["message"].as_str().map(|m| format!(": {m}")))
                    .unwrap_or_default();
                Err(MarketError::Rejected(status, msg))
            }
            s => Err(MarketError::Server(s)),
        }
    }
}
