//! Launcher helpers: the official-page allowlist and game process matching.
//!
//! The app never logs in for the player and never reads game data. It opens the
//! official web page, in the default browser or in an app window where the
//! player signs in themselves, and, if enabled, checks the OS process list for
//! the game's executable name.

/// Only these registrable domains (and their subdomains) can be opened.
pub const ALLOWED_DOMAINS: &[&str] =
    &["daum.net", "kakaogames.com", "kakao.com", "pathofexile.com"];

/// Executable names to look for by default. NOT VERIFIED on a real PC: the
/// Korean client may share a name between PoE1 and PoE2. Editable in the UI.
pub const DEFAULT_PROCESS_NAMES: &[&str] = &[
    "PathOfExile2_KG.exe",
    "PathOfExile2.exe",
    "PathOfExile_KG.exe",
    "PathOfExile.exe",
    "PathOfExileSteam.exe",
];

/// Accepts `https://host/...` where host is an allowlisted domain.
pub fn validate_official_url(url: &str) -> Result<String, String> {
    let url = url.trim();
    let rest = url
        .strip_prefix("https://")
        .ok_or("https:// 로 시작하는 주소만 사용할 수 있습니다.")?;
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    if authority.is_empty() || authority.contains('@') || authority.contains('\\') {
        return Err("주소 형식이 올바르지 않습니다.".into());
    }
    let host = authority
        .split(':')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    let ok = ALLOWED_DOMAINS
        .iter()
        .any(|d| host == *d || host.ends_with(&format!(".{d}")));
    if ok {
        Ok(url.to_string())
    } else {
        Err(format!(
            "허용된 공식 도메인이 아닙니다 ({}). 호스트: {host}",
            ALLOWED_DOMAINS.join(", ")
        ))
    }
}

/// The official page used when the player has not saved another one.
pub const DEFAULT_PORTAL_URL: &str = "https://poe2.kakaogames.com";

/// Where the in-app sign-in window may go: official pages, and the link that
/// hands over to the Kakao game starter.
pub fn portal_allows(url: &str) -> bool {
    url == "about:blank"
        || url.starts_with("kakaogamesstarter:")
        || validate_official_url(url).is_ok()
}

/// Starts a program the way Explorer would, so Windows can ask for elevation.
#[cfg(windows)]
pub fn run_program(path: &std::path::Path) -> Result<(), String> {
    use std::os::windows::ffi::OsStrExt;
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
    let wide = |s: &std::ffi::OsStr| s.encode_wide().chain([0]).collect::<Vec<u16>>();
    let file = wide(path.as_os_str());
    let directory = wide(path.parent().map(|p| p.as_os_str()).unwrap_or_default());
    let open = wide(std::ffi::OsStr::new("open"));
    // SAFETY: the strings are NUL-terminated and outlive the call.
    let code = unsafe {
        ShellExecuteW(
            0,
            open.as_ptr(),
            file.as_ptr(),
            std::ptr::null(),
            directory.as_ptr(),
            1,
        )
    };
    // Above 32 means it started.
    if code > 32 {
        Ok(())
    } else {
        Err(format!("실행하지 못했습니다 (코드 {code})."))
    }
}

#[cfg(not(windows))]
pub fn run_program(_path: &std::path::Path) -> Result<(), String> {
    Err("Windows에서만 지원합니다.".into())
}

pub fn parse_process_names(input: &str) -> Vec<String> {
    input
        .split([',', '\n', ';'])
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

pub fn any_running<'a>(running: impl IntoIterator<Item = &'a str>, wanted: &[String]) -> bool {
    running
        .into_iter()
        .any(|r| wanted.iter().any(|w| w.eq_ignore_ascii_case(r)))
}

/// Names that look like they could be the game, to help the player find the
/// real executable name while the game is running.
pub fn looks_like_poe<'a>(names: impl IntoIterator<Item = &'a str>) -> Vec<String> {
    let mut out: Vec<String> = names
        .into_iter()
        .filter(|n| {
            let l = n.to_ascii_lowercase();
            l.contains("pathofexile") || l.contains("poe")
        })
        .map(str::to_string)
        .collect();
    out.sort();
    out.dedup();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allows_official_domains_and_subdomains() {
        assert!(validate_official_url("https://pathofexile2.game.daum.net/").is_ok());
        assert!(validate_official_url("https://www.pathofexile.com/").is_ok());
        assert!(validate_official_url("https://DAUM.net:443/x?y=1").is_ok());
    }

    #[test]
    fn rejects_lookalikes_and_bad_schemes() {
        for bad in [
            "http://daum.net/",
            "https://evildaum.net/",
            "https://daum.net.evil.com/",
            "https://daum.net@evil.com/",
            "https://evil.com/?u=daum.net",
            "javascript:alert(1)",
            "file:///C:/Windows",
            "https://",
            "",
        ] {
            assert!(validate_official_url(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn portal_window_stays_on_official_pages_and_the_starter() {
        for ok in [
            "https://poe2.kakaogames.com/main",
            "https://accounts.kakao.com/login?continue=x",
            "https://logins.daum.net/accounts",
            "kakaogamesstarter://launch?token=abc",
            "about:blank",
        ] {
            assert!(portal_allows(ok), "{ok}");
        }
        for bad in [
            "https://kakaogames.com.evil.com/",
            "http://kakao.com/",
            "file:///C:/Windows",
            "javascript:alert(1)",
            "steam://run/1",
        ] {
            assert!(!portal_allows(bad), "{bad}");
        }
    }

    #[test]
    fn process_matching_ignores_case() {
        let wanted = parse_process_names("PathOfExile2.exe, pathofexile_kg.exe\n");
        assert_eq!(wanted.len(), 2);
        assert!(any_running(["explorer.exe", "PATHOFEXILE_KG.EXE"], &wanted));
        assert!(!any_running(["explorer.exe"], &wanted));
    }

    #[test]
    fn finds_candidate_names() {
        let found = looks_like_poe([
            "a.exe",
            "PathOfExile_KG.exe",
            "PathOfExile_KG.exe",
            "poe-trade.exe",
        ]);
        assert_eq!(found, ["PathOfExile_KG.exe", "poe-trade.exe"]);
    }
}
