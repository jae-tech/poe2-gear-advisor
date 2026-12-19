//! One-press game start: presses the start buttons in the sign-in window.
//!
//! The app also opens the starter link itself, after the button was pressed
//! and a limited number of times, so no browser prompt is shown for it.
//!
//! When Kakao already remembers the account, the two sign-in buttons are
//! pressed too. The app never handles the password, never touches the password
//! form. On the security center it does nothing unless the player switched on
//! confirming the PC-information notice; registering a PC and identity checks
//! always stay with the player.

use tauri::Url;

const HOME_HOST: &str = "pathofexile2.kakaogames.com";
/// The popup the home page's start button opens.
const START_HOST: &str = "pubsvc.kakaogames.com";
const START_PATH: &str = "/gamestart/poe2.html";
/// Shown after the trusted-PC check, with the last start button.
const DONE_PATH: &str = "/securitycenter/completed.html";
const MEMBER_HOST: &str = "member.kakaogames.com";
/// Kakao's list of remembered accounts.
const KAKAO_HOST: &str = "accounts.kakao.com";
const SECURITY_HOST: &str = "security-center.kakaogames.com";

/// What is still allowed to run for the latest press of the start button.
#[derive(Default)]
pub struct AutoStart {
    home_left: u8,
    popup_left: u8,
    member_left: u8,
    simple_left: u8,
    security_left: u8,
    done_left: u8,
    /// The page that loaded last is the security center.
    on_security: bool,
    /// Starter links the app may still open itself.
    launches_left: u8,
}

impl AutoStart {
    /// The first try may only lead to signing in, so each page gets another.
    pub fn armed() -> Self {
        Self {
            home_left: 2,
            popup_left: 3,
            member_left: 2,
            simple_left: 2,
            security_left: 0,
            done_left: 1,
            on_security: false,
            launches_left: 2,
        }
    }

    /// Also confirm the trusted-PC service's notice that it collects PC data.
    pub fn confirming_pc(mut self, on: bool) -> Self {
        self.security_left = u8::from(on);
        self
    }

    /// The starter link opened now is the PC check's, not the game's.
    pub fn on_security(&self) -> bool {
        self.on_security
    }

    /// The starter link was opened. Outside the PC check that starts the game,
    /// so nothing is left to press; pressing again would start it twice.
    ///
    /// True if the app should hand this link to the starter itself. A browser
    /// opens a second one only after a real click, so scripted presses cannot
    /// get through on their own.
    pub fn starter_opened(&mut self) -> bool {
        let Some(left) = self.launches_left.checked_sub(1) else {
            return false;
        };
        self.launches_left = left;
        if !self.on_security {
            *self = Self::default();
        }
        true
    }

    /// The script to run on a page that just loaded, if any.
    pub fn script_for(&mut self, url: &Url) -> Option<String> {
        if url.scheme() != "https" {
            return None;
        }
        self.on_security = url.host_str() == Some(SECURITY_HOST);
        match url.host_str()? {
            HOME_HOST => {
                self.home_left = self.home_left.checked_sub(1)?;
                // An intro layer can cover the button.
                Some(press(
                    HOME_HOST,
                    "#layerIntro.on .btn_today, #layerIntro.on .btn_close",
                    &[".btn_start"],
                ))
            }
            START_HOST if url.path() == START_PATH => {
                self.popup_left = self.popup_left.checked_sub(1)?;
                Some(press(
                    START_HOST,
                    "",
                    &[".btn-start-game", "span.btn_g", ".popup__link--confirm"],
                ))
            }
            START_HOST if url.path() == DONE_PATH => {
                self.done_left = self.done_left.checked_sub(1)?;
                // Found by its label: its markup has not been seen.
                Some(press_labelled(START_HOST, "게임시작"))
            }
            MEMBER_HOST
                if url.path().trim_end_matches('/') == "/login"
                    && !url.query_pairs().any(|(key, _)| key == "code") =>
            {
                self.member_left = self.member_left.checked_sub(1)?;
                Some(press(
                    MEMBER_HOST,
                    "",
                    &["button.btn-common.btn-type--icon.btn-type__emph3"],
                ))
            }
            KAKAO_HOST if url.path().starts_with("/login/simple") => {
                self.simple_left = self.simple_left.checked_sub(1)?;
                Some(press(
                    KAKAO_HOST,
                    "",
                    &[".list_easy li:first-child a[role='button']"],
                ))
            }
            SECURITY_HOST => {
                self.security_left = self.security_left.checked_sub(1)?;
                Some(press(
                    SECURITY_HOST,
                    "",
                    &["[ganame=\"PC정보수집안내_확인_버튼\"]"],
                ))
            }
            _ => None,
        }
    }
}

