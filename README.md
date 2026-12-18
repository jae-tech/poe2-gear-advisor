# POE2 Gear Advisor (가칭)

기획서 v0.8 기준 1·2A단계의 Rust 도메인 코어입니다. Tauri, 네트워크, 클립보드, 파일 접근이 전혀 없는 crate라서 데스크톱 앱과 분리해 테스트할 수 있습니다.

## 구성

```
Cargo.toml                    # Cargo workspace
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
