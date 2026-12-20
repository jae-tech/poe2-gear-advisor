# POE2 보조 프로그램 개발 기획

> 원본: 작성자의 ChatGPT 스페이스 페이지. 2026-12-19에 본문 텍스트를 그대로 옮겼으며, 표와 그림의 서식은 빠져 있습니다.
> 현재 코드가 이 기획과 다르게 간 부분은 `../decisions.md`에 적습니다.

기획 초안 v0.9 · 2026-12-19 · 개인 개발 / Windows PC 우선

🎯

추천: POE2 Gear Advisor (가칭) — 통합 런처 + 인게임 플레이 보조. 게임 실행부터 오버레이 활성화까지 하나의 앱에서 관리하고, 노란색 희귀 아이템의 자체 가치·유효 옵션 조합·내 빌드 적합도를 감정한다. 지정 PC 확인 자동화도 목표 기능에 포함하며, 공식 인증·PC 확인과 개인정보 동의의 효력을 유지하고 공식 허용 범위를 확인한 뒤 활성화한다. GGG 공개 거래 이력과 poe.ninja의 허용된 시세 API, 타인 빌드를 목표로 등록·비교하는 기능을 P0에 포함한다. 실제 시세와 추정 가치는 구분한다. 타인 프로필 자동 가져오기는 별도 사용 허가가 확보된 경우에만 활성화한다.

1. 제품 목표와 차별화

최근 논의한 AI 아이템 감정, 빌드 코치, 거래소 가격 추적, 창고 관리, 액트 도우미, 파밍 수익 분석, 게임 통역 중 가장 반복적으로 사용하는 장비 판단에 집중한다. 이전에 논의한 오버레이와 클립보드 입력을 계승하되 공식 정책 때문에 자동 복사·지속 OCR·게임 메모리 접근은 제외한다.

대상: POE2를 플레이하면서 아이템 옵션과 가격을 해석하기 어려운 유저, 부캐 장비를 빠르게 교체하려는 유저.

핵심 흐름: 앱 실행 → 게임 시작 요청 → 공식 카카오 로그인·지정 PC 확인 → 공식 스타터 → 게임 실행 확인 → 오버레이 대기 활성화 → 노란색 아이템 획득 → 사용자가 게임 내 복사 입력 수행 → 앱에서 수동 단축키로 1회 읽기 → 자체 가치 감정 → 내 장비/목표 빌드 비교 → 지원 대상의 시세 조회 → 필요하면 거래소 직접 열기 → 사용자가 직접 결정.

목표: 브라우저와 빌드 계산기를 반복 전환하는 비용 줄이기. 게임 플레이 자체를 대신하지 않는다.

기존 도구:
Exiled Exchange 2는 가격 조회 오버레이,
Path of Building 2는 상세 오프라인 빌드 플래너다. 둘과 경쟁하는 범용 복제품보다는 한국어 옵션 가치 감정, 여러 빌드에서의 활용 가능성, 개인별 장비 교체 근거, 빠른 판단 UX로 차별화한다. 기존 도구의 존재가 개별 기능의 GGG 승인을 의미하지는 않는다.

통합 런처 벤치마킹 (2026-12-18)

NERDHEAD-lab / POE2-unofficial-launcher: Windows용 Electron·TypeScript 런처, POE1/2와 카카오게임즈·GGG standalone 지원, Steam 미지원. README는 원클릭 실행, 로그인·지정 PC 팝업 처리, 게임 상태 감지, 패치 도구·테마를 제공한다고 설명한다. AGPL-3.0. 코드 전체의 보안성·실제 동작·공식 승인 여부는 미검증.

NERDHEAD-lab / POE2-quick-launch-for-kakao: React·Vite·TypeScript 브라우저 확장, MIT. README는 게임 시작과 탭 관리, 보안 확인 팝업 자동화를 설명한다. 실제 보안성·동작·공식 승인 여부는 미검증.

벤치마킹 목표: 게임 진입 UX, 플랫폼 선택, 실행 상태 관리, 오류 처리, 런처와 오버레이 생명주기 통합을 참고하되 기존 UI/코드를 복제하지 않는다. AGPL 프로젝트 코드를 배포용 제품에 가져오기 전 적용 범위와 의무를 검토하고, MIT 코드 재사용 시 라이선스/저작권 고지를 지킨다. 지정 PC 확인 자동화는 별도 벤치마킹 및 개발 검증 대상으로 포함한다. 공식 지원/승인과 명시적 사용자 동의 없이 보안 확인을 생략하거나 자동 승인하지 않으며, UAC 우회·게임 파일 변경은 구현 제외한다. Rust/Tauri 기본 결정은 유지하고 UI는 SvelteKit SPA로 구성한다.

2. 기능 비교와 우선순위

실용성 = 실제 플레이 빈도·시간 절약·의사결정 효과 (5점이 높음). 난이도 = 구현·데이터 확보·패치 유지보수 비용 (5점이 어려움). 제재 위험은 정책에 근거한 정성적 평가이며 실제 제재 확률은 아니다.

기능

실용성 / 5

난이도 / 5

위험

우선순위

카카오 공식 실행 연동·오버레이 자동 대기

5

3

낮음~중간¹

P0

내장 브라우저 통합 로그인 UX

4

4

중간¹

조건부 PoC

지정 PC 확인 자동화

5

4

중간~높음²

P0 조건부 개발 (공식 허용 검증 게이트)

새로운 로그인/MFA/본인 인증 자동 승인

2

5

높음²

제외

아이템 텍스트 파싱·옵션 해석

5

2

낮음¹

P0

희귀 아이템 옵션 가치 감정

5

4

낮음¹

P0

장비 비교 (저항, 생명력, 공격 등)

5

3

낮음¹

P0

빌드 목표·적합도 평가

5

3

낮음¹

P0

공식 거래소 열기·검색 조건 정리

5

2

낮음¹

P0

독립 창 오버레이

5

3

낮음~중간¹

P0

로컬 LLM Provider 및 AI 옵션 설명 (Ollama/llama.cpp)

5

3

낮음~중간¹

P0 선택 기능

Claude/OpenAI 및 외부 클라우드 API

4

3

중간¹

P2 고도화 (후속 기획)

Claude Code·Codex CLI/SDK 연동

4

4

중간¹

P2 고도화 (조건부)

GGG 공개 화폐 거래 이력

4

3

낮음¹

P0

poe.ninja 화폐·재료·유니크 시세

5

3

낮음¹

P0 (캐시 프록시 및 이용 정책 준수)

다른 사람의 공유 빌드 가져오기·목표 비교

5

4

낮음¹

P0 (허용된 파일·코드)

poe.ninja 공개 프로필 링크 등록/열람

5

2

낮음¹

P0

계정명·캐릭터명 기반 타인 프로필 자동 가져오기

5

4

높음²

P2 조건부 (명시적 허가 후)

희귀 장비 자동 시세 산출

5

5

높음²

보류

상세 DPS/패시브 시뮬레이터

4

5

낮음¹

P2

수동 파밍 수익 기록

3

2

낮음¹

P2

액트 체크리스트·사전

3

2

낮음¹

P2

수동 스크린샷 OCR·통역

3

4

중간¹

P2

창고 자동 동기화

4

5

높음²

보류

¹ 명시적 사용자 조작, 공개되거나 직접 제공한 데이터, 독립 앱, 정책 준수를 전제로 한 상대평가다. ² 정식 기능·API 접근 권한이 확인되지 않은 상태에서 비공개 엔드포인트와 게임 데이터를 자동 수집하면 위험하다. 시세 조회 전체가 금지되는 것은 아니다.

우선순위 결정: P0 = 통합 런처(공식 로그인/스타터 연결·실행 상태·오버레이 대기) + 파싱 + 희귀 아이템 자체 가치 감정(대표 기능) + 장비 비교 + 빌드 프로필 및 사용자 선택 공유 빌드 가져오기·목표 비교 + GGG/poe.ninja 시세 Provider(허용 범위) + 거래 검색 보조 + 표시 UI. P0에는 로컬 LLM Provider 인터페이스와 Ollama/llama.cpp LAN 연결만 선택 기능으로 구현한다. 초기 개발·검증·배포에는 클라우드 AI 및 CLI/SDK 에이전트 구현, 인증 UI, 의존성 설치를 포함하지 않는다. P1 = 가격·사용자 기록 고도화, 검증된 수요 데이터가 있는 경우 감정 규칙 개선. 타인 캐릭터 자동 동기화는 poe.ninja 운영자 또는 GGG의 명시적 허용 경로 확보 후 P2에서 검토한다. P2 = Claude/OpenAI 공식 API, 외부 호환 API, 공식 사용 범위가 확인된 Claude Code/Codex CLI·SDK 어댑터 및 고급 제작 분석·빌드·정보 기능. 고도화 시 별도 계획 수립. 지정 PC 확인 자동화는 P0 런처의 명시적 목표로 개발 계획 및 PoC에 포함한다. 실제 서비스에 대한 자동 처리는 카카오의 공식 지원·승인과 사용자 동의 범위를 확인한 경우에만 활성화하며, 검증 미통과 시 수동 승인으로 대체한다. 새로운 로그인/MFA/본인 인증 자동화는 제외한다. 자동 희귀 장비 시세 수집은 허용된 데이터 확보 전까지 보류.

3. 이용약관과 제재 리스크

