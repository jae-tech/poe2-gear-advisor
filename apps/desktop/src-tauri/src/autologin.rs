//! One-press game start: the scripts run in the sign-in window.
//!
//! The password goes only into `https://accounts.kakao.com/login`, and is
//! tried once per press so a wrong password cannot lock the account. Extra
//! checks (captcha, two-step, trusted-PC) are left to the player.

use serde::{Deserialize, Serialize};
use tauri::Url;

const LOGIN_HOST: &str = "accounts.kakao.com";
const HOME_HOST: &str = "poe2.kakaogames.com";

/// Kept only in the Windows Credential Manager.
#[derive(Clone, Serialize, Deserialize)]
pub struct Login {
    pub id: String,
    pub password: String,
}

/// What is still allowed to run for the latest press of the start button.
#[derive(Default)]
pub struct AutoStart {
    logins_left: u8,
    starts_left: u8,
}

impl AutoStart {
    /// One login, and two start presses: the first may only lead to the login
    /// page, so the button is pressed again after signing in.
    pub fn armed() -> Self {
        Self {
            logins_left: 1,
            starts_left: 2,
        }
    }

    /// The script to run on a page that just loaded, if any.
    pub fn script_for(&mut self, url: &Url, login: Option<&Login>) -> Option<String> {
        if url.scheme() != "https" {
            return None;
        }
        match url.host_str()? {
            LOGIN_HOST if url.path() == "/login" || url.path().starts_with("/login/") => {
                let login = login?;
                self.logins_left = self.logins_left.checked_sub(1)?;
                Some(login_script(login))
            }
            HOME_HOST => {
                self.starts_left = self.starts_left.checked_sub(1)?;
                Some(start_script())
            }
            _ => None,
        }
    }
}

/// Runs `body` every half second until it returns true, for up to 20 seconds,
/// and only while the page is still on `host`.
fn waiting(host: &str, body: &str) -> String {
    format!(
        r#"(() => {{
  let tries = 0;
  const visible = (e) => e && e.getClientRects().length > 0;
  const timer = setInterval(() => {{
    if (location.hostname !== "{host}" || ++tries > 40) return clearInterval(timer);
    if ((() => {{ {body} }})()) clearInterval(timer);
  }}, 500);
}})();"#
    )
}

fn login_script(login: &Login) -> String {
    // A JSON string is a valid JavaScript string literal.
    let id = serde_json::Value::from(login.id.as_str()).to_string();
    let password = serde_json::Value::from(login.password.as_str()).to_string();
    waiting(
        LOGIN_HOST,
        &format!(
            r#"
    const pw = [...document.querySelectorAll('input[type=password]')].find(visible);
    const form = pw && pw.form;
    const user = form && [...form.querySelectorAll('input[name=loginId], input[type=email], input[type=text]')].find(visible);
    const submit = form && form.querySelector('button[type=submit], input[type=submit]');
    if (!user || !submit) return false;
    const set = (input, value) => {{
      Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set.call(input, value);
      input.dispatchEvent(new Event('input', {{ bubbles: true }}));
    }};
    set(user, {id});
    set(pw, {password});
    setTimeout(() => submit.click(), 300);
    return true;"#
        ),
    )
}

fn start_script() -> String {
    waiting(
        HOME_HOST,
        r#"
    const label = (e) => (e.innerText || e.getAttribute('aria-label') || e.querySelector('img')?.alt || '').replace(/\s+/g, '');
    const button = [...document.querySelectorAll('a, button, [role=button]')]
      .find((e) => visible(e) && /^(PoE2)?게임시작(하기)?$/i.test(label(e)));
    if (!button) return false;
    button.click();
    return true;"#,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOGIN: &str = "https://accounts.kakao.com/login/?continue=x";
    const HOME: &str = "https://poe2.kakaogames.com/main";

    fn login() -> Login {
        Login {
            id: "me@example.com".into(),
            password: "a\"b\\c</script>".into(),
        }
    }

    fn script(auto: &mut AutoStart, url: &str) -> Option<String> {
        auto.script_for(&url.parse().unwrap(), Some(&login()))
    }

    #[test]
    fn password_goes_only_to_the_kakao_login_page() {
        for url in [
            "http://accounts.kakao.com/login",
            "https://accounts.kakao.com.evil.com/login",
            "https://accounts.kakao.com/weblogin/other",
            "https://kakao.com/login",
            HOME,
        ] {
            let s = script(&mut AutoStart::armed(), url).unwrap_or_default();
            assert!(!s.contains("me@example.com"), "{url}");
        }
    }

    #[test]
    fn login_is_tried_once_with_the_password_escaped() {
        let mut auto = AutoStart::armed();
        let s = script(&mut auto, LOGIN).unwrap();
        assert!(s.contains(r#""a\"b\\c</script>""#), "{s}");
        assert!(s.contains("location.hostname !== \"accounts.kakao.com\""));
        assert_eq!(script(&mut auto, LOGIN), None);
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
        let mut auto = AutoStart::default();
        assert_eq!(script(&mut auto, LOGIN), None);
        assert_eq!(script(&mut auto, HOME), None);
    }
}