/// Like [`press`], for a button known only by the words on it (spaces ignored).
fn press_labelled(host: &str, label: &str) -> String {
    format!(
        r#"(() => {{
  let tries = 0;
  const timer = setInterval(() => {{
    if (location.hostname !== "{host}" || ++tries > 40) {{
      document.title = "pga:no button found on {host}";
      return clearInterval(timer);
    }}
    const button = [...document.querySelectorAll('a, button, [role=button]')]
      .find((e) => e.getClientRects().length > 0 && e.innerText.replace(/\s+/g, '') === "{label}");
    if (!button) return;
    clearInterval(timer);
    document.title = "pga:pressed {label}";
    button.click();
  }}, 500);
}})();"#
    )
}

/// The starter link as it is passed to the registered program: nothing in it
/// may end the quoted argument of that program's command line.
pub fn handler_link(url: &Url) -> Option<String> {
    if url.scheme() != "kakaogamesstarter" {
        return None;
    }
    let mut link = String::new();
    for byte in url.as_str().bytes() {
        if byte.is_ascii_graphic() && byte != b'"' {
            link.push(char::from(byte));
        } else {
            link.push_str(&format!("%{byte:02X}"));
        }
    }
    Some(link)
}

/// Opens the link with the program Windows has registered for it.
#[cfg(windows)]
pub fn open_link(link: &str) -> bool {
    #[link(name = "shell32")]
    extern "system" {
        fn ShellExecuteW(
            window: isize,
            operation: *const u16,
            file: *const u16,
            parameters: *const u16,
            directory: *const u16,
            show: i32,
        ) -> isize;
    }
    let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let (operation, file) = (wide("open"), wide(link));
    const SHOW_NORMAL: i32 = 1;
    // SAFETY: both strings are NUL-terminated and outlive the call.
    let result = unsafe {
        ShellExecuteW(
            0,
            operation.as_ptr(),
            file.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            SHOW_NORMAL,
        )
    };
    result > 32
}

#[cfg(not(windows))]
pub fn open_link(_link: &str) -> bool {
    false
}