GGG 공식 이용약관 7조는 승인 없이 클라이언트/데이터 수정, 자동화·봇, 서버 과부하, 비인가 접속, 정보 추출, 역공학 등을 제한한다. 17조에 따라 계정 접근 제한/종료 및 IP 차단 가능성이 있고 22조는 API 정책과 제한 준수를 요구한다. 공식 Developer Docs의 Third-Party Policy는 독립 실행형 앱을 조건부 허용하며 게임/게임 파일과 상호작용하는 앱에 강한 제재를 명시한다. 위반 시 개발자와 사용자 모두 영향을 받을 수 있다.

구현 행동

정책 해석 및 결정

공식 카카오 홈페이지/스타터 이용

조건부 진행. 사용자 직접 로그인 및 PC 정보 수집 동의, 인증정보는 앱에 저장하지 않음

OS 수준 실행 상태 확인

조건부 진행. 프로세스 존재/종료 등 최소 정보만 활용; 메모리·핸들 검사·후킹 없음

등록된 지정 PC 확인 자동화

P0 조건부 개발. 공식적으로 허용된 확인 흐름과 명시적 사용자 동의 범위에서만 적용; 인증 또는 개인정보 수집 동의가 새로 필요하면 공식 UI에서 사용자 직접 확인

새로운 로그인/MFA/본인 인증, PC 등록·변경 자동 승인 및 UAC 우회

제외. 인증 요청 ID·쿠키·토큰 수집/재사용 금지

사용자가 직접 Ctrl+C → 별도 앱 수동 핫키로 클립보드 1회 읽기

조건부 진행. 사용자에게 읽기 목적·범위 고지. 백그라운드 감시 금지

독립 always-on-top 창에 분석 표시

조건부 진행. 게임 렌더러 후킹·인젝션 없이 OS 창만 사용

사용자가 직접 화면 캡처 → 1회 OCR

후순위. 매 수동 키 입력당 1회만 읽기, 이미지 보관/전송은 명시적 동의

타이머·화면 변화·로그 변화에 반응해 입력 실행

금지 범위로 취급, 미구현

자동 키 입력·매크로

정책상 수동 호출, 고정 기능, 게임 상호작용 1회 조건이 있으나 본 프로젝트는 게임 입력 전송 자체를 제외

자동 구매·귓속말·아이템 이동·스킬/포션 입력

제외. 플레이·거래는 사용자가 직접 수행

메모리 읽기, DLL 주입, 패킷 분석, 클라이언트·게임 파일 변조

제외. 공식 정책상 엄격한 금지 및 계정 종료 위험

비공개 거래 API 역공학·웹 스크래핑·세션 쿠키 재사용

제외. 문서화된 자원 또는 별도 명시적 승인만 사용

로컬 LLM 설명

초기 P0, 조건부. 사용자 요청/설정 범위에서 구조화된 아이템·평가 결과만 제공, 게임 계정/인증/개인정보 제외, 추론 결과로 게임 조작·자동 거래 금지

외부 클라우드 LLM 및 CLI/SDK 에이전트

P2 고도화 전용, 초기 구현 제외. 조건부. 허용된 인증, 도구 비활성·격리 및 취소 검증, 제3자 사용자 구독 세션 중계 금지

공식 API·사용자 제공 내보내기

조건부. 범위·권한·요청 제한·개인정보 준수

poe.ninja 문서화된 Economy API

P0 조건부. 공개 범위, 캐시 프록시, 식별 User-Agent 및 요청량 제한 준수

poe.ninja 타인 프로필 링크 열람·공유 빌드 수동 가져오기

P0. 공개 링크는 기본 브라우저에서 열고 사용자가 제공한 허용 파일·코드만 파싱; 비공개 프로필 존중

poe.ninja Builds/Profiles/Character 내부 API 및 자동 스크래핑

미승인 시 제외. 기술적 접근 가능성이 사용 허가를 의미하지 않음; 운영자 명시 허가와 개인정보 조건 확보 후 별도 검토

⚠️

정책상 저위험은 제재 면제 보장이 아니다. 공개 전에 GGG의 최신 규정 재확인 및 필요한 서면 허가를 받고, 불명확한 기능은 기본 OFF 또는 제거한다. 우회 방법을 구현하지 않는다.

4. 시세·게임 데이터 전략

2026-12-19 확인 기준 공식 API 레퍼런스는 POE2 데이터 지원이 제한적이고 새로운 OAuth 앱 등록도 현재 처리하지 않는다고 안내한다. 문서 외 내부 사이트 API 역공학은 허용되지 않으므로 MVP에 자동 희귀 장비 가격 수집을 넣지 않는다. 다만 poe.ninja 공개 Economy API는 화폐·재료·유니크 시세의 제3자 사용을 허용하므로 P0 시세 Provider로 도입한다. Builds/Profiles/Character 등 비경제 API는 외부 사용이 허용되지 않는다.

데이터

입력·출처

출시 결정

아이템 원문 / 장착 장비

사용자가 제공한 복사 텍스트

P0, 로컬 저장 선택

옵션 티어·베이스·제작 규칙

공개적으로 제공되고 사용·재배포 조건을 확인한 자료, 사용자 제공 샘플, 수동 큐레이션

P0 제한된 장비 유형 지원; 패치별 관리

옵션 수요·빌드별 가중치

사용자/전문가 수동 규칙, 승인된 공개 자료

P0 추정치만; 검증된 시장 수요와 분리

빌드 목표

사용자가 직접 입력: 유형, 주력 스킬, 우선 옵션, 목표치

P0

희귀 장비 호가

공식 거래 웹사이트를 직접 열고 사용자가 확인·필요시 가격 기록

P0; 자동 추출 없음

화폐 거래 이력

GGG 공개 Currency Exchange API의 poe2 realm, 시간별 집계

P0; 현재 시간대 미제공

화폐·제작 재료·유니크 추정 시세

poe.ninja 공개 Economy API

P0; 캐시 프록시 및 정책 준수, 데이터 지연 표시

캐릭터·리그 데이터

GGG OAuth 계정 캐릭터·리그·랭킹 API

신규 등록/권한 확보 후; Ladder는 랭킹 정보이며 임의 타인의 상세 장비 API는 공개 문서상 없음

타인 프로필

poe.ninja 공개 프로필 URL, 사용자 제공 공유 빌드

P0 링크 열람·허용 파일 가져오기; 자동 조회는 별도 허가 후

창고 데이터

공식 Account/Public Stashes 문서가 POE1 전용임을 확인

POE2 자동 창고 미구현

빌드 파일

공식 Build Planner .build / PoB 공유 코드·파일 또는 수동 입력

P0 우선 포맷 PoC, 호환·라이선스 검증 후 지원; 전체 DPS 시뮬레이션은 P2

시세 처리 설계

거래소 보조: 아이템 이름·베이스·희귀도·옵션 수치·리그를 복사 가능한 체크리스트로 만든다. 거래소 링크는 사람이 확인·검색할 목적으로만 여는 공식 웹페이지로 연결한다. URL/검색 조건 자동 작성은 공개 지원 형식 검증 후만 허용한다.

비교 가격이 수동으로 입력되면 통화, 표본 개수, 리그, 조회 시각, 최저/중앙 호가를 명시한다. 매물 호가는 체결가와 다르고 표본 부족 및 유사도 낮으면 ‘판단 보류’로 표시한다.

화폐 이력은 시간 단위 종가라고 오인하지 않도록 공식 제공 ratio 범위와 거래량을 표시한다. 리그별·통화쌍별 구분, 이전 시간대 갱신, 출처와 데이터 시각 명시. 현재 시세로 표현하지 않는다.

게임 데이터 관련 네트워크 요청은 허용된 문서화 자원만 allowlist. 공개/인증 API 구분, 요구되는 User-Agent, 동적 X-Rate-Limit 헤더, Retry-After, 캐시·중복 제거·요청 중단. 401/403 재시도 금지, 429 준수, 제한 우회 금지. 인증이 필요하거나 정책상 조건이 불명확하면 제공하지 않는다. LLM 연결은 별도의 사용자 설정 endpoint와 공식 Provider allowlist·권한·비용 정책을 적용하며 거래 데이터 허용 정책과 분리한다.

P0 시장 데이터 Provider 설계

GGG 공개 원천: GET https://web.poecdn.com/api/currency-exchange/poe2/{id} — 시간별 거래 집계, next_change_id 커서, 거래량·교환 비율 범위. 첫 요청/최신 커서 관리 및 시간 경계 이후 갱신, 필요 리그만 저장. 현재 시간대 데이터는 제공되지 않는다. 공식 레퍼런스.

poe.ninja 공개 문서의 POE2 Economy 경로만 사용: /poe2/api/economy/leagues, /poe2/api/economy/exchange/current/overview?league=...&type=..., /poe2/api/economy/stash/current/item/overview?league=...&type=.... 화폐·재료·유니크 카테고리, 리그 기준 통화의 추정 가치·거래량/매물 수·추이(제공 필드에 한함)를 정규화한다. 무작위 희귀 장비 가격이나 미지원 카테고리는 조회 대상으로 가정하지 않는다.

poe.ninja는 데스크톱 앱의 자체 백엔드 프록시를 권고한다. 별도 Rust 캐시 프록시(Axum 검토)를 선택 구성으로 두고, poe.ninja 요청은 그 경유로만 활성화한다. 개인용은 사용자 관리 LAN에서 운영 가능 여부를 검증하고, 배포 시 중앙 프록시를 사용한다. 앱은 GGG 공개 API 및 로컬 평가를 독립 지원하여 프록시 부재 시에도 핵심 기능이 동작한다. 프록시에는 계정 데이터·아이템 원문·LLM 요청을 보내지 않는다.

