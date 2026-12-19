//! One-press game start: presses the start buttons in the sign-in window.
//!
//! The player signs in themselves and the window keeps that session. The app
//! never handles the password, and runs nothing on the sign-in pages or on the
//! security center (trusted-PC check).

use tauri::Url;

const HOME_HOST: &str = "pathofexile2.kakaogames.com";
/// The popup the home page's start button opens.
const START_HOST: &str = "pubsvc.kakaogames.com";
const START_PATH: &str = "/gamestart/poe2.html";

/// What is still allowed to run for the latest press of the start button.
#[derive(Default)]
pub struct AutoStart {
    home_left: u8,
    popup_left: u8,
}

impl AutoStart {
    /// The first try may only lead to signing in, so each page gets another.
    pub fn armed() -> Self {
        Self {
            home_left: 2,
            popup_left: 3,
        }
    }

    /// The script to run on a page that just loaded, if any.
    pub fn script_for(&mut self, url: &Url) -> Option<String> {
        if url.scheme() != "https" {
            return None;
        }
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
            _ => None,
        }
    }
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
      document.title = "pga:start button not found";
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
            "https://accounts.kakao.com/login",
            "https://member.kakaogames.com/login",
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
    fn nothing_runs_until_the_button_is_pressed() {
        assert_eq!(script(&mut AutoStart::default(), HOME), None);
    }
}