/// Every half second for up to 20 seconds, while the page is still on `host`:
/// closes what matches `dismiss`, then presses the first visible button.
fn press(host: &str, dismiss: &str, buttons: &[&str]) -> String {
    let buttons = serde_json::Value::from(buttons.to_vec()).to_string();
    let dismiss = serde_json::Value::from(dismiss).to_string();
    format!(
        r#"(() => {{
  let tries = 0;
  const visible = (e) => e && e.getClientRects().length > 0;
  const timer = setInterval(() => {{
    if (location.hostname !== "{host}" || ++tries > 40) {{
      document.title = "pga:no button found on {host}";
      return clearInterval(timer);
    }}
    if ({dismiss}) [...document.querySelectorAll({dismiss})].find(visible)?.click();
    for (const selector of {buttons}) {{
      const button = [...document.querySelectorAll(selector)].find(visible);
      if (!button) continue;
      clearInterval(timer);
      document.title = "pga:pressed " + selector;
      return button.click();
    }}
  }}, 500);
}})();"#
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOME: &str = "https://pathofexile2.kakaogames.com/main";
    const POPUP: &str = "https://pubsvc.kakaogames.com/gamestart/poe2.html?x=1";

    fn script(auto: &mut AutoStart, url: &str) -> Option<String> {
        auto.script_for(&url.parse().unwrap())
    }

    #[test]
    fn nothing_runs_on_sign_in_security_or_other_pages() {
        for url in [
            // The password form, and the return leg that carries a code.
            "https://accounts.kakao.com/login",
            "https://member.kakaogames.com/login?code=abc",
            "https://security-center.kakaogames.com/",
            "http://pathofexile2.kakaogames.com/main",
            "https://pathofexile2.kakaogames.com.evil.com/",
            "https://pubsvc.kakaogames.com/other.html",
            "https://poe2.kakaogames.com/",
        ] {
            assert_eq!(script(&mut AutoStart::armed(), url), None, "{url}");
        }
    }

    #[test]
    fn home_and_popup_press_their_own_buttons_a_limited_number_of_times() {
        let mut auto = AutoStart::armed();
        assert!(script(&mut auto, HOME).unwrap().contains(".btn_start"));
        assert!(script(&mut auto, HOME).is_some());
        assert_eq!(script(&mut auto, HOME), None);
        for _ in 0..3 {
            assert!(script(&mut auto, POPUP)
                .unwrap()
                .contains(".btn-start-game"));
        }
        assert_eq!(script(&mut auto, POPUP), None);
    }

    #[test]
    fn remembered_accounts_are_signed_in_without_a_password() {
        let member = "https://member.kakaogames.com/login?continue=x";
        let simple = "https://accounts.kakao.com/login/simple/?continue=x";
        let mut auto = AutoStart::armed();
        for (url, selector) in [(member, "btn-type__emph3"), (simple, ".list_easy")] {
            for _ in 0..2 {
                let s = script(&mut auto, url).unwrap();
                assert!(s.contains(selector), "{url}");
                assert!(!s.contains("password"));
            }
            // A sign-in that keeps coming back is left to the player.
            assert_eq!(script(&mut auto, url), None);
        }
        assert_eq!(script(&mut AutoStart::default(), simple), None);
    }

    #[test]
    fn the_trusted_pc_notice_is_confirmed_only_when_switched_on() {
        let url = "https://security-center.kakaogames.com/auth";
        assert_eq!(script(&mut AutoStart::armed(), url), None);
        let mut auto = AutoStart::armed().confirming_pc(true);
        let s = script(&mut auto, url).unwrap();
        // Only that notice's button, never a generic confirm.
        assert!(s.contains("PC정보수집안내_확인_버튼"));
        assert!(!s.contains("btn-confirm"));
        assert_eq!(script(&mut auto, url), None);
    }

    #[test]
    fn the_start_button_after_the_pc_check_is_pressed_once() {
        let url = "https://pubsvc.kakaogames.com/securitycenter/completed.html";
        let mut auto = AutoStart::armed();
        let s = script(&mut auto, url).unwrap();
        assert!(s.contains("게임시작"), "{s}");
        assert_eq!(script(&mut auto, url), None);
    }

    #[test]
    fn nothing_more_is_pressed_once_the_game_was_started() {
        let security = "https://security-center.kakaogames.com/auth";
        let mut auto = AutoStart::armed();
        // The PC check opens the starter too, before the game is started.
        script(&mut auto, security);
        assert!(auto.starter_opened());
        assert!(script(&mut auto, POPUP).is_some());
        assert!(auto.starter_opened());
        // Later links are left to the browser and its prompt.
        assert!(!auto.starter_opened());
        assert_eq!(script(&mut auto, HOME), None);
        assert_eq!(script(&mut auto, POPUP), None);
    }

    #[test]
    fn the_app_takes_the_starter_link_only_after_the_button_and_a_few_times() {
        assert!(!AutoStart::default().starter_opened());
        let mut auto = AutoStart::armed();
        script(&mut auto, "https://security-center.kakaogames.com/auth");
        assert!(auto.starter_opened());
        assert!(auto.starter_opened());
        assert!(!auto.starter_opened());
    }

    #[test]
    fn the_starter_link_cannot_add_arguments_of_its_own() {
        let url: Url = "kakaogamesstarter:abc%3D|x\" --y z".parse().unwrap();
        let link = handler_link(&url).unwrap();
        assert!(link.starts_with("kakaogamesstarter:abc%3D|x%22"), "{link}");
        assert!(!link.contains([' ', '"']), "{link}");
        assert_eq!(
            handler_link(&"https://kakaogames.com/".parse().unwrap()),
            None
        );
    }

    #[test]
    fn nothing_runs_until_the_button_is_pressed() {
        assert_eq!(script(&mut AutoStart::default(), HOME), None);
    }
}