캐시는 리그·카테고리·출처별 키, ETag/If-None-Match, HTTP 캐시 헤더 준수, 동시 요청 병합, 실패 시 마지막 정상 데이터와 만료 표시. poe.ninja POE2 원천은 대략 시간 단위 갱신이므로 기본 60분 주기(헤더 및 정책 우선), 사용자 강제요청도 제한. 가격은 출처·데이터 기준시각(미제공 시 미확인)·조회시각·통화·매물 수·신뢰도를 표시하며 추정 호가/거래 이력을 구분한다.

poe.ninja 유니크 시세 안내의 가격은 거래소 매물을 바탕으로 추정한 값이다. poe.ninja 자체 API에는 버전·SLA 보장이 없으므로 스키마 변경, 빈 결과, 중단에 대비하고 수동 조회로 폴백한다.

타인 프로필·빌드 데이터 확보 전략

poe.ninja는 Ladder API 활용과 동의 계정 OAuth 연동을 명시한다. GGG 공식 Ladder API는 POE2 리그 상위 1,000명의 기본 순위·캐릭터 정보를 반환하며, 임의의 타인 장비/스킬/노드 조회 API는 공개 문서에 없다. 랭커의 상세 정보를 얻는 별도 경로 또는 특별 권한 여부는 미확인이다. service:leagues:ladder는 confidential client 필요; 신규 앱 등록은 현재 중단 상태.

P0: 사용자 선택 공개 poe.ninja 프로필 URL의 북마크/브라우저 열기, 사용자 제공 PoB 내보내기 코드 또는 공식 .build 파일을 로컬에서 가져오기(지원 포맷 PoC 후), 수동 입력 폴백. 프로필 링크만으로 데이터를 가져왔다고 표시하지 않는다. 사용자가 선택한 타인 빌드의 장비·스킬·노드를 목표 스냅샷으로 저장한다.

P2 조건부: 운영자에게 캐릭터/랭커 상세 API 사용 허가를 요청(목적, 요청량, 캐싱, 삭제·비공개 반영, 재사용 범위). 허가 또는 공식 문서화된 인터페이스가 확인된 후에만 계정명/캐릭터명/프로필 URL 기반 자동 가져오기·갱신 Provider를 개발한다. 초기 버전은 내부 API 호출/스크래핑/프록시 우회/자동 다운로드 없이 링크·파일·수동 입력만 지원한다.

5. MVP 사용자 경험과 수용 기준

화면 L — 통합 게임 런처 (P0)

카카오게임즈 POE2 게임 시작 버튼, 공식 로그인/보안센터 링크, 스타터 미설치 시 공식 설치 안내, 실행 대기/실행 중/종료/실패 상태. GGG standalone과 Steam은 향후 공식 지원 범위 검증 후 별도 provider로 확장한다.

설정: ‘지정 PC 확인 자동화’ 옵션(기본 OFF, 공식 호환성 및 허용 검증 시 사용 가능). 기존 등록 PC의 허용된 확인 절차를 줄여 게임 실행까지 이어지도록 설계한다. 사용자가 기능을 켜지 않거나 새 PC 등록/개인정보 수집 동의/본인 확인 등 별도 승인이 필요한 경우 공식 팝업으로 전환하여 사용자 확인을 기다린다. 설정을 언제든 끌 수 있다.

게임 시작 클릭 → 기본 브라우저로 공식 POE2 홈페이지 열기 → 사용자 로그인 및 게임 시작 클릭 → 필요 시 지정 PC 정보 수집 동의/본인 인증 → 공식 스타터 실행 → OS 실행 상태 확인 → 오버레이 준비 상태 활성화. 실제 감정 창은 사용자가 수동 핫키를 누른 경우만 표시하고 클립보드 1회 읽기 원칙을 유지한다.

‘게임 실행 후 오버레이 자동 준비’ 설정, 트레이 상주/종료 옵션. 게임 종료 시 오버레이 숨김, 단축키 비활성화 또는 설명 가능한 대기 상태. 이미 실행 중인 게임에는 다시 시작하지 않고 오버레이만 준비. 인증 취소/실패/시간 초과/스타터 또는 게임 업데이트 중에는 상태를 표시하고 수동 복귀.

사용자 경험 목표는 앱에서 게임 실행 흐름을 시작하는 통합 진입점이다. 공식 원클릭 실행 API가 확인되지 않아 로그인 및 PC 승인, 공식 게임 시작 클릭이 필요할 수 있다. 내장 WebView2 사용은 공식 로그인·팝업·스타터 연동이 허용되고 보안 절차가 그대로 작동하는 경우만 PoC 진행. 자동화가 활성화된 경우에도 새로운 인증, 등록 또는 승인이 필요하면 멈추고 사용자의 직접 확인으로 전환한다.

화면 A — 아이템 분석 오버레이

별도 키로 호출, Esc로 닫기, 화면 귀퉁이 위치 기억. 희귀 아이템의 명칭/베이스/등급/레벨 요구치, 옵션별 티어와 롤 범위(확인 가능할 때만), 유효 옵션 수, 옵션별 강점/약점, 궁합이 맞는 빌드 유형, 아이템 자체 감정 등급(A~D 또는 수치), 내 빌드 적합도와 선택한 목표 빌드 적합도(등록 시 독립 표시), 판매 검토/보관/제작 검토/상점 처분 후보와 근거를 표시. 시장 가격은 별도 영역에 표시하고 데이터 없으면 ‘시세 미확인’. 게임 자동 조작 없음.

거래소 열기, 검색 조건 복사, 현재 장비로 저장, 후보 목록에 저장 버튼. 불명확 옵션은 원문과 함께 표시.

화면 B — 빌드/장비 관리

무기·방어구·장신구 슬롯별 현재 장비 수동 등록. 장착 전후 단순 스탯 차이, 목표 미달 여부, 빌드 관심 옵션과 충돌 표시. 빌드별 저장/선택/수정 및 타인 빌드 목표 등록, 한국어와 영어 원문 지원을 목표로 한다.

예시(가상의 단순 옵션): 현재 반지 생명력 +45, 화염 저항 +20%; 후보 반지 생명력 +70, 화염 저항 +12%, 냉기 저항 +18%. 교체 시 생명력 +25, 화염 저항 -8%p, 냉기 저항 +18%p. 프로필의 화염 저항 목표가 부족해지는 경우 경고한다. 최종 캐릭터 저항·DPS는 다른 장비/조건이 없으면 계산하지 않는다.

목표 빌드 화면: 공개 프로필 URL 북마크/열기, 공유 PoB 코드·로컬 .build 파일 가져오기(검증한 포맷부터), 버전·리그·출처·등록 시간·지원 필드 표시. 내 캐릭터 대비 패시브 할당 차집합, 스킬/보조 젬 차이, 슬롯별 장비·옵션 차이를 표시하며 목표 빌드에 필요한 옵션을 오버레이 감정에 연결한다. 등급·점수는 시장 가치와 분리한다.

사용자 제공 빌드 파일 검증: 허용 크기·압축 해제 상한, 포맷/schema, 노드/젬/아이템 ID 매핑 및 게임 버전, 파싱 오류/누락 표시, 불필요한 계정 식별자 제거. 가져온 데이터는 로컬 스냅샷이며 실시간 랭커 갱신이 아님을 명시한다.

화면 C — 환경 설정·기록

핫키/투명도/디스플레이/언어/리그, 클립보드 읽기 고지, 기록 삭제/내보내기. 네트워크 OFF 기본 동작. 분석 이력은 사용자가 선택적으로 저장.

화면 D — 로컬 LLM Provider 설정 (P0, 기본 OFF)

초기 선택지는 LLM 사용 안 함, Ollama, llama.cpp(로컬 OpenAI 호환 프로토콜)만 제공. 로컬 endpoint 주소/포트, 모델 선택/새로고침(지원 범위 내), 연결 테스트, 요청 시간 제한, 최대 응답 토큰, 출력 언어, LAN 전송 고지. Claude/OpenAI API, 외부 클라우드 endpoint, Claude Code/Codex 선택 UI·API 키 등록·CLI 설치는 구현하지 않는다.

기본 결과는 항상 즉시 표시. 사용자가 ‘AI 분석’ 클릭 시 요청을 보내고 텍스트 스트리밍·취소·재시도·출처/모델 표시. 사용자가 명시적으로 활성화한 자동 AI 설명은 수동 아이템 감정 1회당 최대 1건만, 중복방지·요청량 한도 적용. 추가 질의는 직접 요청한다. Provider 오류·오프라인·취소 시 원래 감정 결과 유지.

연결 예: 샤오신패드 프로 2021의 LAN 주소로 로컬 LLM에 연결. 인터넷 외부 노출 금지, 장치/서버별 endpoint 설정. 초기 버전의 AI 요청은 로컬호스트 또는 사용자 승인 사설 LAN 주소에만 허용한다. 클라우드 AI 전송은 없음.

수용 기준(개발 목표)

지정 PC 확인 자동화: 기본 OFF, 공식 지원·승인 상태 미확인 시 UI에서 비활성 사유 표시. 허용 검증 이후에도 등록 PC 확인 성공/취소/미등록 PC/새 동의 요구/실패/타임아웃/설정 OFF를 테스트한다. 실제 자동 처리 여부와 공식 승인 상태를 구분하며, 게임 실행을 위해 보안 수준을 낮추지 않는다.

런처: 인증에 실패/취소하더라도 사용자가 공식 경로로 복귀 가능, 로그인·보안 승인 자동화 없음. 정상 실행·이미 실행·업데이트 지연·게임 종료·취소/타임아웃 5개 시나리오 검증. 게임 감지 실패 시 수동 오버레이 준비 제공. 자동 준비가 아이템 읽기 또는 자동 입력을 유발하지 않아야 한다.

