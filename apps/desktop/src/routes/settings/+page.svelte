<script lang="ts">
  import { onMount } from 'svelte';
  import { listen } from '@tauri-apps/api/event';
  import {
    copySample,
    findGameProcesses,
    openOfficialPage,
    saveLauncherSettings,
    getStatus,
    listSamples,
    setAutoRefresh,
    setManualReady,
    setMockGame
  } from '$lib/api';
  import type { AppStatus, SampleInfo } from '$lib/types';

  let status = $state<AppStatus | null>(null);
  let samples = $state<SampleInfo[]>([]);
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

  let confirmPc = $state(false);

  function setConfirmPc(on: boolean) {
    confirmPc = on;
    localStorage.setItem('portal-confirm-pc', on ? '1' : '0');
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
    confirmPc = localStorage.getItem('portal-confirm-pc') === '1';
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

  async function copy(id: string, label: string) {
    await copySample(id);
    notice = `"${label}"을(와) 클립보드에 복사했습니다. 핫키(${status?.hotkey})를 눌러 보세요.`;
  }

  const overlayLabel = { disabled: '대기 안 함', ready: '준비됨', visible: '표시 중' } as const;
</script>

<main class="page">
  <section class="panel">
    <h2>오버레이</h2>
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
    <label>
      <input type="checkbox" checked={confirmPc} onchange={(e) => setConfirmPc(e.currentTarget.checked)} />
      지정 PC 확인도 자동 (PC 정보 수집에 매번 동의합니다)
    </label>
    <p class="muted">
      홈의 "게임 시작"은 창을 띄우지 않고 공식 페이지를 열어, 카카오가 기억하는 첫 번째 계정으로
      로그인한 뒤 게임 시작을 누릅니다. 처음 한 번은 직접 로그인하며 "간편로그인 정보 저장"을 켜세요.
      앱은 비밀번호를 다루지 않습니다. 직접 하실 일이 생기면 창이 나타납니다. 스타터는 묻지 않고 바로
      실행합니다. 자동 누르기는 약관상 문제가 될 수 있습니다.
    </p>
  </section>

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
      감지는 프로세스 이름만 확인합니다.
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

</main>

<style>
  .buttons { display: flex; gap: 10px; flex-wrap: wrap; align-items: center; }
  .form { display: flex; flex-direction: column; gap: 8px; margin-bottom: 8px; }
  .form label { display: flex; flex-direction: column; gap: 3px; font-size: 13px; }
  kbd { background: var(--raise); border: 1px solid var(--line); border-radius: 4px; padding: 1px 6px; }
</style>
