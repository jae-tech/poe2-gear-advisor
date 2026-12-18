# POE2 Gear Advisor (가칭)

기획서 v0.8 기준 1·2A단계의 Rust 도메인 코어입니다. Tauri, 네트워크, 클립보드, 파일 접근이 전혀 없는 crate라서 데스크톱 앱과 분리해 테스트할 수 있습니다.

## Windows에서 실행 (게임 없이 테스트)

준비물(처음 한 번): [Rust](https://rustup.rs) (설치 중 Visual Studio C++ Build Tools 안내가 나오면 설치), [Node.js 22 LTS](https://nodejs.org), `npm i -g pnpm`. WebView2는 Windows 11에 기본 포함입니다.

```
git clone https://github.com/jae-tech/poe2-gear-advisor
cd poe2-gear-advisor/apps/desktop
pnpm install
pnpm tauri dev
```

처음 빌드는 Rust 의존성 때문에 몇 분 걸립니다. 창이 뜨면:

1. **"수동으로 오버레이 준비"** 또는 **"게임 실행 중인 것으로 가정 (모의)"** 를 켭니다. 둘 다 꺼져 있으면 핫키는 아무 일도 하지 않습니다.
2. **샘플 아이템** 버튼을 눌러 클립보드에 복사합니다.
3. 아무 창에서나 **Alt+D**를 누르면 오버레이가 왼쪽 위에 뜹니다. 위쪽 막대("끌어서 이동")를 끌어 옮길 수 있고, 닫을 때의 위치를 기억합니다. **Esc**나 ✕로 닫습니다(Esc는 오버레이에 포커스가 있을 때). 저장된 위치가 연결된 모니터 밖이면 무시하고 기본 위치로 뜹니다.
4. 직접 복사한 아이템(POE2에서 Ctrl+C한 텍스트)도 같은 방식으로 감정됩니다. 앱 아래쪽 입력칸에 붙여넣어도 됩니다.

핫키 한 번에 클립보드를 읽고, 아이템 형식이 아니면 아무것도 표시하지 않습니다.

**자동 갱신 (기획서 v0.8 원칙의 변경, 2026-12-18 jae 승인):** 오버레이가 떠 있는 동안에만 0.4초마다 클립보드를 확인해, 새 내용이 아이템 텍스트일 때 결과를 갱신합니다. 오버레이가 닫혀 있으면 클립보드를 전혀 읽지 않습니다. 키 입력은 보내지 않으며 Ctrl+C는 플레이어가 직접 누릅니다. 런처의 체크박스로 끌 수 있습니다(기본 켜짐). 기획서의 '핫키 1회당 1회 읽기'와 '클립보드 감시 없음' 항목은 '오버레이 표시 중에만 감시'로 바꿔 읽어야 합니다. GGG 정책상 문제가 없는지는 공개 전에 다시 확인해야 합니다. Alt+D가 다른 프로그램과 겹치면 런처에 '등록 실패'가 표시됩니다(핫키 변경 UI는 후속 작업).

설치 파일: `pnpm tauri build` (NSIS 설치 프로그램, 코드 서명 없음).

## 구성

```
Cargo.toml                    # Cargo workspace
apps/desktop/                 # SvelteKit SPA (src/) + Tauri 2 셸 (src-tauri/)
  src/routes/                 # / 런처, /overlay 오버레이, /settings
  src-tauri/src/lib.rs        # 핫키 1회 클립보드 읽기, 창, 커맨드
  src-tauri/src/state.rs      # 오버레이/게임 감지 상태 (모의 모드)
crates/poe2-core/
  src/model.rs                # Item, Mod, Requirements 등 DTO (serde, camelCase)
  src/parser.rs               # 복사 텍스트 → Item (한/영, 고급 복사 Ctrl+Alt+C 지원)
  src/catalog.rs              # 옵션 템플릿(#) → canonical stat id
  src/compare.rs              # Build Fit Engine: 후보 vs 장착 장비 (스탯 차이, 목표 미달 경고)
  src/value.rs                # Item Value Engine (빌드·시세와 무관한 자체 감정)
  data/mod_catalog.json       # 반지·목걸이 우선 옵션 사전 25종
  data/value_rules.json       # 빌드 유형 6종, 시너지/상충 규칙 (가설 값)
  tests/fixtures/{en,ko}/     # 아이템 원문 fixture
  tests/fixtures_test.rs      # 파서·감정 통합 테스트
  tests/properties.rs         # proptest: 패닉 없음, 줄 누락 없음, 점수 범위
  examples/assess.rs          # fixture 하나를 파싱·감정해 JSON 출력
```

## 실행

```
cargo test
cargo run -p poe2-core --example assess -- crates/poe2-core/tests/fixtures/en/ring_advanced_copy.txt
```

## 파서

- 줄바꿈 정규화 → `--------` 구분 → 헤더(종류, 희귀도, 이름, 베이스) → 줄마다 메타/속성/옵션/미확인 분류.
- `(implicit)`, `(rune)`, `(crafted)` 등 표기와 고급 복사의 `{ Prefix Modifier "..." (Tier: 3) }` 헤더, `+84(80-89)` 롤 범위를 읽습니다.
- 사전에 없는 옵션은 버리지 않고 `ModKind::Unknown`, 신뢰도 Low로 남깁니다. 숫자 없는 줄은 `unknownLines`에 남습니다.

## 감정 엔진

- 빌드 유형별 0~100점 = 옵션 품질 30% + 유효 옵션 30% + 시너지 25% + 베이스 적합 15% (기획서의 초기 가설).
- 희귀 아이템, 확인됨, 지원 슬롯(반지·목걸이)일 때만 점수를 냅니다. 인식 못 한 옵션이 1/3을 넘으면 점수를 생략하고 '판단 보류'입니다.
- 등급 A≥80, B≥65, C≥45, D. 65점 이상이면 판매/보관 검토, 30점 미만이고 미확인 줄이 없을 때만 상점 처분 후보입니다.
- 규칙이 검증 전 가설이라 신뢰도는 최대 '중간'으로 제한합니다. 감정 점수는 가격이 아니며 결과에는 항상 `시세 미확인`이 붙습니다.

## 장비 비교 (2B)

- 같은 슬롯 그룹(`ring1`/`ring2` → `ring`)만 비교하고, 다르면 `compatible: false`.
- 지원 스탯만 합산하며 두 값 옵션은 평균으로 계산합니다. 인식 못 한 줄은 `unsupported`에 남깁니다.
- 프로필의 목표치(예: 화염 저항)는 등록한 장비 합계 기준이며 캐릭터 최종 수치가 아니라고 결과에 표시합니다.
- 점수는 옵션별 차이를 사전의 기준값으로 나눠 단위를 맞춘 뒤 사용자 가중치를 곱해 더합니다. 최종 DPS·저항은 계산하지 않습니다.
- 아직 없음: 쌍수/양손 충돌, 로컬 vs 글로벌 모드 구분, 무기 장착 요건(힘·민첩·지능) 검사.

## 아직 검증되지 않은 것

- **한국어 표기**: 라벨(`아이템 종류:`, `요구 사항:` 등), 옵션 문구, 베이스 이름, `(내재)` 같은 표기는 임시 추정입니다. 실제 한국어 클라이언트에서 복사한 원문으로 바꿔야 합니다.
- **옵션 사전 수치**: `referenceMax`는 품질 추정용 휴리스틱이며 게임 티어 데이터가 아닙니다.
- **가중치·임계값**: 지원 유형별 검증 샘플 30개 이상 수동 리뷰 후 조정합니다.
- **영어 fixture**: 형식은 POE2 복사 텍스트를 따랐지만 아이템 자체는 가상의 예시입니다.

## 앱 단계의 한계 (현재)

- 게임 감지는 **모의 모드만** 구현했습니다. 실제 프로세스 감지는 0A단계에서 실제 PC의 프로세스 이름을 확인한 뒤 추가합니다.
- '공식 게임 시작', 지정 PC 확인 자동화, 로컬 LLM, 빌드/장비 화면은 아직 없습니다.
- Tailwind·shadcn-svelte는 아직 쓰지 않고 plain CSS입니다. IPC 타입은 `src/lib/types.ts`에 손으로 맞춰 두었습니다(Specta 도입 검토).
- 독점 전체화면에서는 오버레이가 안 보일 수 있습니다. 보더리스 창모드 기준이며 실제 검증은 Windows에서 필요합니다.