실제 한/영 원문 fixture 100개 이상, 주요 대상 타입에서 핵심 필드 파싱 정확도 95% 이상을 목표로 측정. 알 수 없는 옵션 silently drop 금지.

희귀 아이템 감정은 프로필 없이 오프라인으로 동작하며, 가중치/룰/출처 버전을 표시한다. 지원 유형별 검증 샘플 최소 30개로 등급·강점/약점·추천 액션을 수동 리뷰한다. 불명확 옵션, 누락 티어, 상충 모드는 점수 확신도를 낮추거나 평가 보류하고 상점 처분 추천을 억제한다.

로컬 파싱과 결과 표시 P95 300ms 이하 목표 (사용자 PC에서 측정), 10회 연속 호출 오류 없음. 오버레이 대기 시 CPU 1% 이하 목표; 메모리 사용량은 실측 후 예산 설정.

인터넷 차단 상태에서도 희귀 아이템 감정/장비 비교/빌드 프로필 기능 실행. 오버레이가 입력 포커스를 불필요하게 가져가지 않고 사용자가 즉시 닫을 수 있음.

공식 웹 거래소 연결 실패는 오류 안내와 조건 복사 제공. 자동 결제/거래/입력 기능 없음.

6. 기술 스택

개발자의 기존 언어 경험을 제약으로 두지 않는다. 게임과 함께 실행되는 앱인 만큼 유휴 CPU·메모리·GPU 부담, 오버레이 창 안정성, 배포 크기를 우선한다. 최종 선정: Rust + Tauri 2 + SvelteKit(Svelte 5) + TypeScript. Rust를 애플리케이션·OS 통합·도메인 로직의 중심으로 두고 SvelteKit은 런처, 오버레이, 감정 결과, 빌드 및 설정 화면을 구성하는 SPA로만 사용한다. 핵심 데스크톱 기능에 별도의 Node.js 백엔드나 실행 시 웹 서버는 필요하지 않다. 단, poe.ninja 시세 사용 시 별도의 경량 Rust 캐시 프록시가 선택 구성으로 필요하다.

영역

추천

선정 이유

데스크톱

Tauri 2 + Rust

Windows 시스템 WebView2 사용, 독립 OS 창·전역 핫키·클립보드

UI

SvelteKit + Svelte 5 + TypeScript + Vite

파일 기반 라우팅·공통 레이아웃·Svelte Runes 상태 관리, SPA 모드

스타일·컴포넌트

Tailwind CSS + shadcn-svelte

일관된 디자인 시스템, 컴팩트한 오버레이; 접근성·DPI 검증

UI 배포

@sveltejs/adapter-static

SPA fallback 및 SSR 비활성화, 빌드 산출물만 Tauri에 포함

코어

Rust + serde + thiserror

파싱·평가·DTO·오류 처리, 정적 타입 검증

저장

SQLite + SQLx

로컬 프로필·아이템·캐시, 단일 DB 접근 계층

네트워크

reqwest + tokio (P0 로컬 LLM 및 공개 시세)

허용된 데이터 조회, timeout·제한 큐·백오프

시세 캐시 프록시

Rust + Axum 검토

poe.ninja의 백엔드 프록시 권고 준수, 헤더·요청량·캐싱 제어; 별도 서비스

빌드 가져오기

Rust serde/검증된 포맷별 파서

사용자 제공 PoB 코드·파일, 공식 .build 포맷 PoC, 노드·스킬·장비 정규화

런처·게임 상태

Tauri opener, system tray, OS 프로세스 목록의 최소 상태 확인

공식 URL 실행, 트레이·오버레이 생명주기 관리; 게임 메모리/파일 접근 없음

OS 통합

Tauri global-shortcut, clipboard-manager, 창 API, 필요시 windows-rs

수동 입력당 1회 read, 독립 always-on-top 창

보안

Tauri capabilities + 명시적 Rust commands + CSP

WebView 접근 권한 최소화, OS·DB·네트워크 Rust 경계

타입 계약

serde DTO + TypeScript bindings (Specta 도입 검토)

IPC 입력·출력 타입 동기화, 런타임 검증은 Rust에서 수행

테스트

cargo test + proptest, Vitest, Windows 실제 앱 smoke

파서 fixture·속성 테스트, UI와 실제 게임 환경 분리

빌드

Cargo workspace + pnpm + Tauri bundler + GitHub Actions

Rust 패키지 경계, UI 빌드와 Windows 배포

AI (P0)

Rust LLM Provider trait, reqwest + tokio, serde 스트리밍 어댑터

기본 OFF, 태블릿 LAN의 Ollama/llama.cpp 선택, 결과 설명만

클라우드 AI·에이전트 (P2)

Claude/OpenAI API, 외부 호환 API, Codex/Claude Code SDK·CLI 검토

초기 구현 및 의존성 제외, 고도화 시 별도 기획

대안 비교: SvelteKit 대신 Svelte + Vite만 사용하는 경우 구조가 단순하나 런처·장비·빌드·설정·AI 화면의 라우팅/레이아웃을 직접 설계해야 한다. SvelteKit SPA는 여러 화면과 공통 레이아웃을 체계적으로 관리하는 데 유리하다. 두 방식 모두 WebView2를 이용하므로 리소스 차이는 실측 전 단정하지 않는다. Tauri 2 + Rust는 Windows 시스템 WebView2를 이용하여 별도 Chromium 번들 부담을 줄이고 웹 UI를 유지한다. Electron은 빠른 웹 개발과 성숙한 도구가 장점이나 이 프로젝트에서는 자원과 배포 부담을 우선 평가한다. Rust 네이티브 egui/eframe 또는 Slint는 WebView 없는 대안으로, 네이티브 UI 제어와 자원 최적화 가능성이 있으나 별도 창·핫키·접근성·배포를 검증할 비용이 추가된다. Slint는 배포 방식별 라이선스도 확인한다. 완전한 Win32 Rust 구현은 세밀한 제어가 가능하지만 유지비가 커서 PoC에 실패할 때만 검토한다.

결정 기준: 첫 PoC에서 Tauri + SvelteKit SPA와 필요시 egui를 동일 기능, release build, 동일 창 크기와 보더리스 게임 환경에서 비교한다. 설치 크기, 프로세스 트리 합산 메모리, 유휴 CPU/GPU, FPS/프레임 시간, 핫키 응답, DPI/포커스, 투명도 안정성을 실측한다. Tauri가 수용 기준을 충족하면 유지하고 실패하면 독립 Rust 코어를 그대로 두고 UI 호스트를 교체한다. 어떤 방식도 게임 렌더러에 주입하지 않는다.

공식 참고: Tauri SvelteKit 연동, SvelteKit adapter-static, Tauri architecture, Windows WebView2, Global Shortcut, Clipboard, Capabilities,
egui, Slint.

SvelteKit은 @sveltejs/adapter-static과 SPA fallback(index.html)을 설정하고 루트 src/routes/+layout.ts에서 export const ssr = false를 지정한다. Tauri의 frontendDist는 UI 빌드 결과(../build)를 가리킨다. +page.server.ts, +server.ts, 서버 전용 load, Server Actions 및 Node 서버는 사용하지 않는다. pnpm/Node.js는 개발·빌드 단계에서만 필요하다. Next.js SSR, NestJS, Redis, 별도 DB 서버는 공개 다중 사용자 서비스에서만 필요성을 검토한다. 게임 PC에서 로컬 LLM을 상시 구동하면 GPU·메모리 및 CPU 자원을 경쟁하므로 샤오신패드 프로 2021 등의 별도 기기 또는 외부 Provider를 권장한다.

7. 아키텍처

SvelteKit SPA (런처/설정 메인 창 및 별도 오버레이 WebView) → 명시적으로 허용된 Tauri invoke/events → Rust desktop application → domain / infra adapter. UI에는 클립보드 읽기·파일·DB·네트워크 직접 접근 권한을 주지 않는다. UI는 route/layout, feature별 컴포넌트, Runes 상태, IPC 타입 바인딩으로 구성하며 평가 점수·시장 데이터·LLM 요청·권한의 진실 공급원은 Rust로 유지한다. 메인 창과 오버레이는 같은 정적 빌드의 별도 경로를 사용하고 창별 capabilities를 구분한다. Rust 코어는 Tauri에 의존하지 않는 crate로 분리해 파서와 평가 엔진을 독립 테스트한다. 수동 핫키의 press 이벤트만 처리하고 키 반복은 무시하며, 1회 읽기 이후 이벤트로 분석 결과를 전달한다.

통합 런처 아키텍처 및 상태 관리

launcher: 사용자 요청을 받아 allowlist의 공식 홈페이지를 기본 브라우저에서 연다. 임의 URL·shell 명령·클라이언트 직접 실행 인자 생성 금지. 공식 스타터 실행은 공식 웹 흐름에 맡긴다.

auth boundary: 카카오 공식 홈페이지·보안센터·스타터가 인증과 PC 정보 수집을 처리한다. 앱은 비밀번호, OTP, 기기 식별 정보, 쿠키, 인증 URL의 txId 등 트랜잭션 값, 실행 토큰을 읽거나 저장/기록하지 않는다. URL 예시에 포함된 값도 재사용하지 않는다. 새 로그인·MFA·본인인증·PC 신규등록/변경·별도 개인정보 수집 동의는 사용자가 직접 승인한다.

