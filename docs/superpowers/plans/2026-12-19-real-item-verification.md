# Real Item Verification Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 한국 클라이언트에서 복사한 실제 반지·목걸이를 파서가 빠짐없이 읽게 한다.

**Architecture:** 실제 원문을 fixture로 고정하고, 한 개의 엄격한 테스트가 드러내는 차이를 `parser.rs`의 라벨과 `mod_catalog.json`의 `ko` 템플릿에서 고친다. 구조는 바꾸지 않는다.

**Tech Stack:** Rust (poe2-core), Tauri 2, SvelteKit, pnpm

**Spec:** `docs/superpowers/specs/2026-12-19-real-item-verification-design.md`

## Global Constraints

- fixture 원문은 게임에서 복사한 그대로 저장한다. 손으로 고치거나 지어내지 않는다.
- 범위는 반지·목걸이 5~10개. 부위 확장, 화면 다듬기, 가중치 조정, 시세 실사이트 검증은 하지 않는다.
- 실제 원문으로 확인하지 않은 문구는 "확인됨"으로 적지 않는다(`provisionalKo`는 남은 추정 템플릿이 있으면 `true` 유지).
- 작업 브랜치 `verify-real-items`. push하지 않는다.

## Review Focus

- 고급 복사(Ctrl+Alt+C): 접두/접미 헤더와 롤 범위가 읽혀야 한다 → Task 2에서 최소 2개 수집, Task 3 테스트.
- 타락·퀄리티·룬 홈이 있는 아이템: 상태 줄이 옵션으로 섞이지 않아야 한다 → Task 3의 `unknown_lines` 검사.
- 사전에 없는 옵션: 버리지 않고 `Unknown`으로 남아야 한다 → 기존 `ring_unknown_mods` 테스트 유지.
- 한국어 문구를 바꾼 뒤 영어 아이템이 깨지지 않아야 한다 → 기존 `en` 테스트 전체 통과.
- 반지·목걸이가 아닌 아이템: 점수를 내지 않아야 한다 → 기존 `boots_unsupported` 테스트 유지.

---

### Task 1: 개발 환경과 기준선

**Files:** 없음

- [ ] **Step 1:** Visual Studio C++ Build Tools와 rustup 설치 확인. 새 셸에서 `cargo --version`이 버전을 출력한다.
- [ ] **Step 2:** `cargo test -p poe2-core -p poe2-llm -p poe2-market` → 전부 통과.
- [ ] **Step 3:** `apps/desktop`에서 `pnpm install --frozen-lockfile`, `pnpm check`, `pnpm build` → 오류 0.
- [ ] **Step 4:** `cargo test -p poe2-gear-advisor` → 통과. 실패가 있으면 고치기 전에 보고한다.

### Task 2: 실제 원문 수집 (플레이어 작업 필요)

**Files:**
- Create: `crates/poe2-core/tests/fixtures/ko/real/*.txt`

**Interfaces:**
- Produces: `ko/real/` 아래의 반지·목걸이 원문 5~10개.

- [ ] **Step 1:** 플레이어가 아이템을 Ctrl+C(2개 이상은 Ctrl+Alt+C)하고, 복사할 때마다 다음을 실행해 저장한다: `Get-Clipboard -Raw | Set-Content -NoNewline crates/poe2-core/tests/fixtures/ko/real/<이름>.txt`
- [ ] **Step 2:** 파일이 5개 이상이고 한글이 깨지지 않았는지 확인한다.
- [ ] **Step 3:** 커밋 `Add real Korean ring and amulet fixtures`

### Task 3: 파서와 사전 수정

**Files:**
- Modify: `crates/poe2-core/src/parser.rs`, `crates/poe2-core/data/mod_catalog.json`
- Test: `crates/poe2-core/tests/real_ko_test.rs`

**Interfaces:**
- Consumes: Task 2의 `ko/real/*.txt`, `poe2_core::parse_item(&str) -> Result<Item, ParseError>`

- [ ] **Step 1: 실패하는 테스트 작성** `real_ko_items_are_fully_read`: `ko/real/`의 모든 파일에 대해

```rust
assert_eq!(item.locale, Locale::Ko, "{path:?}");
assert!(matches!(item.slot.as_deref(), Some("ring" | "amulet")), "{path:?}");
assert!(item.item_level.is_some(), "{path:?}");
assert!(item.unknown_lines.is_empty(), "{path:?}: {:?}", item.unknown_lines);
let unread: Vec<_> = item.mods.iter().filter(|m| m.canonical_stat_id.is_none()).map(|m| &m.text).collect();
assert!(unread.is_empty(), "{path:?}: {unread:?}");
```

파일이 0개면 실패하도록 개수도 검사한다. 고급 복사 파일은 `affix`가 있는 옵션이 1개 이상인지 검사한다.

- [ ] **Step 2:** `cargo test -p poe2-core --test real_ko_test` → FAIL. 출력된 줄이 수정 목록이다.
- [ ] **Step 3:** 라벨·표기는 `parser.rs`, 옵션 문구는 `mod_catalog.json`의 `templates.ko`에서 고친다. 새 stat은 기존 항목과 같은 필드를 쓰고 `sourceRef`에 `real-ko-item`을 적는다. 고유 아이템 설명문처럼 `unknown_lines`가 정상인 경우는 그 파일만 테스트에서 명시적으로 예외 처리한다.
- [ ] **Step 4:** `cargo test -p poe2-core` → 전부 PASS. `cargo fmt --all --check`, `cargo clippy -p poe2-core --all-targets -- -D warnings` → 통과.
- [ ] **Step 5:** 커밋 `Read real Korean ring and amulet text`

### Task 4: 게임과 함께 확인

**Files:**
- Modify: `README.md`, 필요 시 `apps/desktop/src-tauri/src/launcher.rs`

- [ ] **Step 1:** `apps/desktop`에서 `pnpm tauri dev`로 앱을 띄운다.
- [ ] **Step 2:** 게임을 켠 상태에서 플레이어와 확인한다: 프로세스 이름, '준비됨' 전환, Alt+D 표시, 자동 갱신, 보더리스에서 보이는지, 게임 종료 시 숨김.
- [ ] **Step 3:** 프로세스 이름이 기본 목록과 다르면 테스트를 먼저 추가하고 `launcher.rs`를 고친다.
- [ ] **Step 4:** README의 "미검증" 항목을 확인한 결과대로 갱신하고 커밋한다.
