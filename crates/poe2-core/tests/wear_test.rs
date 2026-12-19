use poe2_core::wear::{check_wear, CharacterStats, WearStatus};
use poe2_core::{model::Requirements, parse_item};

fn me(level: u32) -> CharacterStats {
    CharacterStats {
        level: Some(level),
        ..Default::default()
    }
}

fn req(level: Option<u32>, int: Option<u32>) -> Requirements {
    Requirements {
        level,
        int,
        ..Default::default()
    }
}

#[test]
fn too_low_level_is_blocked() {
    let c = check_wear(&req(Some(41), None), &me(40));
    assert_eq!(c.status, WearStatus::Blocked);
    assert!(
        c.reasons.iter().any(|r| r.contains("41")),
        "{:?}",
        c.reasons
    );
}

#[test]
fn without_typed_attributes_the_client_mark_decides() {
    let r = req(Some(33), Some(54));
    let c = check_wear(&r, &me(40));
    assert_eq!(c.status, WearStatus::Ok);
    assert!(
        c.reasons.iter().any(|r| r.contains("게임")),
        "{:?}",
        c.reasons
    );
    let mut s = me(40);
    s.int = Some(20);
    assert_eq!(check_wear(&r, &s).status, WearStatus::Blocked);
    s.int = Some(54);
    assert_eq!(check_wear(&r, &s).status, WearStatus::Ok);
}

#[test]
fn unknown_level_is_unsure() {
    let c = check_wear(&req(Some(33), None), &CharacterStats::default());
    assert_eq!(c.status, WearStatus::Unsure);
}

#[test]
fn no_requirements_is_wearable() {
    assert_eq!(check_wear(&req(None, None), &me(1)).status, WearStatus::Ok);
}

#[test]
fn unmet_mark_from_the_client_blocks() {
    let item = parse_item(
        "아이템 종류: 갑옷\n아이템 희귀도: 희귀\nX\n조끼\n--------\n요구 사항: 레벨 33, 54 (unmet) 지능\n--------\n아이템 레벨: 40\n",
    )
    .unwrap();
    assert_eq!(item.requirements.unmet, ["int"]);
    let c = check_wear(&item.requirements, &me(40));
    assert_eq!(c.status, WearStatus::Blocked);
}
