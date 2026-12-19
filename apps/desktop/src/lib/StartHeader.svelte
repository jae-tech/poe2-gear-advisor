<script lang="ts">
  import { onMount } from 'svelte';
  import { listen } from '@tauri-apps/api/event';
  import { game } from '$lib/game.svelte';
  import { getCharacter, openPortal, showPortal } from '$lib/api';
  import type { CharacterView } from '$lib/types';

  const steps = ['로그인', '지정 PC 확인', '스타터', '게임 실행'];
  const stepOf: Record<string, number> = { working: 0, 'pc-check': 1, starting: 2 };

  let view = $state<CharacterView | null>(null);
  let step = $state(-1);
  let problem = $state<string | null>(null);

  const me = $derived(view?.current ?? null);
  const current = $derived(game.running ? steps.length - 1 : step);

  async function start() {
    problem = null;
    try {
      await openPortal(localStorage.getItem('portal-confirm-pc') === '1');
    } catch (e) {
      step = -1;
      problem = String(e);
    }
  }

  onMount(() => {
    const load = () => getCharacter().then((v) => (view = v));
    load();
    const unCharacter = listen('character-changed', load);
    const unStart = listen<string>('portal-status', (e) => {
      const status = e.payload;
      problem = null;
      if (status in stepOf) step = stepOf[status];
      else if (status === 'needs-player') problem = '직접 확인이 필요합니다. 열린 창에서 진행해 주세요.';
      else if (status === 'check-launcher') problem = '게임이 아직 켜지지 않았습니다. 런처 창을 확인해 주세요.';
      else step = -1;
    });
    return () => {
      unCharacter.then((f) => f());
      unStart.then((f) => f());
    };
  });
</script>

<section class="panel hero">
  <div class="who">
    {#if me}
      <h1>{me.name}</h1>
      <p>{me.level}레벨 {me.class}</p>
    {:else}
      <h1 class="empty">캐릭터를 기다리는 중</h1>
      <p class="muted">게임에서 레벨업하거나 사망하면 자동으로 잡힙니다.</p>
    {/if}
  </div>

  <div class="action">
    <button class="start" onclick={start} disabled={game.running}>
      {game.running ? '게임 실행 중' : '게임 시작'}
    </button>
    <button class="link" onclick={showPortal}>시작 창 보기</button>
  </div>

  <ol aria-label="게임 시작 진행">
    {#each steps as label, i}
      <li
        class:done={current > i || game.running}
        class:now={current === i && !game.running}
        class:stuck={current === i && problem !== null && !game.running}
        aria-current={current === i ? 'step' : undefined}
      >
        {label}
      </li>
    {/each}
  </ol>
  {#if problem}<p class="problem" role="alert">{problem}</p>{/if}
</section>

<style>
  .hero { display: grid; grid-template-columns: 1fr auto; gap: 12px 20px; align-items: center; padding: 18px 20px; }
  h1 { font-family: var(--display); font-weight: 400; font-size: 34px; line-height: 1.2; margin: 0; overflow-wrap: anywhere; }
  h1.empty { font-size: 24px; color: var(--muted); }
  .who p { margin: 4px 0 0; }
  .action { display: flex; flex-direction: column; align-items: center; gap: 4px; }
  .start { background: var(--accent); border-color: var(--accent); color: var(--accent-ink); font-size: 18px; font-weight: 700; padding: 12px 40px; }
  .start:disabled { background: var(--raise); border-color: var(--good); color: var(--good); opacity: 1; }
  .link { background: none; border: none; color: var(--muted); font-size: 12px; text-decoration: underline; }
  ol { grid-column: 1 / -1; display: grid; grid-template-columns: repeat(4, 1fr); gap: 4px; margin: 0; padding: 0; list-style: none; }
  li { border-top: 4px solid var(--line); padding-top: 6px; font-size: 12px; color: var(--muted); }
  li.done { border-color: var(--good); color: var(--text); }
  li.now { border-color: var(--accent); color: var(--accent); }
  li.stuck { border-color: var(--warn); color: var(--warn); }
  .problem { grid-column: 1 / -1; margin: 0; color: var(--warn); }
</style>