designated_pc_confirmation: 등록된 PC의 확인 자동화를 담당하는 독립 모듈. P0에서는 정책 확인, 상호작용 상태 머신, 설정·폴백, 모의 환경의 테스트를 먼저 구현한다. 실제 확인 동작을 연동할 때는 공식 지원 또는 서면 승인을 검증하고 권한을 최소화한다. 미승인 환경, 알 수 없는 팝업, 새로운 동의·인증 요구, 취소·오류는 즉시 수동 공식 흐름으로 돌린다. 인증/동의 자체를 우회하거나 사용자 승인을 대신 생성하지 않는다.

game-monitor: OS 공개 프로세스 목록에서 존재 여부와 종료만 확인하는 방식의 정책 적합성/성능 PoC. 프로세스 명칭은 실제 PC에서 검증하고 값이 다르면 수동 확인으로 대체한다. 이벤트/완만한 간격의 상태 확인은 UI/오버레이의 준비와 정리에만 사용하며 게임 입력, 화면 읽기, 클립보드 읽기를 트리거하지 않는다.

overlay lifecycle: 게임 실행 확인 → Ready(숨김) → 사용자 핫키 press → 1회 분석 표시 → 닫힘/Ready. 게임 종료/앱 종료 시 리소스 해제. 독립 OS 창 유지, 주입 없음.

상태 머신: Idle → LaunchRequested → AwaitingUserOrStarter → PcCheckPending → (PcCheckConfirmed 또는 NeedsUserAction) → WaitingForGame → Running/OverlayReady → Stopped. 취소·시간 초과·권한 오류 → NeedsAttention → 사용자 재시도/수동 진행. 공식 지원 인터페이스가 확인된 경우에만 지정 PC 확인 결과 상태를 사용하고, 그 외에는 직접 인증 완료를 판정하지 않고 게임 상태만 확인한다.

카카오 지정 PC 안내: 등록된 개인 PC는 지정 PC 확인 서비스 이용 가능. POE2 공식 고객센터는 웹 홈페이지 게임 시작을 통한 스타터 이용을 안내한다. 공식 인증 및 실행 경로를 변경하거나 보안 설정을 낮추도록 요구하지 않는다.

런처: 게임 시작 클릭
공식 홈페이지 / 공식 로그인
등록된 PC 및 자동 확인 허용여부
허용된 지정 PC 확인 자동화
사용자가 공식 팝업에서 확인
공식 카카오 스타터
POE2 실행
OS 수준 상태 확인
독립 오버레이 준비
사용자 수동 핫키로 1회 분석
오버레이 숨김 및 리소스 해제
옵션 ON 및 공식 허용
설정 OFF 또는 추가 인증 필요
실패 또는 새 동의 요구
공식 확인 완료
사용자 확인 완료
게임 종료
사용자: 게임 기본 복사
앱 수동 핫키
Tauri Rust: 클립보드 1회
Rust Item Parser
Item Value Engine: 자체 가치
Build Fit Engine: 내 빌드 및목표 빌드
버전별 옵션 규칙
로컬 SQLite
Market Price Engine: 확인된가격
Typed Tauri IPC / Events
독립 SvelteKit SPA WebView /설정 UI
Rust commands: 검증 및 권한
공식 거래소 브라우저
Rust Market Adapter / RateLimit
GGG 공개 Currency Exchange
캐시 프록시
poe.ninja 공개 Economy
사용자 제공 빌드 파서
LLM orchestrator: 최소 입력 /제한
로컬 Ollama / llama.cppProvider
저장 및 조회 요청
명시적 저장
사용자 클릭
허용된 조회 P0
사용자 AI 분석 요청
텍스트 / 오류 스트림
일반 텍스트
poe2-gear-advisor/
Cargo.toml # Cargo workspace
apps/desktop/
src/ # SvelteKit SPA + TypeScript / Vite
routes/
+layout.ts # ssr = false
launcher/ # 공식 실행 흐름과 상태
overlay/ # 별도 WebView 창의 아이템 감정
items/ # 저장된 아이템/분석 및 가격 관측
builds/ # 장비 비교와 빌드 프로필
settings/ # UI/핫키/로컬 LLM/기록 설정
lib/
components/ # 공통 UI / Tailwind / shadcn-svelte
features/ # 기능별 화면 로직
bindings/ # typed Tauri IPC
stores/ # Svelte Runes 공유 UI 상태
vite.config.ts # SvelteKit adapter-static + SPA fallback
package.json
src-tauri/
src/ # windows, hotkey, commands, policy
launcher/ # 공식 실행 경로 및 플랫폼 선택
designated_pc/ # 허용 검증, 설정, 상태 및 수동 폴백
game_monitor/ # OS 실행 상태, 생명주기
overlay/ # 숨김/준비/표시/종료
tray/ # 앱 상태, 명시적 종료
capabilities/ # 최소 권한, 창별 허용 commands
tauri.conf.json
crates/
domain/ # Item, Mod, BuildProfile, 장비 비교, Build Fit
item-parser/ # 한/영 사전, 파서, fixtures
item-value/ # 옵션 가치·조합·추천 규칙
data-catalog/ # 버전별 옵션/베이스/롤 사전
persistence/ # SQLite + SQLx, 마이그레이션
market/ # Market Price Engine, GGG/poe.ninja/Manual Provider, 캐시
build-import/ # 공유 파일·코드 파싱, 목표 빌드 비교
llm/ # LlmProvider trait, 요청·응답 규격 및 orchestration
providers/ # disabled, ollama, local_openai_compatible
# P2에 별도 cloud/agent 어댑터 추가 검토 (초기 생성하지 않음)
prompts/ # 버전별 옵션 설명 템플릿 및 검증
services/
market-cache/ # 선택형 Rust 캐시 프록시 (poe.ninja)
docs/ # ADR, GGG 정책, 테스트, 릴리스

핵심 인터페이스

LaunchProvider: platform, officialUrl, policyStatus, capability, disabledReason?. 기본 KakaoWebsiteProvider, 문서화/승인 확인 후에만 다른 provider 확장.

LaunchState: idle/loadingOrAwaitingUser/waitingForGame/running/stopped/needsAttention, displayMessage, observedAt, timeoutReason?. 인증 토큰·PC 정보는 데이터 모델에 없음.

DesignatedPcConfirmation: enabled, supportStatus(unknown/approved/unavailable), state (disabled/pending/needsUserAction/confirmed/failed), reason?, updatedAt. 사용자 설정과 공식 지원 상태만 저장하며 PC 식별/인증 비밀은 기록하지 않는다.

OverlayState: disabled/ready/visible, autoPrepare, hotkeyEnabled, lastTransitionAt. 실행 상태와 수동 아이템 입력의 권한을 분리.

Item: id, locale, baseType, rarity, slot, itemLevel?, requirements, mods[], unknownLines[], rawText, parserVersion, capturedAt.

Mod: canonicalStatId?, value/range, unit, text, tags[], kind, parseConfidence, tier?, tierConvention?, rollRange?, sourceVersion?. 수치 없는 옵션/조건/범위 값 보존.

ModDefinition: canonicalStatId, localeAliases, applicableBases, tierRanges, itemLevelRequirements?, polarity, tags, sourceRef, gameVersion, ruleVersion. tier/roll 값은 근거가 확인된 경우에만 채운다.

ValueRuleSet: version, gameVersion, leagueScope, baseGroup, archetype, modWeights, synergyRules, conflictRules, minEvidence, provenance. 수요 가중치는 검증된 데이터가 없으면 수동 휴리스틱으로 명시.

ItemValueResult: grade?, score?, supportedModCount, effectiveModCount?, perMod[], relevantArchetypes[], synergies[], conflicts[], suggestedAction?, confidence, reasons[], unknowns[], ruleVersion. 감정 점수는 가격이 아니며 다른 슬롯·베이스 간 직접 비교에 사용하지 않는다.

BuildProfile: id, league, gameVersion, name, mainSkill, weights, thresholds, equipmentSlots, updatedAt. TargetBuildSnapshot: sourceKind, sourceUrl?, gameVersion, league?, importedAt, passiveNodeIds, skillGroups, equipmentSlots, unsupportedFields, parserVersion.

ComparisonResult: slot, compatible, rawDelta[], targetWarnings[], score?, reasons[], unsupported[].

PriceObservation: source, league, itemFingerprint, currency, amount/range, capturedAt, sampleCount, kind(ask/manual/historicalExchange/ninjaEstimate), observedAt?, freshness, confidence.

MarketProvider: capability, policyStatus, lookup()/disabledReason. 인증·정책이 확인된 provider만 연결, ManualMarketProvider, GggCurrencyExchangeProvider, PoeNinjaEconomyProvider(캐시 프록시 경유). BuildImportProvider는 Manual 및 검증한 로컬 PoB/.build 어댑터만 P0에 구현하며, 자동 프로필 Provider는 승인 후 확장한다.

테이블: profiles, target_build_snapshots, items, equipment_slots, analysis_history, value_assessments, mod_catalog_versions, value_rule_sets, market_observations, settings, schema_migrations. 아이템 식별에는 canonical fingerprint를 사용하되 원문, 리그, 파서 버전과 함께 추적.

8. 분석 엔진 설계

파서: 줄바꿈/구분선 정규화 → 섹션 판별 → 옵션 수치 추출 → 한/영 사전 canonical ID 매핑 → 단위/범위 검증 → unknown 보존. 게임 패치별 fixture와 사전 버전 유지. 지원하지 않는 아이템은 수동 편집 허용.

희귀 아이템 감정 엔진 (Item Value Engine · P0)

