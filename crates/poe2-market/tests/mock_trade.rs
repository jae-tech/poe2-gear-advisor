//! Runs the client against an in-process mock trade site. Nothing here
//! touches the real network.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;

use poe2_core::trade::TradeMod;
use poe2_market::{MarketClient, MarketConfig, MarketError, TradeHost};

#[derive(Clone)]
struct Route {
    prefix: &'static str,
    response: String,
}

struct Mock {
    base: String,
    log: Arc<Mutex<Vec<String>>>,
}

fn read_request(s: &mut TcpStream) -> String {
    let mut buf = Vec::new();
    let mut tmp = [0u8; 2048];
    loop {
        let n = s.read(&mut tmp).unwrap_or(0);
        if n == 0 {
            break;
        }
        buf.extend_from_slice(&tmp[..n]);
        if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            let head = String::from_utf8_lossy(&buf[..pos]).to_ascii_lowercase();
            let len = head
                .lines()
                .find_map(|l| {
                    l.strip_prefix("content-length:")
                        .map(|v| v.trim().parse::<usize>().unwrap_or(0))
                })
                .unwrap_or(0);
            let chunked = head.contains("transfer-encoding: chunked");
            while chunked && !buf.ends_with(b"0\r\n\r\n") {
                let n = s.read(&mut tmp).unwrap_or(0);
                if n == 0 {
                    break;
                }
                buf.extend_from_slice(&tmp[..n]);
            }
            while buf.len() < pos + 4 + len {
                let n = s.read(&mut tmp).unwrap_or(0);
                if n == 0 {
                    break;
                }
                buf.extend_from_slice(&tmp[..n]);
            }
            break;
        }
    }
    String::from_utf8_lossy(&buf).to_string()
}

fn http(status: &str, extra: &str, body: &str) -> String {
    format!(
        "HTTP/1.1 {status}\r\nContent-Type: application/json\r\n{extra}Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}

fn serve(routes: Vec<Route>) -> Mock {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://127.0.0.1:{}", listener.local_addr().unwrap().port());
    let log = Arc::new(Mutex::new(Vec::new()));
    let l2 = log.clone();
    thread::spawn(move || {
        for conn in listener.incoming() {
            let Ok(mut s) = conn else { return };
            let req = read_request(&mut s);
            let line = req.lines().next().unwrap_or("").to_string();
            l2.lock().unwrap().push(req.clone());
            let path = line.split_whitespace().nth(1).unwrap_or("");
            let resp = routes
                .iter()
                .find(|r| path.starts_with(r.prefix))
                .map(|r| r.response.clone())
                .unwrap_or_else(|| http("404 Not Found", "", "{}"));
            let _ = s.write_all(resp.as_bytes());
        }
    });
    Mock { base, log }
}

const STATS: &str = r##"{"result":[{"id":"explicit","entries":[
  {"id":"explicit.stat_life","text":"# to maximum Life","type":"explicit"},
  {"id":"explicit.stat_fire","text":"#% to Fire Resistance","type":"explicit"}]}]}"##;

fn happy_routes() -> Vec<Route> {
    vec![
        Route { prefix: "/api/trade2/data/stats", response: http("200 OK", "", STATS) },
        Route {
            prefix: "/api/trade2/search/poe2/",
            response: http(
                "200 OK",
                "X-Rate-Limit-Rules: Ip\r\nX-Rate-Limit-Ip: 8:10:60\r\nX-Rate-Limit-Ip-State: 1:10:0\r\n",
                r#"{"id":"Q1","result":["a","b","c","d"],"total":42}"#,
            ),
        },
        Route {
            prefix: "/api/trade2/fetch/",
            response: http(
                "200 OK",
                "",
                r#"{"result":[
                {"id":"a","listing":{"price":{"amount":1,"currency":"divine"},"account":{"name":"secret"}}},
                {"id":"b","listing":{"price":{"amount":3,"currency":"divine"}}},
                {"id":"c","listing":{"price":{"amount":2,"currency":"divine"}}},
                {"id":"d","listing":{"price":null}}]}"#,
            ),
        },
    ]
}

fn m(id: &str, en: &str, ko: &str, min: f64) -> TradeMod {
    TradeMod {
        canonical_stat_id: id.into(),
        text_ko: ko.into(),
        text_en: en.into(),
        current: min * 1.25,
        suggested_min: min,
        tier: None,
    }
}

