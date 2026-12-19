//! Follows a game start that runs in hidden windows: when to show a window
//! because the player is needed, and when the start is over.

use std::time::{Duration, Instant};
use tauri::Url;

/// Nothing happening for this long means a page is waiting for the player.
const STALL: Duration = Duration::from_secs(20);
/// How long the game may take to appear after the starter was opened.
const LAUNCH_WAIT: Duration = Duration::from_secs(90);
const GIVE_UP: Duration = Duration::from_secs(600);

#[derive(Debug, PartialEq, Eq)]
pub enum Step {
    Wait,
    Reveal,
    Running,
    CheckLauncher,
    Stop,
}

pub struct Watch {
    /// Tells a newer press of the button apart from an older one.
    pub generation: u64,
    pub confirm_pc: bool,
    /// The window that loaded a page last.
    pub label: String,
    revealed: bool,
    starting: bool,
    since: Instant,
    quiet_since: Instant,
}

impl Watch {
    pub fn new(generation: u64, confirm_pc: bool, now: Instant) -> Self {
        Self {
            generation,
            confirm_pc,
            label: "portal".into(),
            revealed: false,
            starting: false,
            since: now,
            quiet_since: now,
        }
    }

    pub fn activity(&mut self, label: &str, now: Instant) {
        self.label = label.into();
        self.quiet_since = now;
    }

    pub fn starter_for_game(&mut self, now: Instant) {
        self.starting = true;
        self.quiet_since = now;
    }

    pub fn step(&mut self, game_running: bool, now: Instant) -> Step {
        let quiet = now.saturating_duration_since(self.quiet_since);
        if game_running {
            Step::Running
        } else if now.saturating_duration_since(self.since) >= GIVE_UP {
            Step::Stop
        } else if self.starting {
            if quiet >= LAUNCH_WAIT {
                Step::CheckLauncher
            } else {
                Step::Wait
            }
        } else if !self.revealed && quiet >= STALL {
            self.revealed = true;
            Step::Reveal
        } else {
            Step::Wait
        }
    }
}

/// Pages that are known to wait for the player as soon as they load.
pub fn needs_player(url: &Url, confirm_pc: bool) -> bool {
    match url.host_str() {
        // The password form; the remembered-account list is under it.
        Some("accounts.kakao.com") => url.path().trim_end_matches('/') == "/login",
        Some("security-center.kakaogames.com") => !confirm_pc,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(start: Instant, secs: u64) -> Instant {
        start + Duration::from_secs(secs)
    }

    #[test]
    fn a_stalled_start_shows_the_window_once() {
        let t = Instant::now();
        let mut w = Watch::new(1, false, t);
        w.activity("portal-popup-1", at(t, 5));
        assert_eq!(w.step(false, at(t, 24)), Step::Wait);
        assert_eq!(w.step(false, at(t, 25)), Step::Reveal);
        assert_eq!(w.step(false, at(t, 26)), Step::Wait);
        assert_eq!(w.label, "portal-popup-1");
    }

    #[test]
    fn after_the_starter_the_game_is_awaited_without_showing_pages() {
        let t = Instant::now();
        let mut w = Watch::new(1, false, t);
        w.starter_for_game(at(t, 3));
        assert_eq!(w.step(false, at(t, 60)), Step::Wait);
        assert_eq!(w.step(false, at(t, 93)), Step::CheckLauncher);
        assert_eq!(w.step(true, at(t, 94)), Step::Running);
    }

    #[test]
    fn it_gives_up_after_ten_minutes() {
        let t = Instant::now();
        let mut w = Watch::new(1, false, t);
        w.activity("portal", at(t, 599));
        assert_eq!(w.step(false, at(t, 600)), Step::Stop);
    }

    #[test]
    fn password_form_and_manual_pc_check_need_the_player() {
        let need = |url: &str, confirm| needs_player(&url.parse().unwrap(), confirm);
        assert!(need("https://accounts.kakao.com/login/?x=1", true));
        assert!(!need("https://accounts.kakao.com/login/simple/", true));
        assert!(need("https://security-center.kakaogames.com/auth", false));
        assert!(!need("https://security-center.kakaogames.com/auth", true));
        assert!(!need("https://pathofexile2.kakaogames.com/main", false));
    }
}
