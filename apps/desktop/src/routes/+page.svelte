<script lang="ts">
  import { onMount } from 'svelte';
  import { listen } from '@tauri-apps/api/event';
  import ResultCard from '$lib/ResultCard.svelte';
  import {
    assessText,
    copySample,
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

  async function refresh() {
    status = await getStatus();
  }

  onMount(() => {
    refresh();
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
  <p><a href="/builds">빌드·장비 설정 →</a></p>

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
          오버레이가 떠 있는 동안 복사하면 자동 갱신
        </label>
        <button disabled title="0A단계에서 공식 경로 확인 후 구현">공식 게임 시작 (예정)</button>
      </div>
      <p class="muted small">
        게임을 켜지 않아도 됩니다. 위 두 옵션 중 하나를 켜면 핫키가 동작합니다. 핫키를 누르면
        클립보드를 읽고, 아이템이 아니면 아무것도 하지 않습니다. 오버레이가 떠 있는 동안에는
        Ctrl+C로 새 아이템을 복사하면 자동으로 갱신됩니다(키 입력을 대신 보내지는 않습니다).
      </p>
    {:else}
      <p class="muted">상태 불러오는 중…</p>
    {/if}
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
    {#if assessment}<ResultCard data={assessment} />{/if}
  </section>
</main>

<style>
  main { max-width: 760px; margin: 0 auto; padding: 20px; display: flex; flex-direction: column; gap: 14px; }
  .buttons { display: flex; gap: 10px; flex-wrap: wrap; align-items: center; }
  textarea { width: 100%; background: #101216; color: var(--text); border: 1px solid var(--line); border-radius: 6px; padding: 8px; font-family: Consolas, monospace; }
  .err { color: var(--bad); }
  .small { font-size: 12px; }
  kbd { background: #2a2f39; border: 1px solid var(--line); border-radius: 4px; padding: 1px 6px; }
</style>
