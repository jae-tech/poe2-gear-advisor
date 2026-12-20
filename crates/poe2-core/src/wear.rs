//! Can this character wear the item?

use serde::{Deserialize, Serialize};

use crate::model::Requirements;

/// What is known about the player's character. `None` means unknown.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CharacterStats {
    pub level: Option<u32>,
    pub str: Option<u32>,
    pub dex: Option<u32>,
    pub int: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum WearStatus {
    Ok,
    Blocked,
    /// Nothing is known to be short, but something could not be checked.
    Unsure,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WearCheck {
    pub status: WearStatus,
    pub reasons: Vec<String>,
}

pub fn check_wear(req: &Requirements, me: &CharacterStats) -> WearCheck {
    let mut short = Vec::new();
    let mut unknown = Vec::new();
    let mut by_client = Vec::new();
    for (key, label, need, have) in [
        ("level", "레벨", req.level, me.level),
        ("str", "힘", req.str, me.str),
        ("dex", "민첩", req.dex, me.dex),
        ("int", "지능", req.int, me.int),
    ] {
        let Some(need) = need else { continue };
        // The client's own mark reflects the character right now.
        if req.unmet.iter().any(|u| u == key) {
            short.push(format!("{label} {need} 부족 (게임 표시)"));
            continue;
        }
        match have {
            Some(have) if have >= need => {}
            Some(have) => short.push(format!("{label} {need} 필요 (현재 {have})")),
            // The client would have marked it if it were short.
            None if key != "level" => {
                by_client.push(format!("{label} {need}: 게임에 부족 표시 없음"))
            }
            None => unknown.push(format!("{label} {need}: 현재 값을 몰라 확인 필요")),
        }
    }
    let status = if !short.is_empty() {
        WearStatus::Blocked
    } else if !unknown.is_empty() {
        WearStatus::Unsure
    } else {
        WearStatus::Ok
    };
    short.extend(unknown);
    short.extend(by_client);
    WearCheck {
        status,
        reasons: short,
    }
}