fn mods() -> Vec<TradeMod> {
    vec![
        m("maximum_life", "+# to maximum Life", "최대 생명력 +#", 56.0),
        m(
            "fire_resistance",
            "+#% to Fire Resistance",
            "화염 저항 +#%",
            20.0,
        ),
    ]
}

fn cfg() -> MarketConfig {
    MarketConfig {
        enabled: true,
        host: TradeHost::Global,
        league: "Dawn of the Hunt".into(),
        ..Default::default()
    }
}

fn count(mock: &Mock, needle: &str) -> usize {
    mock.log
        .lock()
        .unwrap()
        .iter()
        .filter(|r| r.lines().next().unwrap_or("").contains(needle))
        .count()
}

#[test]
fn happy_path_summary_and_request_shape() {
    let mock = serve(happy_routes());
    let client = MarketClient::new();
    let s = client
        .lookup_with_base(&mock.base, &cfg(), "Ruby Ring", &mods())
        .unwrap();

    assert_eq!(s.kind, "asking");
    assert_eq!(
        (s.total_matches, s.sample_count, s.unpriced_skipped),
        (42, 3, 1)
    );
    assert_eq!(s.by_currency.len(), 1);
    let d = &s.by_currency[0];
    assert_eq!(
        (d.currency.as_str(), d.min, d.median, d.max),
        ("divine", 1.0, 2.0, 3.0)
    );
    assert!(s.caution.is_none(), "{:?}", s.caution);
    assert_eq!(s.searched_mods.len(), 2);
    assert!(!s.from_cache);

    let log = mock.log.lock().unwrap();
    let search = log.iter().find(|r| r.contains("/search/")).unwrap();
    assert!(search.starts_with("POST /api/trade2/search/poe2/Dawn%20of%20the%20Hunt "));
    let lower = search.to_ascii_lowercase();
    assert!(lower.contains("user-agent: poe2-gear-advisor/"));
    assert!(!lower.contains("cookie:") && !lower.contains("authorization:"));
    let body: serde_json::Value =
        serde_json::from_str(search.split("\r\n\r\n").nth(1).unwrap()).unwrap();
    assert_eq!(body["query"]["type"], "Ruby Ring");
    assert_eq!(
        body["query"]["stats"][0]["filters"][0]["id"],
        "explicit.stat_life"
    );
    assert_eq!(
        body["query"]["stats"][0]["filters"][0]["value"]["min"],
        56.0
    );
    let fetch = log.iter().find(|r| r.contains("/fetch/")).unwrap();
    assert!(fetch.starts_with("GET /api/trade2/fetch/a,b,c,d?query=Q1 "));
}

#[test]
fn second_lookup_comes_from_cache_without_requests() {
    let mock = serve(happy_routes());
    let client = MarketClient::new();
    client
        .lookup_with_base(&mock.base, &cfg(), "Ruby Ring", &mods())
        .unwrap();
    let before = mock.log.lock().unwrap().len();
    let s = client
        .lookup_with_base(&mock.base, &cfg(), "Ruby Ring", &mods())
        .unwrap();
    assert!(s.from_cache);
    assert_eq!(mock.log.lock().unwrap().len(), before);
}

#[test]
fn rate_limit_429_is_reported_and_blocks_further_requests() {
    let mut routes = happy_routes();
    routes[1] = Route {
        prefix: "/api/trade2/search/poe2/",
        response: http("429 Too Many Requests", "Retry-After: 45\r\n", "{}"),
    };
    let mock = serve(routes);
    let client = MarketClient::new();
    let err = client
        .lookup_with_base(&mock.base, &cfg(), "Ruby Ring", &mods())
        .unwrap_err();
    assert!(matches!(err, MarketError::RateLimited(45)), "{err:?}");
    let sent = mock.log.lock().unwrap().len();
    // 45 s is longer than we are willing to sleep: no new request goes out.
    let err = client
        .lookup_with_base(&mock.base, &cfg(), "Iron Ring", &mods())
        .unwrap_err();
    assert!(
        matches!(err, MarketError::RateLimited(s) if s > 20),
        "{err:?}"
    );
    assert_eq!(mock.log.lock().unwrap().len(), sent);
}

#[test]
fn forbidden_is_not_retried() {
    let mock = serve(vec![Route {
        prefix: "/api/trade2/data/stats",
        response: http("403 Forbidden", "", "{}"),
    }]);
    let client = MarketClient::new();
    let err = client
        .lookup_with_base(&mock.base, &cfg(), "Ruby Ring", &mods())
        .unwrap_err();
    assert!(matches!(err, MarketError::Auth(403)), "{err:?}");
    assert_eq!(count(&mock, "/data/stats"), 1);
}

