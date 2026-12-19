<script lang="ts">
  import { onMount } from 'svelte';
  import { listen } from '@tauri-apps/api/event';
  import ResultCard from '$lib/ResultCard.svelte';
  import AiExplain from '$lib/AiExplain.svelte';
  import TradeHelper from '$lib/TradeHelper.svelte';
  import CharacterPanel from '$lib/CharacterPanel.svelte';
  import {
    assessText,
    copySample,
    findGameProcesses,
    openOfficialPage,
    openPortal,
    savedLoginId,
    saveLogin,
    deleteLogin,
    saveLauncherSettings,
    getStatus,
    listSamples,
    setAutoRefresh,
    setManualReady,
    setMockGame
  } from '$lib/api';
  import type { Assessment, AppStatus, SampleInfo } from '$lib/types';

  let status = $state<AppStatus | null>(null);
  let samples = $state<SampleInfo[]>([]);
  let pasted = $state('');
  let assessment = $state<Assessment | null>(null);
  let error = $state<string | null>(null);
  let notice = $state<string | null>(null);
  let mode = $state<'mock' | 'real'>('mock');
  let processNames = $state('');
  let launcherUrl = $state('');
  let tradeUrl = $state('');
  let launcherMsg = $state<string | null>(null);
  let found = $state<string[] | null>(null);

  function syncLauncherForm(s: AppStatus) {
    mode = s.gameMode;
    processNames = s.processNames.join(', ');
    launcherUrl = s.launcherUrl ?? '';
    tradeUrl = s.tradeUrl ?? '';
  }

  async function saveLauncher() {
    launcherMsg = null;
    try {
      status = await saveLauncherSettings(mode, processNames, launcherUrl || null, tradeUrl || null);
      launcherMsg = '저장했습니다.';
    } catch (e) {
      launcherMsg = String(e);
    }
  }

  let loginId = $state<string | null>(null);
  let newId = $state('');
  let newPassword = $state('');

  async function startGame() {
    launcherMsg = null;
    try {
      await openPortal();
    } catch (e) {
      launcherMsg = String(e);
    }
  }

  async function storeLogin() {
    launcherMsg = null;
    try {
      await saveLogin(newId, newPassword);
      newPassword = '';
      newId = '';
      loginId = await savedLoginId();
    } catch (e) {
      launcherMsg = String(e);
    }
  }

  async function forgetLogin() {
    launcherMsg = null;
    try {
      await deleteLogin();
      loginId = null;
    } catch (e) {
      launcherMsg = String(e);
    }
  }

  async function openPage() {
    launcherMsg = null;
    try {
      await openOfficialPage();
    } catch (e) {
      launcherMsg = String(e);
    }
  }

  async function refresh() {
    status = await getStatus();
  }


  onMount(() => {
    savedLoginId().then((id) => (loginId = id));
    getStatus().then((s) => {
      status = s;
      syncLauncherForm(s);
    });
    listSamples().then((s) => (samples = s));
    const un = listen('status-changed', refresh);
    return () => {
      un.then((f) => f());
    };
  });

  async function run(text: string) {
    error = null;
    try {
      assessment = await assessText(text);
    } catch (e) {
      assessment = null;
      error = String(e);
    }
  }

  async function copy(id: string, label: string) {
    await copySample(id);
    notice = `"${label}"을(와) 클립보드에 복사했습니다. 핫키(${status?.hotkey})를 눌러 보세요.`;
  }

  const overlayLabel = { disabled: '대기 안 함', ready: '준비됨', visible: '표시 중' } as const;
</script>

