//! Client-side pacing that follows the server's `X-Rate-Limit-*` headers.
//!
//! Format (from GGG's documentation): `X-Rate-Limit-Rules: Ip,Account`, then
//! for each rule `X-Rate-Limit-Ip: max:period:restrict,...` and
//! `X-Rate-Limit-Ip-State: hits:period:restricted,...`.

use std::collections::{HashMap, VecDeque};
use std::time::{Duration, Instant};

/// Safe assumption before the first response: 5 requests per 5 seconds.
const DEFAULT_LIMITS: &[(u32, u64)] = &[(5, 5)];
/// Keep this many requests of headroom under every limit.
const HEADROOM: usize = 1;
/// Never send two requests closer than this.
const MIN_SPACING: Duration = Duration::from_millis(1100);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Limit {
    pub max: u32,
    pub period_secs: u64,
}

#[derive(Debug, Default)]
pub struct RateLimiter {
    limits: Vec<Limit>,
    sent: VecDeque<Instant>,
    blocked_until: Option<Instant>,
    /// Longest window we have to remember.
    longest: Duration,
}

/// Parses `a:b:c,d:e:f` into triples; malformed parts are skipped.
fn triples(v: &str) -> Vec<(u64, u64, u64)> {
    v.split(',')
        .filter_map(|part| {
            let mut it = part.trim().split(':').map(|n| n.parse::<u64>().ok());
            Some((it.next()??, it.next()??, it.next()??))
        })
        .collect()
}

impl RateLimiter {
    pub fn new() -> Self {
        let mut r = Self::default();
        r.set_limits(
            DEFAULT_LIMITS
                .iter()
                .map(|&(m, p)| Limit {
                    max: m,
                    period_secs: p,
                })
                .collect(),
        );
        r
    }

    fn set_limits(&mut self, limits: Vec<Limit>) {
        self.longest = limits
            .iter()
            .map(|l| Duration::from_secs(l.period_secs))
            .max()
            .unwrap_or(Duration::from_secs(5));
        self.limits = limits;
    }

    pub fn limits(&self) -> &[Limit] {
        &self.limits
    }

    /// How long to wait before the next request is safe.
    pub fn wait_needed(&self, now: Instant) -> Duration {
        let mut wait = Duration::ZERO;
        if let Some(until) = self.blocked_until {
            wait = wait.max(until.saturating_duration_since(now));
        }
        if let Some(last) = self.sent.back() {
            wait = wait.max((*last + MIN_SPACING).saturating_duration_since(now));
        }
        for l in &self.limits {
            let window = Duration::from_secs(l.period_secs);
            let in_window: Vec<&Instant> = self
                .sent
                .iter()
                .filter(|t| now.saturating_duration_since(**t) < window)
                .collect();
            let allowed = (l.max as usize).saturating_sub(HEADROOM).max(1);
            if in_window.len() >= allowed {
                // The oldest request that still counts must leave the window.
                let idx = in_window.len() - allowed;
                wait = wait.max((*in_window[idx] + window).saturating_duration_since(now));
            }
        }
        wait
    }

    pub fn record_sent(&mut self, now: Instant) {
        self.sent.push_back(now);
        while let Some(front) = self.sent.front() {
            if now.saturating_duration_since(*front) > self.longest + Duration::from_secs(1) {
                self.sent.pop_front();
            } else {
                break;
            }
        }
    }

