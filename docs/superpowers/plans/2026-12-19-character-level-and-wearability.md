# 캐릭터 읽기와 착용 가능 여부 (1단계) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: superpowers:executing-plans. Steps use checkbox syntax.

**Goal:** 게임 기록에서 내 레벨·직업을 읽고, 복사한 아이템의 착용 가능 여부를 보여 준다.

**Architecture:** 착용 판단은 `poe2-core`의 순수 함수, 기록 읽기는 데스크톱의 `character.rs`(줄 파싱과 증분 읽기), 화면은 런처 패널과 결과 카드.

**Spec:** `docs/superpowers/specs/2026-12-19-character-aware-advice-design.md`

## Global Constraints
- 기록 파일은 읽기만 한다. 저장하는 것은 이름·직업·레벨과 사용자가 입력한 능력치뿐이다. 다른 줄은 저장·전송·표시하지 않는다.
- 채팅 줄(`#`, `$`, `%`, `&`, `@`)은 레벨업으로 읽지 않는다.
- 내 캐릭터는 사용자가 고른다.

## Review Focus
- 채팅에 레벨업 문구를 흉내 낸 줄 → 무시.
- 게임이 줄을 쓰는 도중에 읽음 → 다음에 온전히 읽는다.
- 기록 파일이 비워지거나 교체됨 → 처음부터 다시 읽는다.
- 캐릭터 미선택·기록 없음 → 착용 표시를 생략하고 나머지는 그대로 동작.
- 요구치가 없는 아이템 → 착용 가능.

### Task 1: 착용 판단 (`crates/poe2-core/src/wear.rs`, `parser.rs`, `model.rs`)
**Produces:** `Requirements.unmet: Vec<String>`; `CharacterStats { level, str, dex, int: Option<u32> }`; `check_wear(&Requirements, &CharacterStats) -> WearCheck { status: WearStatus(Ok|Blocked|Unsure), reasons: Vec<String> }`
- [ ] 테스트: 레벨 부족 → Blocked, 능력치 미입력 → Unsure, `(unmet)` 표시 → Blocked, 요구치 없음 → Ok, 모두 충족 → Ok. 실패 확인.
- [ ] 구현, `cargo test -p poe2-core` 통과, 커밋.

### Task 2: 기록 읽기 (`apps/desktop/src-tauri/src/character.rs`)
**Produces:** `parse_level_line(&str) -> Option<LevelUp { name, class, level }>`; `LogReader::new(path)`, `poll(&mut self) -> std::io::Result<()>`, `candidates() -> Vec<Candidate { name, class, level, ups }>` (ups 내림차순)
- [ ] 테스트: 정상 줄, 채팅 흉내 줄 무시, 반쯤 쓰인 줄, 파일 축소 후 재읽기, 후보 정렬. 실패 확인.
- [ ] 구현, 통과, 커밋.

### Task 3: 앱 연결 (`lib.rs`, `+page.svelte`, `ResultCard.svelte`, `api.ts`, `types.ts`, `docs/decisions.md`, `README.md`)
**Produces:** commands `get_character() -> CharacterView`, `save_character(name, str, dex, int)`; `Assessment.wear: Option<WearCheck>`
- [ ] 게임 폴더는 레지스트리 `HKCU\Software\KakaoGames\POE2` `InstallPath`, 파일은 `logs\KakaoClient.txt`. 5초마다 증분 읽기. 설정은 `character.json`.
- [ ] 런처에 "내 캐릭터" 패널, 결과 카드에 착용 표시. 결정 기록과 README 갱신.
- [ ] `cargo test`, `clippy`, `pnpm check` 통과, 커밋. 앱에서 확인.