입력은 사용자 복사 원문이며, 현재 캐릭터 프로필이 없어도 감정한다. 기본 지원 범위는 반지·목걸이 및 주요 무기/방어구 일부로 시작하고 fixture와 합법적 옵션 데이터가 확보된 유형부터 확장한다.

평가 기준

평가 방법

옵션 티어·롤

같은 베이스/옵션군의 검증된 티어 범위와 상대 위치; 게임별 티어 번호 방향을 확인

옵션 자체 가치

장비 종류와 빌드 유형별 우선도; 실제 수요 데이터와 수동 규칙을 구분

유효 옵션

특정 빌드 유형에서 작동하는 옵션 개수/비율

조합·시너지

같은 플레이 스타일에 함께 쓰이는 옵션 조합 가산; 상충 옵션 경고

베이스·장착 조건

무기 유형, 기본 성능, 요구치, 아이템 레벨 등 확인 가능한 조건

제작 가능성

확인된 남은 옵션/제작 제약만 표시; P0는 검증된 규칙이 있는 경우 제작 검토, 상세 기대비용과 제작 루트는 P2

가격 근거

사용자가 제공한 비교 호가 또는 승인된 데이터만 별도 표시; 감정 점수로 화폐 시세 환산 금지

초기 점수 규칙(가설): 지원 슬롯·베이스와 빌드 유형별 0~100 정규화 점수. 옵션 품질 30%, 빌드 유형별 유효 옵션 30%, 시너지 25%, 베이스 적합 15%로 시작한다. 구성 요소는 중복 반영하지 않고, 보완/상충과 미지원 옵션을 별도 표시한다. 유형별 가장 잘 맞는 빌드군과 근거를 보여주되 시장 수요를 증명하는 점수라고 부르지 않는다. 데이터가 부족하면 점수 자체를 생략한다. 가중치·임계값은 검증 샘플 테스트 이후 확정한다.

의사결정: 높은 자체 가치와 검증된 유효 조합 → 판매/보관 검토; 내 빌드에 적합하면 장착 검토; 확인 가능한 제작 여지가 있으면 제작 검토. 기준 미달이라도 미지원 옵션이 있거나 신뢰도가 낮으면 ‘판단 보류’; 상점 처분 후보는 충분한 근거가 있는 경우만 표시하고 실제 행동은 사용자에게 맡긴다.

감정 예시(가상의 반지, 실제 티어·가격 아님): 최대 생명력 +70, 화염 저항 +25%, 냉기 저항 +20%는 생존/저항 중심 빌드에 어울리는 조합으로 표시. 다른 옵션은 미지원이면 원문으로 표시한다. 자체 가치 ‘보관/판매 검토’, 내 빌드 적합도는 장비와 프로필을 등록한 경우만 비교, 시장 가격은 ‘시세 미확인’.

독립 평가 엔진 경계

Item Value Engine: 아이템 자체 특성 및 여러 빌드군의 활용 가능성 평가. 사용자 장비와 무관.

Build Fit Engine: 내 캐릭터에 장착했을 때의 스탯 변화·목표 미달·장착 조건을 분석.

Market Price Engine: 허용된 가격 관측치만 사용하여 표본 수/범위/중앙 호가/리그/조회 시각을 표시. 부족하면 시세 미확인. P0는 수동 입력, GGG 공개 화폐 이력, poe.ninja 공개 Economy 기반 화폐·재료·유니크 추정가를 지원한다(프록시와 허용 조건 충족 시). 자동 희귀 장비 가격 취득은 별도 정책 검토 및 승인 후.

세 엔진은 결과를 합성하지 않고 각각 독립적으로 보여준다. 자체 감정과 개인 빌드 적합도가 높아도 실제 시장 가격이 높다는 보장은 없다.

비교: 같은 슬롯인지 확인하고 지원된 단순 스탯만 증감 산출. 무기 타입/장착 요건(힘·민첩·지능 등), 쌍수/양손 슬롯 충돌, 로컬 vs 글로벌 모드, 조건부 옵션 구분. 합산이 불가능한 수치는 단순 덧셈하지 않는다.

적합도: 사용자 프로필에서 주력 옵션을 지정, 정규화된 평가 지표 × 사용자 가중치의 합으로 후보 순위 결정. 필수 조건 미달/미지원 옵션은 별도 경고. 스탯 단위 혼합이나 절대 효율 점수로 오해 방지. 예를 들어 화염 저항 목표 미달이면 공격 증가보다 저항 보강 권고.

빌드 비교 P0: 사용자 제공 타인 빌드 스냅샷과 내 장비·패시브·스킬의 지원된 차이 및 목표 옵션을 비교한다. 장비 텍스트만으로 전체 DPS·노드 효과·최적 성장 경로를 확정하지 않는다. 빌드 분석 P2: 상세 시뮬레이션을 직접 재구현하기보다 PoB 연계 가능성부터 파악. 공식 포맷 및 오픈소스 라이선스 확인, 모델 버전과 가정 표기. 전체 DPS 정확도를 보장하지 않는다.

로컬 LLM Provider 우선 설계 (P0 선택형 AI 분석)

역할과 데이터 경계

Rust의 Item Value/Build Fit/Market Price 결과를 사실의 기준으로 삼고, LLM은 옵션 의미·조합 이유·빌드 활용·검증된 제작 규칙 요약·한국어 질의응답만 수행한다. 실제 시세나 티어·DPS·아이템 감정 점수를 임의 생성하지 않도록 입력과 출력의 역할을 분리한다. 설명에 포함된 수치·근거를 구조화된 결과와 비교하여 일치 확인; 근거가 없으면 불확실 또는 미확인 표시. 게임 제어, 거래, 파일 수정, 게임 계정 접근은 허용하지 않는다.

Provider 지원 범위

DisabledProvider (P0): 기본값. AI 없이 전체 핵심 기능 동작.

OllamaProvider (P0): 사용자 지정 LAN/로컬 endpoint로 공식 /api/chat 스트리밍. 모델 리스트 및 연결 테스트는 지원 API 범위 내 사용.

OpenAICompatibleProvider (P0): llama.cpp Server 및 사용자 승인 LAN/로컬호스트 호환 API, /v1/chat/completions 등 해당 서버 문서에서 지원하는 형식에 한정. 호환 여부 테스트. 외부 인터넷·클라우드 endpoint는 초기 버전에서 금지.

AnthropicProvider (P2 고도화 후보 — 초기 구현 제외): Claude Messages API, 사용자가 발급한 정식 API 키 또는 지원되는 클라우드 Provider. 과금 및 전송 고지.

OpenAIProvider (P2 고도화 후보 — 초기 구현 제외): 공식 Responses API, 사용자 소유 API 키. 사용자가 선택한 지원 모델; ChatGPT 구독과 API 과금/인증은 구분.

ClaudeCodeProvider (P2 고도화 후보 — 초기 구현 제외): 공식 Agent SDK 또는 비대화형 CLI 연동을 조건부 검토. Anthropic 제품 통합 지침에 따라 정식 API 키/지원 클라우드 인증을 사용하며 Claude Pro/Max 등 소비자 구독 자격증명으로 사용자 요청을 중계하지 않는다. 제3자 앱 자체 Claude.ai 로그인·세션 토큰 수집은 금지. 사용자 직접 공식 CLI 이용과 앱의 통합 사용은 구분.

CodexProvider (P2 고도화 후보 — 초기 구현 제외): 공식 Codex SDK 또는 app server, 개인 설치 CLI의 non-interactive 모드 검토. 공식 문서는 프로그램 연동 및 CLI의 ChatGPT 로그인/API 키를 지원하지만 앱의 사용 목적·요금제·인증/사용 권한 범위 확인 후 사용한다. ChatGPT 세션/토큰 직접 읽기나 비공식 구독 중계 없이 공식 흐름만 사용. 일반 아이템 설명은 직접 OpenAI API가 더 단순하고, Codex는 사용자가 명시 선택한 경우만 수행.

고도화 범위 분리: Claude/OpenAI 및 외부 호환 API와 Claude Code/Codex는 향후 별도 계획에서 결정한다. 초기 개발 에이전트는 이들의 어댑터, API 호출, 모델 목록, 인증/과금 UI, SDK/CLI 의존성, 외부 통신 테스트·placeholder 연결을 구현하지 않는다. 현재 공통 trait 및 이벤트 계약만 확장 가능하게 유지한다.

샤오신패드 프로 2021 서버 PoC

예상 장치 사양: Snapdragon 870, RAM 6GB. Qwen 2.5 1.5B Q4 (~1GB 모델 파일)를 기준 모델로 삼고 0.5B/3B 양자화 모델도 비교한다. 실제 메모리·추론 속도 미측정; OS 및 KV 캐시가 추가 메모리를 사용하므로 7B는 기본 제외.

권장: Termux에서 Android 공식 빌드 안내를 지원하는 llama.cpp Server. Ollama Linux ARM64/PRoot 환경은 호환성·안정성을 검증한 경우만 사용(공식 Android 설치 미지원). 태블릿 GPU/NPU 가속을 보장하지 않는다. PC에서 추론하지 않으므로 게임 GPU 경쟁을 줄일 수 있다.

LAN 접속 전용: DHCP 예약 또는 사용자 지정 LAN 주소, 포트와 모델 설정, 승인된 PC만 접속 가능하도록 네트워크 격리/방화벽, 가능한 서버 인증 사용, 외부 포트 포워딩 금지. 로컬 평문 HTTP는 사용자 관리 신뢰 LAN에서만 명시 허용; 초기 외부 네트워크 endpoint는 허용하지 않음. Android 백그라운드 제약/절전·서버 재시작, 발열·지속 가동 안정성·배터리 상태 검증. 기기 실측 없이 24시간 안정성을 보장하지 않는다.