    /// Reads the rate-limit headers (names lowercased) and `Retry-After`.
    pub fn update(&mut self, headers: &HashMap<String, String>, now: Instant) {
        if let Some(rules) = headers.get("x-rate-limit-rules") {
            let mut limits = Vec::new();
            for rule in rules.split(',').map(|r| r.trim().to_ascii_lowercase()) {
                if let Some(v) = headers.get(&format!("x-rate-limit-{rule}")) {
                    for (max, period, _restrict) in triples(v) {
                        limits.push(Limit {
                            max: max as u32,
                            period_secs: period,
                        });
                    }
                }
                // If the server says we are already at the limit, wait it out.
                if let Some(state) = headers.get(&format!("x-rate-limit-{rule}-state")) {
                    for (hits, period, restricted) in triples(state) {
                        if restricted > 0 {
                            self.block_for(Duration::from_secs(restricted), now);
                        }
                        let _ = (hits, period);
                    }
                }
            }
            if !limits.is_empty() {
                self.set_limits(limits);
            }
        }
        if let Some(secs) = headers
            .get("retry-after")
            .and_then(|v| v.trim().parse::<u64>().ok())
        {
            self.block_for(Duration::from_secs(secs), now);
        }
    }

    pub fn block_for(&mut self, d: Duration, now: Instant) {
        let until = now + d;
        if self.blocked_until.map_or(true, |b| until > b) {
            self.blocked_until = Some(until);
        }
    }

    pub fn blocked_for(&self, now: Instant) -> Option<Duration> {
        self.blocked_until
            .map(|b| b.saturating_duration_since(now))
            .filter(|d| !d.is_zero())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn headers(pairs: &[(&str, &str)]) -> HashMap<String, String> {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    #[test]
    fn parses_policy_headers() {
        let mut r = RateLimiter::new();
        r.update(
            &headers(&[
                ("x-rate-limit-rules", "Ip,Account"),
                ("x-rate-limit-ip", "8:10:60,15:60:120"),
                ("x-rate-limit-ip-state", "1:10:0,1:60:0"),
                ("x-rate-limit-account", "3:5:30"),
            ]),
            Instant::now(),
        );
        assert_eq!(
            r.limits(),
            [
                Limit {
                    max: 8,
                    period_secs: 10
                },
                Limit {
                    max: 15,
                    period_secs: 60
                },
                Limit {
                    max: 3,
                    period_secs: 5
                }
            ]
        );
    }

    #[test]
    fn malformed_headers_are_ignored() {
        let mut r = RateLimiter::new();
        r.update(
            &headers(&[
                ("x-rate-limit-rules", "Ip"),
                ("x-rate-limit-ip", "nonsense,5:x:1"),
            ]),
            Instant::now(),
        );
        assert_eq!(
            r.limits(),
            [Limit {
                max: 5,
                period_secs: 5
            }],
            "defaults kept"
        );
    }

    #[test]
    fn spacing_and_window_are_respected() {
        let mut r = RateLimiter::new(); // 5 per 5 s, headroom 1 => 4 per window
        let t0 = Instant::now();
        assert_eq!(r.wait_needed(t0), Duration::ZERO);
        r.record_sent(t0);
        assert!(
            r.wait_needed(t0) >= Duration::from_millis(1000),
            "min spacing"
        );
        let mut t = t0;
        for _ in 0..3 {
            t += Duration::from_millis(1200);
            r.record_sent(t);
        }
        // Four requests inside 5 s: the next must wait for the first to leave.
        let wait = r.wait_needed(t + Duration::from_millis(1200));
        assert!(wait > Duration::ZERO, "window full, wait {wait:?}");
        assert!(wait <= Duration::from_secs(5));
        let later = t0 + Duration::from_secs(6);
        assert_eq!(
            r.wait_needed(later + Duration::from_secs(5)),
            Duration::ZERO
        );
    }

    #[test]
    fn retry_after_and_restriction_block() {
        let mut r = RateLimiter::new();
        let now = Instant::now();
        r.update(&headers(&[("retry-after", "30")]), now);
        assert_eq!(r.blocked_for(now), Some(Duration::from_secs(30)));
        assert!(r.wait_needed(now) >= Duration::from_secs(29));
        let mut r2 = RateLimiter::new();
        r2.update(
            &headers(&[
                ("x-rate-limit-rules", "Ip"),
                ("x-rate-limit-ip", "5:5:60"),
                ("x-rate-limit-ip-state", "6:5:60"),
            ]),
            now,
        );
        assert!(r2.blocked_for(now).is_some());
    }
}
