//! Overlay and game-detection state, kept separate from the item input path.
//!
//! "Ready" only means the hotkey is allowed to do one clipboard read. Game
//! detection never reads the clipboard, the screen or any game data.

use crate::launcher::DEFAULT_PROCESS_NAMES;
use serde::{Deserialize, Serialize};
use std::sync::Mutex;

pub const DEFAULT_HOTKEY: &str = "Alt+Q";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum OverlayState {
    Disabled,
    Ready,
    Visible,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum GameMode {
    /// Development: the UI toggle says whether the game is "running".
    Mock,
    /// Looks for the game's executable name in the OS process list. Nothing else.
    Real,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppStatus {
    pub overlay_state: OverlayState,
    pub game_mode: GameMode,
    pub game_running: bool,
    pub hotkey: String,
    pub hotkey_registered: bool,
    pub auto_refresh: bool,
    pub process_names: Vec<String>,
    pub launcher_url: Option<String>,
    pub trade_url: Option<String>,
}

#[derive(Debug)]
pub struct Inner {
    pub game_mode: GameMode,
    pub mock_game_running: bool,
    pub manual_ready: bool,
    pub overlay_visible: bool,
    pub hotkey_registered: bool,
    /// While the overlay is visible, watch the clipboard and refresh on a new item.
    pub auto_refresh: bool,
    /// Last clipboard text seen while the overlay was visible.
    /// Clipboard sequence number seen last; `None` while not watching.
    pub last_clipboard_seq: Option<u32>,
    pub process_names: Vec<String>,
    pub launcher_url: Option<String>,
    pub trade_url: Option<String>,
    /// Set by the process monitor while in `Real` mode.
    pub real_game_running: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HotkeyAction {
    /// Nothing is ready: do not even read the clipboard.
    Ignore,
    /// Read the clipboard and show the result.
    Show,
    /// The overlay is up: close it.
    Hide,
}

pub struct AppState(pub Mutex<Inner>);

impl AppState {
    pub fn new() -> Self {
        Self(Mutex::new(Inner {
            game_mode: GameMode::Mock,
            mock_game_running: false,
            manual_ready: false,
            overlay_visible: false,
            hotkey_registered: false,
            auto_refresh: true,
            last_clipboard_seq: None,
            process_names: DEFAULT_PROCESS_NAMES
                .iter()
                .map(|s| s.to_string())
                .collect(),
            launcher_url: None,
            trade_url: None,
            real_game_running: false,
        }))
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}

impl Inner {
    pub fn game_running(&self) -> bool {
        match self.game_mode {
            GameMode::Mock => self.mock_game_running,
            GameMode::Real => self.real_game_running,
        }
    }

    pub fn overlay_state(&self) -> OverlayState {
        if self.overlay_visible {
            OverlayState::Visible
        } else if self.game_running() || self.manual_ready {
            OverlayState::Ready
        } else {
            OverlayState::Disabled
        }
    }

    pub fn hotkey_action(&self) -> HotkeyAction {
        match self.overlay_state() {
            OverlayState::Disabled => HotkeyAction::Ignore,
            OverlayState::Ready => HotkeyAction::Show,
            OverlayState::Visible => HotkeyAction::Hide,
        }
    }

    /// Whether the clipboard holds a new copy that should be read. Only
    /// watches while the overlay is ready or showing and auto-show is on.
    pub fn clipboard_changed(&mut self, seq: u32) -> bool {
        if !self.auto_refresh || self.overlay_state() == OverlayState::Disabled {
            self.last_clipboard_seq = None;
            return false;
        }
        self.last_clipboard_seq
            .replace(seq)
            .is_some_and(|last| last != seq)
    }

    pub fn status(&self) -> AppStatus {
        AppStatus {
            overlay_state: self.overlay_state(),
            game_mode: self.game_mode,
            game_running: self.game_running(),
            hotkey: DEFAULT_HOTKEY.to_string(),
            hotkey_registered: self.hotkey_registered,
            auto_refresh: self.auto_refresh,
            process_names: self.process_names.clone(),
            launcher_url: self.launcher_url.clone(),
            trade_url: self.trade_url.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fresh() -> Inner {
        AppState::new().0.into_inner().unwrap()
    }

    #[test]
    fn a_new_copy_is_read_even_while_the_overlay_is_closed() {
        let mut s = fresh();
        s.manual_ready = true;
        // Whatever was on the clipboard before watching started is not shown.
        assert!(!s.clipboard_changed(7));
        assert!(!s.clipboard_changed(7));
        assert!(s.clipboard_changed(8));
    }

    #[test]
    fn copies_are_ignored_when_not_ready_or_switched_off() {
        let mut s = fresh();
        assert!(!s.clipboard_changed(1));
        assert!(!s.clipboard_changed(2));
        s.manual_ready = true;
        // Becoming ready must not replay an earlier copy.
        assert!(!s.clipboard_changed(3));
        s.auto_refresh = false;
        assert!(!s.clipboard_changed(4));
        s.auto_refresh = true;
        assert!(!s.clipboard_changed(5));
        assert!(s.clipboard_changed(6));
    }

    #[test]
    fn hotkey_toggles_the_overlay() {
        let mut s = fresh();
        assert_eq!(s.hotkey_action(), HotkeyAction::Ignore);
        s.manual_ready = true;
        assert_eq!(s.hotkey_action(), HotkeyAction::Show);
        s.overlay_visible = true;
        assert_eq!(s.hotkey_action(), HotkeyAction::Hide);
    }

    #[test]
    fn disabled_until_game_or_manual_ready() {
        let mut s = fresh();
        assert_eq!(s.overlay_state(), OverlayState::Disabled);
        assert_eq!(s.hotkey_action(), HotkeyAction::Ignore);
        s.mock_game_running = true;
        assert_eq!(s.overlay_state(), OverlayState::Ready);
        assert_ne!(s.hotkey_action(), HotkeyAction::Ignore);
        s.mock_game_running = false;
        s.manual_ready = true;
        assert_ne!(s.hotkey_action(), HotkeyAction::Ignore);
    }

    #[test]
    fn auto_refresh_defaults_on_and_is_reported() {
        let s = fresh();
        assert!(s.auto_refresh);
        assert!(s.status().auto_refresh);
    }

    #[test]
    fn visible_overrides_ready() {
        let mut s = fresh();
        s.manual_ready = true;
        s.overlay_visible = true;
        assert_eq!(s.overlay_state(), OverlayState::Visible);
    }

    #[test]
    fn real_mode_ignores_the_mock_toggle() {
        let mut s = fresh();
        s.game_mode = GameMode::Real;
        s.mock_game_running = true;
        assert!(!s.game_running());
        s.real_game_running = true;
        assert!(s.game_running());
        assert_eq!(s.overlay_state(), OverlayState::Ready);
    }
}