<main>
  <h1>POE2 Gear Advisor <span class="muted small">개발 빌드</span></h1>
  <p><a href="/builds">빌드·장비 설정 →</a> · <a href="/settings">로컬 AI 설정 →</a></p>

  <section class="panel">
    <h2>런처 / 오버레이 상태</h2>
    {#if status}
      <p>
        오버레이: <strong>{overlayLabel[status.overlayState]}</strong> · 게임 감지:
        <strong>{status.gameMode === 'mock' ? '모의 모드' : '실제 감지'}</strong>
        ({status.gameRunning ? '실행 중' : '꺼짐'}) · 핫키 <kbd>{status.hotkey}</kbd>
        {status.hotkeyRegistered ? '' : '(등록 실패: 다른 앱이 사용 중일 수 있음)'}
      </p>
      <div class="buttons">
        <label>
          <input
            type="checkbox"
            checked={status.gameRunning}
            onchange={(e) => setMockGame(e.currentTarget.checked).then((s) => (status = s))}
          />
          게임 실행 중인 것으로 가정 (모의)
        </label>
        <label>
          <input
            type="checkbox"
            checked={status.overlayState !== 'disabled'}
            onchange={(e) => setManualReady(e.currentTarget.checked).then((s) => (status = s))}
          />
          수동으로 오버레이 준비
        </label>
        <label>
          <input
            type="checkbox"
            checked={status.autoRefresh}
            onchange={(e) => setAutoRefresh(e.currentTarget.checked).then((s) => (status = s))}
          />
          아이템을 복사(Ctrl+C)하면 오버레이 자동 표시
        </label>
        <button onclick={openPage} disabled={!status.launcherUrl}>공식 홈페이지 열기</button>
      </div>
      <p class="muted small">
        게임을 켜지 않아도 됩니다. 위 두 옵션 중 하나를 켜면 동작합니다. 아이템을 Ctrl+C로 복사하면
        오버레이가 뜨고, 핫키를 누르면 닫거나 다시 엽니다. 아이템이 아닌 복사는 무시하며 키 입력을
        감시하거나 대신 보내지 않습니다.
      </p>
    {:else}
      <p class="muted">상태 불러오는 중…</p>
    {/if}
  </section>

  <section class="panel">
    <h2>게임 시작</h2>
    <button onclick={startGame}>게임 시작</button>
    {#if loginId}
      <p>저장된 계정: <strong>{loginId}</strong> <button onclick={forgetLogin}>삭제</button></p>
    {:else}
      <form
        class="login"
        onsubmit={(e) => {
          e.preventDefault();
          storeLogin();
        }}
      >
        <input type="text" placeholder="카카오계정" autocomplete="off" bind:value={newId} />
        <input type="password" placeholder="비밀번호" autocomplete="off" bind:value={newPassword} />
        <button type="submit">저장</button>
      </form>
    {/if}
    <p class="muted">
      버튼을 누르면 공식 페이지에서 저장한 계정으로 로그인하고 게임 시작을 누릅니다. 비밀번호는 이 PC의
      Windows 자격 증명 관리자에만 저장하고 accounts.kakao.com 로그인 화면에만 입력합니다. 추가
      인증·캡차·지정 PC 확인은 직접 하셔야 합니다. 자동 로그인은 약관 위반으로 계정이 제재될 수
      있습니다.
    </p>
  </section>

  <CharacterPanel />

  <section class="panel">
    <h2>게임 감지·공식 시작 설정</h2>
    <div class="form">
      <label>
        게임 감지 방식
        <select bind:value={mode}>
          <option value="mock">모의 (게임 없이 테스트)</option>
          <option value="real">실제 (프로세스 이름으로 감지)</option>
        </select>
      </label>
      <label>
        게임 프로세스 이름 (쉼표로 구분)
        <input bind:value={processNames} />
      </label>
      <label>
        공식 홈페이지 주소 (https, daum.net · kakaogames.com · kakao.com · pathofexile.com 도메인만)
        <input bind:value={launcherUrl} placeholder="공식 POE2 홈페이지 주소를 브라우저에서 복사해 붙여넣기" />
      </label>
      <label>
        공식 거래소 주소 (같은 도메인 제한, 거래소 열기 버튼용)
        <input bind:value={tradeUrl} placeholder="공식 POE2 거래소 페이지 주소를 브라우저에서 복사해 붙여넣기" />
      </label>
    </div>
    <div class="buttons">
      <button onclick={saveLauncher}>저장</button>
      <button onclick={() => findGameProcesses().then((n) => (found = n))}>실행 중인 POE 프로세스 찾기</button>
    </div>
    {#if found}
      <p class="muted small">
        {found.length ? `찾은 이름: ${found.join(', ')} (위 칸에 복사해 쓰세요)` : '찾지 못했습니다. 게임이 켜진 상태에서 눌러야 합니다.'}
      </p>
    {/if}
    {#if launcherMsg}<p class="muted small">{launcherMsg}</p>{/if}
    <p class="muted small">
      로그인, 지정 PC 확인, 스타터는 공식 페이지에서 직접 진행합니다. 이 앱은 아이디·비밀번호·인증 정보를
      읽거나 저장하지 않고, 인증을 자동으로 승인하지 않습니다. 감지는 프로세스 이름만 확인합니다.
    </p>
  </section>

  <section class="panel">
    <h2>샘플 아이템</h2>
    <div class="buttons">
      {#each samples as s}
        <button onclick={() => copy(s.id, s.label)}>{s.label} 복사</button>
      {/each}
    </div>
    {#if notice}<p class="muted small">{notice}</p>{/if}
  </section>

  <section class="panel">
    <h2>붙여넣어 감정 (앱 안에서만)</h2>
    <textarea bind:value={pasted} rows="8" placeholder="Ctrl+C로 복사한 아이템 텍스트를 붙여넣으세요"></textarea>
    <div class="buttons"><button onclick={() => run(pasted)} disabled={!pasted.trim()}>감정</button></div>
    {#if error}<p class="err">{error}</p>{/if}
    {#if assessment}<ResultCard data={assessment} /><TradeHelper data={assessment} /><AiExplain data={assessment} />{/if}
  </section>
</main>

<style>
  .login { display: flex; gap: 8px; flex-wrap: wrap; margin-top: 8px; }
  main { max-width: 760px; margin: 0 auto; padding: 20px; display: flex; flex-direction: column; gap: 14px; }
  .buttons { display: flex; gap: 10px; flex-wrap: wrap; align-items: center; }
  textarea { width: 100%; background: #101216; color: var(--text); border: 1px solid var(--line); border-radius: 6px; padding: 8px; font-family: Consolas, monospace; }
  .err { color: var(--bad); }
  .form { display: flex; flex-direction: column; gap: 8px; margin-bottom: 8px; }
  .form label { display: flex; flex-direction: column; gap: 3px; font-size: 13px; }
  input, select { background: #101216; color: var(--text); border: 1px solid var(--line); border-radius: 6px; padding: 5px 8px; font: inherit; }
  .small { font-size: 12px; }
  kbd { background: #2a2f39; border: 1px solid var(--line); border-radius: 4px; padding: 1px 6px; }
</style>