공통 Adapter 계약

LlmProvider: provider_id, capabilities (streaming, model_list, structured_output, cancellation), validate_config, test_connection, list_models(optional), stream(request, cancellation_token) → stream of LlmEvent.

LlmConfig: provider, endpoint, model_id, enabled, max_output_tokens, timeout, max_concurrency, language, prompt_version. 초기 LAN 서버가 인증을 지원할 경우 선택적 auth_ref를 OS 보안 저장소에 참조하도록 검토하되, 클라우드 인증 키/과금 모델은 P2까지 미구현. 설정 내보내기·로그·WebView에 비밀정보 노출 금지.

LlmRequest: request_id, task_kind(explain_item/compare_build/question), structured_item, value_result, build_result?, price_observations?, curated_context?, user_question?, prompt_version; 민감정보 제거 및 토큰 한도 검증.

LlmEvent: started, text_delta, usage, completed, cancelled, error; provider/model provenance, 요청 시간/응답 시간, 사용량(제공시). 설명 결과의 schema 검증, 지원 못 하는 기능 폴백.

LlmOrchestrator: 한 요청당 사용자 선택 Provider 하나, 초기 등록 가능한 Provider는 로컬 전용이며 외부 연결·클라우드 자동 폴백 금지. 제한 큐/중복 제거, 신규 아이템으로 바뀌면 이전 스트림 취소, 요청 ID로 늦게 도착한 응답 무시. IPC에서 텍스트만 스트리밍하고 UI에 HTML/스크립트로 실행하지 않는다. 요청 수/토큰 예산, 401/403/429/timeout 처리, 취소·게임 종료 시 리소스 정리.

CLI/SDK 통합 보안 원칙(고도화 참조만, 이번 구현 대상 아님): 공식 바이너리/SDK, 최소 권한, 격리 및 도구 비활성, 직접 인증, 표준 입력, 출력 검증, timeout/cancel 및 비밀정보 보호. 세부 구현은 고도화 시 공식 약관/기능 검토 후 별도 계획.

수용 기준

AI OFF 및 네트워크 오류 시 기존 P0 결과 100% 유지. 동일 입력의 Rust 분석 결과가 Provider에 의해 변하지 않아야 한다.

Ollama/llama.cpp 로컬 API의 mock/실서버 스트림, 연결 테스트, timeout, 취소, 401/403/429, 잘못된 JSON, 모델 미지원, 공급자 변경 검증.

초기 버전은 외부 AI 전송 0건. 사용자 승인 LAN/loopback 주소만 허용하고 리다이렉트·DNS 해석 후 주소 검증, 민감정보 필터, 취소/기록 삭제 UI 제공. 악성 아이템 원문/질문은 데이터로만 처리하며 프롬프트 인젝션에 의한 도구 실행 또는 데이터 유출이 없어야 한다.

태블릿 실제 측정: 모델별 로딩 메모리, 첫 토큰 지연, 생성 토큰/초, 완료 시간, 발열/스로틀링, 세션 안정성, 게임 PC의 FPS 영향 측정. 초기 목표는 응답 시작 5초 내외와 30초 내 짧은 설명 완료(실측에 따라 조정); UI는 기다리는 동안 즉시 로컬 결과 표시.

초기 완료 조건은 Ollama 및 llama.cpp 로컬 연결, 태블릿 실사용 PoC, 기본 분석 유지, 스트리밍/실패/취소 동작이다. 다른 AI 연동을 기다리지 않는다. Claude/OpenAI API 및 CLI/SDK는 고도화 작업으로 분리하며 이번 작업 완료 기준에서 제외한다.

9. 단계별 구현 계획

1인 개발 및 AI 코딩 도구 사용을 가정한 초기 추정 약 11~13주 / 56~65 작업일 (v0.8 50~56일에 빌드 가져오기·비교 4~6일, poe.ninja 시세 및 캐시 프록시 2~3일 추가; 기존 화폐 이력 공수는 P0로 이동). 추정치는 PoC 후 조정하며, API 허가 대기 및 타인 프로필 자동 수집 공수는 제외한다. 클라우드·Claude Code·Codex 연동은 고도화 때 별도 재산정하며 현재 일정·공수에서 제외한다.

단계

추정

구현

완료 조건

0. 정책·기술 PoC

3일

정책 ADR, Tauri Rust + SvelteKit SPA 독립 창·수동 핫키·클립보드, release 실측

자동입력 0, OS 창만 사용, 비공개 API 없음

0A. 통합 런처

4일

공식 경로·보안 경계 PoC, 실행 상태·트레이·오버레이 준비, 실패 복귀

인증 유지, 비인가 호출 0, 실행/종료/취소 테스트

0B. 지정 PC 확인 자동화 PoC

2~3일

공식 허용 범위 확인, 설정 및 상태 머신, 수동 폴백, 모의 테스트

실제 서비스 활성화는 승인 및 호환성 확인 후, 검증 전 기본 OFF

1. 앱 및 파서

5일

Cargo workspace, SvelteKit static SPA 초기화·라우팅, Tauri commands/capabilities 및 typed IPC, EN/KR fixture, 옵션 정규화, DisabledProvider 계약

AI OFF 동작, 오류/미지원 표시, 테스트 통과

2A. 희귀 아이템 감정

5일

제한 유형별 옵션 사전, 티어/롤·유효 옵션·조합/베이스 평가, 신뢰도, 수동 검증

프로필 없이 감정, 가격 미확인 구분, 감정 샘플 30개 이상 리뷰

2B. 장비 비교

5일

슬롯 저장, 단순 스탯 delta, build profile

예제 및 경계 케이스 통과

2C. 목표 빌드 가져오기

4~6일

PoB/.build 포맷 PoC, 로컬 파서, 목표 스냅샷 및 장비·노드·젬 비교

검증 샘플 및 손상 파일 테스트, 미지원 필드 표시

2D. P0 시장 Provider

6~7일

GGG 화폐 이력, poe.ninja 공개 Economy 및 캐시 프록시, 정상화/캐시/요청 제한

시각·리그·출처·추정 가격 표시, 실패·제한·오프라인 테스트

3. MVP UI

5일

SvelteKit 라우트·공통 레이아웃, 감정/빌드/가격 구분 오버레이, 설정/기록, 단축키, 공식 거래소 열기

실제 플레이에서 끊김·입력 충돌 없이 사용

3A. P0 로컬 LLM Provider

4일

태블릿 PoC, Ollama/llama.cpp LAN 어댑터, 설정·스트리밍·취소·보안

AI OFF 핵심 기능 유지, 실제 로컬 서버 연결, 실패/취소 테스트, 외부 AI 송신 없음

4. 안정화·출시

5일

E2E, 게임 중 성능, 정적 SPA 번들 및 Windows 패키징(별도 Node 런타임 없음), 보안·정책 재검토

Windows 설치/삭제, 오프라인·실패 테스트, 사용자 고지

버퍼

8~13일

Rust 통합·패치·한국어 파싱·환경 차이

핵심 수용 기준 충족

릴리스 게이트: 0~4단계 = 개인용 MVP. 2D의 poe.ninja는 캐시 프록시와 공개 API 사용 조건을 검증한 경우만 활성화하며, GGG 공식 OAuth 및 타인 프로필 자동 조회는 별도 승인 확보 전 비활성화한다. P0 빌드 가져오기는 검증된 포맷·수동 폴백에 한정한다. GGG 및 카카오 확인이 필요한 기능 플래그는 공식 허용 검증 전에 활성화하지 않는다. 지정 PC 확인 자동화는 P0 내 PoC·설정·폴백까지 포함하고 실제 동작은 승인 게이트 통과 후에만 제공한다. P2/상용화는 MVP로 실제 플레이 1~2주 사용 후 판단. LLM: P0 3A의 로컬 Ollama/llama.cpp 구현만 허용. 핵심 기능은 AI OFF로 항상 동작한다. Claude/OpenAI API 및 Claude Code/Codex는 고도화 별도 작업이며 초기 릴리스의 구현·테스트·의존성·설정 UI에서 모두 제외한다.

10. 개발 체크리스트

정책·데이터 (P0)

최신 이용약관, Third-Party Policy, API Reference 링크와 확인 날짜를 ADR에 기록

게임 프로세스/메모리/파일/네트워크 후킹 및 키 입력 전송 라이브러리를 사용하지 않도록 코드 리뷰 규칙 설정

수동 핫키 1회당 clipboard read 호출 exactly once 테스트; 포커스가 없거나 비아이템이면 즉시 종료

클립보드 전체 감시, 주기적 OCR, 자동 거래 없음 검증

미공개 거래 API 및 계정 세션 쿠키 사용 없음 검증

APK/EXE/소스 배포 전 오픈소스/API/게임 데이터 라이선스 및 GGG 정책 재확인

카카오 공식 로그인·지정 PC·스타터 흐름 및 정책 재확인; 기존 지정 PC 확인 자동화 허용 범위 및 증빙 확인. 신규 인증·동의 자동 승인, UAC 우회, 보안 설정 변경 없음

로그인 쿠키/txId/비밀번호/OTP/실행 토큰·PC 식별 정보 수집 또는 로그/저장 없음 검증

벤치마킹 저장소 AGPL/MIT 라이선스 검토, 코드 재사용 범위와 ADR 명시

기반 구조

Cargo workspace + pnpm SvelteKit SPA, rustfmt/clippy/cargo test, TS strict, GitHub Actions CI 구축; Windows C++ Build Tools와 WebView2 확인

