//! Reads the player's level and class from the game's log file.
//!
//! Only level-up lines are looked at. Everything else in the log (chat
//! included) is skipped and never kept.

use std::collections::BTreeMap;
use std::io::{Read, Seek, SeekFrom};
use std::path::PathBuf;

use poe2_core::wear::CharacterStats;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq)]
pub struct LevelUp {
    pub name: String,
    pub class: String,
    pub level: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Candidate {
    pub name: String,
    pub class: String,
    pub level: u32,
    /// Level-ups seen for this name; the player's own characters have the most.
    pub ups: u32,
}

/// Parses `... ] : <name>(<class>) 님이 <N>레벨이 되었습니다.`
///
/// The system message starts right after the log prefix with ": ". A chat line
/// has its channel mark or sender there instead, so it never matches.
pub fn parse_level_line(line: &str) -> Option<LevelUp> {
    let (_, message) = line.split_once("] ")?;
    let body = message
        .strip_prefix(": ")?
        .trim_end()
        .strip_suffix("레벨이 되었습니다.")?;
    let (who, level) = body.rsplit_once(" 님이 ")?;
    let (name, class) = who.strip_suffix(')')?.split_once('(')?;
    if name.is_empty() || name.contains([' ', ':']) {
        return None;
    }
    Some(LevelUp {
        name: name.to_string(),
        class: class.to_string(),
        level: level.parse().ok()?,
    })
}

/// Reads the log once, then only what was added since.
pub struct LogReader {
    path: PathBuf,
    offset: u64,
    seen: BTreeMap<String, Candidate>,
}

impl LogReader {
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            offset: 0,
            seen: BTreeMap::new(),
        }
    }

    pub fn poll(&mut self) -> std::io::Result<()> {
        let mut file = std::fs::File::open(&self.path)?;
        let len = file.metadata()?.len();
        if len < self.offset {
            // Emptied or replaced: start over.
            self.offset = 0;
            self.seen.clear();
        }
        file.seek(SeekFrom::Start(self.offset))?;
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes)?;
        // Keep a line the game is still writing for the next poll.
        let Some(end) = bytes.iter().rposition(|&b| b == b'\n') else {
            return Ok(());
        };
        for line in String::from_utf8_lossy(&bytes[..=end]).lines() {
            let Some(up) = parse_level_line(line) else {
                continue;
            };
            let c = self
                .seen
                .entry(up.name.clone())
                .or_insert_with(|| Candidate {
                    name: up.name,
                    class: up.class.clone(),
                    level: up.level,
                    ups: 0,
                });
            c.class = up.class;
            c.level = up.level;
            c.ups += 1;
        }
        self.offset += end as u64 + 1;
        Ok(())
    }

    /// Most level-ups first.
    pub fn candidates(&self) -> Vec<Candidate> {
        let mut all: Vec<_> = self.seen.values().cloned().collect();
        all.sort_by(|a, b| b.ups.cmp(&a.ups).then_with(|| a.name.cmp(&b.name)));
        all
    }
}

/// What the player chose. The log has no attributes, so they are typed in.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CharacterSettings {
    pub name: Option<String>,
    pub str: Option<u32>,
    pub dex: Option<u32>,
    pub int: Option<u32>,
    /// Game folder, when the registry does not have it.
    pub game_folder: Option<String>,
}

/// `None` until the player has chosen a character that the log knows.
pub fn stats_for(settings: &CharacterSettings, seen: &[Candidate]) -> Option<CharacterStats> {
    let name = settings.name.as_deref()?;
    let me = seen.iter().find(|c| c.name == name)?;
    Some(CharacterStats {
        level: Some(me.level),
        str: settings.str,
        dex: settings.dex,
        int: settings.int,
    })
}

pub fn log_path(settings: &CharacterSettings) -> Option<PathBuf> {
    let folder = match &settings.game_folder {
        Some(f) => PathBuf::from(f),
        None => PathBuf::from(installed_folder()?),
    };
    Some(folder.join("logs").join("KakaoClient.txt"))
}