#[test]
fn redirects_are_not_followed() {
    let mock = serve(vec![Route {
        prefix: "/api/trade2/data/stats",
        response: http(
            "307 Temporary Redirect",
            "Location: http://127.0.0.1:1/x\r\n",
            "",
        ),
    }]);
    let err = MarketClient::new()
        .lookup_with_base(&mock.base, &cfg(), "Ruby Ring", &mods())
        .unwrap_err();
    assert!(matches!(err, MarketError::Redirect(307)), "{err:?}");
}

#[test]
fn unknown_mods_are_skipped_and_reported() {
    let mock = serve(happy_routes());
    let mut ms = mods();
    ms.push(m("spirit", "+# to Spirit", "정신력 +#", 30.0));
    ms.push(m(
        "added_physical_to_attacks",
        "Adds # to # Physical Damage to Attacks",
        "공격에 물리 피해 #~# 추가",
        8.0,
    ));
    let s = MarketClient::new()
        .lookup_with_base(&mock.base, &cfg(), "Ruby Ring", &ms)
        .unwrap();
    assert_eq!(s.searched_mods.len(), 2);
    assert_eq!(s.skipped_mods.len(), 2);
    assert!(s.caution.as_deref().unwrap_or("").contains("검색하지 못한"));
}

#[test]
fn nothing_searchable_means_no_search_request() {
    let mock = serve(happy_routes());
    let ms = vec![m("spirit", "+# to Spirit", "정신력 +#", 30.0)];
    let err = MarketClient::new()
        .lookup_with_base(&mock.base, &cfg(), "Ruby Ring", &ms)
        .unwrap_err();
    assert!(matches!(err, MarketError::NoSearchableMods(_)), "{err:?}");
    assert_eq!(count(&mock, "/search/"), 0);
}

#[test]
fn zero_results_hold_judgement_and_skip_fetch() {
    let mut routes = happy_routes();
    routes[1].response = http("200 OK", "", r#"{"id":"Q2","result":[],"total":0}"#);
    let mock = serve(routes);
    let s = MarketClient::new()
        .lookup_with_base(&mock.base, &cfg(), "Ruby Ring", &mods())
        .unwrap();
    assert_eq!(s.sample_count, 0);
    assert!(s.caution.unwrap().contains("보류"));
    assert_eq!(count(&mock, "/fetch/"), 0);
}

#[test]
fn query_rejection_message_is_shown() {
    let mut routes = happy_routes();
    routes[1].response = http(
        "400 Bad Request",
        "",
        r#"{"error":{"code":2,"message":"Invalid query"}}"#,
    );
    let mock = serve(routes);
    let err = MarketClient::new()
        .lookup_with_base(&mock.base, &cfg(), "Ruby Ring", &mods())
        .unwrap_err();
    assert!(err.to_string().contains("Invalid query"), "{err}");
}

#[test]
fn disabled_and_bad_league_never_send_anything() {
    let mock = serve(happy_routes());
    let client = MarketClient::new();
    let mut c = cfg();
    c.enabled = false;
    assert!(matches!(
        client.lookup(&c, "Ruby Ring", &mods()),
        Err(MarketError::Disabled)
    ));
    c.enabled = true;
    c.league = "Std/../x".into();
    assert!(matches!(
        client.lookup_with_base(&mock.base, &c, "Ruby Ring", &mods()),
        Err(MarketError::Config(_))
    ));
    assert!(mock.log.lock().unwrap().is_empty());
}

#[test]
fn korean_host_matches_korean_stat_text() {
    let ko_stats = r##"{"result":[{"id":"explicit","entries":[
      {"id":"explicit.stat_life","text":"최대 생명력 #","type":"explicit"}]}]}"##;
    let mut routes = happy_routes();
    routes[0].response = http("200 OK", "", ko_stats);
    let mock = serve(routes);
    let mut c = cfg();
    c.host = TradeHost::KoKakao;
    let s = MarketClient::new()
        .lookup_with_base(&mock.base, &c, "Ruby Ring", &mods())
        .unwrap();
    assert_eq!(s.searched_mods.len(), 1);
    assert_eq!(s.skipped_mods.len(), 1);
}