Tauri Rust core/SvelteKit WebView 분리, 창별 capabilities와 명시적 command 허용 목록, CSP, 외부 URL allowlist, 임의 shell/파일 권한 차단

Tauri invoke command allowlist, serde DTO와 TypeScript IPC 타입 계약(자동 생성 방식은 Specta PoC 후 확정) 및 도메인 입력 검증, OS 관리자 권한 없이 실행

SQLite + SQLx schema migration, 트랜잭션, 설정/프로필 내보내기 및 삭제

로그 민감정보 제거, 원문 저장 opt-in, 자동 전송 없음

파서·도메인

한/영 아이템 fixture (장비 유형, 레어/유니크, 다중 수치, 조건부·알 수 없는 옵션) 작성

버전별 사전, 요구레벨·itemLevel·등급 파싱, 모드 수치/단위 파싱

지원 안 되는 옵션과 파싱 오류 UI 노출, 비교 결과 신뢰도 표시

같은 슬롯 및 장착 요건 검사, 전후 수치, 목표치 경고, 점수 근거 단위 테스트

희귀 아이템의 검증 가능한 옵션/베이스/티어·롤 사전 버전 관리 및 출처·사용 권한 검토

아이템 자체 가치, 빌드 적합도, 시장 가격 세 엔진 분리 및 데이터 계약 테스트

유효 옵션 수·시너지·충돌·베이스·제작 가능성 규칙과 사용자 근거 UI 구현

지원 장비 유형 감정 fixture 30개 이상 수동 평가 및 가중치/임계값 검증

미지원·데이터 부족·상충 옵션은 불확실/판단 보류 표시; 화폐 가격으로 점수 오인 금지

프로필 없이 감정, 다른 빌드에는 유효한 아이템, 가격 정보 없음, 정책상 disabled provider 시나리오 검증

UI·플레이 환경

SvelteKit 라우트 및 공통 레이아웃 구성, 기획된 런처·감정 오버레이·아이템 기록·시세·목표 빌드 비교·설정/로컬 LLM UI 구축, 핫키 변경/충돌 처리 및 종료 시 해제

통합 런처 화면, 공식 URL allowlist, 공식 설치/인증 안내, 트레이 설정 구축

공식 환경에서 실행 상태 감지 PoC 및 자동 오버레이 준비/숨김 테스트; 허용 불명확 시 수동 모드

인증 취소/게임 실행 실패/업데이트 중/중복 실행/게임 종료 상태 처리

지정 PC 확인 자동화 설정 기본 OFF 및 정책 승인 상태 표시, 지원 확인 전 기능 잠금, 수동 폴백과 사용자 취소 구현

모의 환경에서 등록 PC 확인 성공/실패/타임아웃/새 동의·인증 요구/미등록 PC/사용자 취소 테스트

카카오 공식 승인 및 호환성이 확인된 경우에만 실제 등록 PC 검증; 인증·동의 생략과 민감정보 저장이 없는지 검증

오버레이 자동 준비가 클립보드/화면 읽기 또는 게임 입력을 발생시키지 않는지 검증

Windows 11, QHD, 100/125/150% DPI, 멀티모니터 위치, 보더리스 창모드 검증

독점 전체화면에서 표시 실패할 경우 독립 창으로 안내; 렌더러 후킹 금지

종료, Esc, 클릭·포커스, 다른 앱에서 호출, 게임 재시작, 절전 복귀 테스트

공식 거래소 직접 열기 및 검색 조건 복사, 수동 가격 입력, 출처별 거래 이력/추정가·갱신시각·가격 정보 없음 상태 검증

PoB 공유 코드/공식 .build 파일 지원 포맷 PoC, 출처·라이선스·버전 확인; 파일 크기/압축 해제 한도·손상 파일 테스트

목표 빌드 등록, 공개 프로필 링크 열람, 장비/스킬 젬/패시브 차이 및 희귀 아이템 목표 빌드 적합도 테스트

타인 프로필 자동 API 호출 0건, 공개 링크 수동 열람과 사용자 제공 데이터만 사용; 별도 허가 승인 게이트 확인

실제 플레이 중 overlay 지연·FPS/CPU/메모리 측정, 샘플 부족·프로필 미설정 테스트

배포·P1

adapter-static SPA fallback/SSR OFF 검증, 설치 패키지에서 별도 Node 서버 미사용 확인, 설치/삭제, 버전·체크섬, 의존성 취약점 점검, 코드 서명 검토 (미서명 배포 경고 고지)

공식 비제휴 문구, 앱 데이터 수집 범위, 제재 위험과 사용 방법 명시

API allowlist/헤더/429/401/403/오프라인/타임아웃 테스트, 구현 전 허용 범위 재확인; GGG 시간 경계 커서, poe.ninja 문서화 카테고리·ETag·프록시 캐시·동시 요청 제한·스키마 변경·오래된 데이터 표시 테스트

라이선스와 릴리스 노트, 정책 변경 시 provider 중단/기능 OFF 동작 검증

로컬 LLM Provider (P0 활성 체크리스트)

LlmProvider trait, DisabledProvider, 요청/이벤트 DTO 및 단위 테스트

Ollama 및 llama.cpp(사설 LAN OpenAI 호환) 로컬 스트리밍 어댑터만 구현

Provider/주소/모델/연결 테스트/취소/언어/토큰·요청 한도 설정 UI

LAN 인증이 필요한 경우 비밀정보를 OS 보안 저장소에 저장; 외부 AI 키 설정 UI·구현 제외

사용자 동의, 전송 데이터 미리보기 및 민감정보 필터, LAN/TLS 및 endpoint 검증

동일 Rust 평가 결과 보존, 미확인 시세/티어/DPS 생성 방지, 구조화 출력/근거 검증

요청 ID, 취소, 중복 호출 제한, 401/403/429/timeout/서버 다운, 클라우드 자동 폴백/외부 AI 호출 금지 테스트

샤오신패드 프로 2021 llama.cpp/필요시 Ollama PoC 및 응답·열·메모리·장시간 유지 실측

초기 빌드에 Claude/OpenAI 클라우드 API·Claude Code/Codex SDK/CLI·외부 모델 설정 UI가 포함되지 않았는지 확인

11. 성공 지표와 다음 작업

10회 이상 실제 아이템 판별 작업에서 기존 브라우저 전환 방식 대비 판단 시간 감소 여부를 기록 (초기 타깃 30% 감소, 실측 필요).

주 사용 아이템 유형의 핵심 필드 파싱 성공률, unknown 옵션 비율, 비교 오류율, 네트워크 오류/제한 이벤트, 오버레이 P95/프레임 영향을 별도로 기록.

최초 작업: ADR-001(정책 경계 및 데이터 원칙), ADR-002(Rust/Tauri/SvelteKit SPA 결정, IPC 경계와 자원 예산), ADR-003(통합 런처, 지정 PC 확인 자동화 및 카카오 인증 경계), ADR-004(LLM Provider 경계·태블릿 추론·LAN 데이터 정책·고도화 범위 분리), ADR-005(GGG/poe.ninja 공개 Market Provider, 캐시 프록시 및 타인 빌드 권한 경계), 공식 실행 흐름·OS 상태 감지 PoC, Tauri + SvelteKit 정적 SPA 독립 창/수동 클립보드 PoC, 한·영 아이템 원문 fixture 확보. 1주차에는 희귀 아이템 감정과 장비 비교까지 얇게 연결한 vertical slice를 검증한다.

12. 참고 문서 (2026-12-18~19 확인)

GGG Path of Exile 1 & 2 Terms of Use — 7, 17, 22, 23조.

GGG Developer Docs — Third-Party Policy, Getting Started, Available Resources, Developer Guidelines, Rate Limits.

GGG API Reference — POE2 지원 범위와 Currency Exchange.

GGG OAuth 권한 문서 — 계정 캐릭터와 서버 전용 service scope.

poe.ninja 공개 API, 유니크 시세 기능 — 공개 Economy 범위·캐싱·비경제 API 금지.

poe.ninja 랭킹 데이터 안내, OAuth 캐릭터 등록 — 상세 타인 프로필 수집 경로/특별 권한은 미확인.

PoB2 변경 이력 — 빌드 공유 및 공식 .build export; 자체 importer 호환성 검증 필요.

Exiled Exchange 2 — 시세 조회 경쟁 도구.

Path of Building 2 Community — 오프라인 빌드 계산 기능 벤치마크.

POE2 Unofficial Launcher — Windows 런처 벤치마크, AGPL-3.0.

POE2 Quick Launch for Kakao — 브라우저 확장 실행 UX 벤치마크, MIT.

카카오게임즈 지정 PC 서비스, POE2 공식 고객센터 — PC 확인/공식 스타터 절차.

Ollama Linux ARM64 설치, Ollama Chat API, Ollama 다운로드 OS 목록 — Android 별도 공식 설치 미지원.

llama.cpp Android,
llama.cpp Server — Termux 및 호환 API, Qwen2.5 1.5B — 경량 후보.

Claude Messages API, Claude Code programmatic, Claude Code legal/compliance — 제품 통합 인증 제약. (고도화 참고 전용)

OpenAI API, Codex noninteractive, Codex SDK, Codex authentication — 공식 프로그램 연동 및 인증 방식. (고도화 참고 전용)

이 기획은 공식 정책 문서에 기초한 개발 리스크 평가이며 GGG의 개별 승인이나 실제 계정 제재 여부를 보증하지 않는다. 프로젝트 목적, 스택, 일정, 수치 목표는 현재 요구에 맞춘 제안이며 PoC 및 사용자 검증 후 확정한다.