/// The Kakao client records where it is installed.
#[cfg(windows)]
fn installed_folder() -> Option<String> {
    #[link(name = "advapi32")]
    extern "system" {
        fn RegGetValueW(
            key: isize,
            sub_key: *const u16,
            value: *const u16,
            flags: u32,
            kind: *mut u32,
            data: *mut u16,
            bytes: *mut u32,
        ) -> i32;
    }
    const HKEY_CURRENT_USER: isize = 0x8000_0001_u32 as i32 as isize;
    const RRF_RT_REG_SZ: u32 = 2;
    let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let sub_key = wide("Software\\KakaoGames\\POE2");
    let value = wide("InstallPath");
    let mut data = [0u16; 1024];
    let mut bytes = std::mem::size_of_val(&data) as u32;
    // SAFETY: the strings are NUL-terminated and `bytes` is the size of `data`.
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            sub_key.as_ptr(),
            value.as_ptr(),
            RRF_RT_REG_SZ,
            std::ptr::null_mut(),
            data.as_mut_ptr(),
            &mut bytes,
        )
    };
    if status != 0 {
        return None;
    }
    let end = data.iter().position(|&c| c == 0).unwrap_or(data.len());
    Some(String::from_utf16_lossy(&data[..end]))
}

#[cfg(not(windows))]
fn installed_folder() -> Option<String> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    const LINE: &str =
        "2026/12/19 22:09:21 123456 3ef232c0 [INFO Client 4242] : Hunter(위치헌터) 님이 40레벨이 되었습니다.\r\n";

    fn temp(name: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("poe2-log-{}-{name}", std::process::id()));
        let _ = std::fs::remove_file(&p);
        p
    }

    fn append(p: &PathBuf, s: &[u8]) {
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(p)
            .unwrap()
            .write_all(s)
            .unwrap();
    }

    fn up(name: &str, level: u32) -> String {
        LINE.replace("Hunter", name)
            .replace("40레벨", &format!("{level}레벨"))
    }

    #[test]
    fn wearability_needs_a_chosen_character_that_is_in_the_log() {
        let seen = vec![Candidate {
            name: "Hunter".into(),
            class: "위치헌터".into(),
            level: 40,
            ups: 2,
        }];
        let mut settings = CharacterSettings::default();
        assert_eq!(stats_for(&settings, &seen), None);
        settings.name = Some("Gone".into());
        assert_eq!(stats_for(&settings, &seen), None);
        settings.name = Some("Hunter".into());
        settings.int = Some(20);
        let me = stats_for(&settings, &seen).unwrap();
        assert_eq!((me.level, me.int, me.str), (Some(40), Some(20), None));
    }

    #[test]
    fn reads_a_level_up_line() {
        let l = parse_level_line(LINE.trim_end()).unwrap();
        assert_eq!(
            (l.name.as_str(), l.class.as_str(), l.level),
            ("Hunter", "위치헌터", 40)
        );
    }

    #[test]
    fn chat_that_imitates_a_level_up_is_ignored() {
        for prefix in ["#", "$", "%", "&", "@From "] {
            let line = format!(
                "2026/12/19 22:09:21 1 a [INFO Client 1] {prefix}someone: : Fake(위치헌터) 님이 99레벨이 되었습니다."
            );
            assert_eq!(parse_level_line(&line), None, "{prefix}");
        }
    }

    #[test]
    fn half_written_line_is_read_once_complete() {
        let p = temp("half");
        let bytes = LINE.as_bytes();
        // Split inside a Korean character.
        let cut = LINE.find('위').unwrap() + 1;
        append(&p, &bytes[..cut]);
        let mut r = LogReader::new(p.clone());
        r.poll().unwrap();
        assert!(r.candidates().is_empty());
        append(&p, &bytes[cut..]);
        r.poll().unwrap();
        assert_eq!(r.candidates()[0].level, 40);
        assert_eq!(r.candidates()[0].class, "위치헌터");
        std::fs::remove_file(p).unwrap();
    }

    #[test]
    fn most_level_ups_come_first_and_a_shorter_file_is_read_again() {
        let p = temp("order");
        append(&p, up("Friend", 39).as_bytes());
        append(&p, up("Hunter", 39).as_bytes());
        append(&p, up("Hunter", 40).as_bytes());
        let mut r = LogReader::new(p.clone());
        r.poll().unwrap();
        r.poll().unwrap();
        let c = r.candidates();
        assert_eq!(
            (c[0].name.as_str(), c[0].level, c[0].ups),
            ("Hunter", 40, 2)
        );
        assert_eq!(c[1].name, "Friend");

        std::fs::write(&p, up("New", 2)).unwrap();
        r.poll().unwrap();
        assert!(r
            .candidates()
            .iter()
            .any(|c| c.name == "New" && c.level == 2));
        std::fs::remove_file(p).unwrap();
    }
}
