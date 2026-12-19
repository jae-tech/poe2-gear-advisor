//! One-press game start: presses the game-start button in the sign-in window.
//!
//! The player signs in themselves and the window keeps that session. The app
//! never handles the password and runs nothing on the sign-in pages.

use tauri::Url;

const HOME_HOST: &str = "pathofexile2.kakaogames.com";

/// What is still allowed to run for the latest press of the start button.
#[derive(Default)]
pub struct AutoStart {
    starts_left: u8,
}

impl AutoStart {
    /// Two presses: the first may only lead to the login page, so the button is
    /// pressed again after the player signs in.
    pub fn armed() -> Self {
        Self { starts_left: 2 }
    }

    /// The script to run on a page that just loaded, if any.
    pub fn script_for(&mut self, url: &Url) -> Option<String> {
        if url.scheme() != "https" || url.host_str()? != HOME_HOST {
            return None;
        }
        self.starts_left = self.starts_left.checked_sub(1)?;
        Some(start_script())
    }
}

/// Looks for the button every half second, for up to 20 seconds, and only
/// while the page is still the official one.
fn start_script() -> String {
    format!(
        r#"(() => {{
  let tries = 0;
  const visible = (e) => e.getClientRects().length > 0;
  const label = (e) => (e.innerText || e.getAttribute('aria-label') || e.querySelector('img')?.alt || '').replace(/\s+/g, '');
  const timer = setInterval(() => {{
    if (location.hostname !== "{HOME_HOST}" || ++tries > 40) {{
      document.title = "pga:start button not found";
      return clearInterval(timer);
    }}
    const button = [...document.querySelectorAll('a, button, [role=button]')]
      .find((e) => visible(e) && /^(PoE2)?게임시작(하기)?$/i.test(label(e)));
    if (!button) return;
    clearInterval(timer);
    document.title = "pga:start button pressed";
    button.click();
  }}, 500);
}})();"#
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOME: &str = "https://pathofexile2.kakaogames.com/main";

    fn script(auto: &mut AutoStart, url: &str) -> Option<String> {
        auto.script_for(&url.parse().unwrap())
    }

    #[test]
    fn nothing_runs_on_sign_in_or_other_pages() {
        for url in [
            "https://accounts.kakao.com/login",
            "https://logins.daum.net/accounts",
            "http://pathofexile2.kakaogames.com/main",
            // Landing page: it has no start button and must not use up a press.
            "https://poe2.kakaogames.com/",
            "https://poe2.kakaogames.com.evil.com/",
        ] {
            assert_eq!(script(&mut AutoStart::armed(), url), None, "{url}");
        }
    }

    #[test]
    fn start_is_pressed_again_only_once_after_signing_in() {
        let mut auto = AutoStart::armed();
        assert!(script(&mut auto, HOME).unwrap().contains("게임"));
        assert!(script(&mut auto, HOME).is_some());
        assert_eq!(script(&mut auto, HOME), None);
    }

    #[test]
    fn nothing_runs_until_the_button_is_pressed() {
        assert_eq!(script(&mut AutoStart::default(), HOME), None);
    }
}
