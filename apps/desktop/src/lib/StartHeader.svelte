<script lang="ts">
  import { onMount } from 'svelte';
  import { listen } from '@tauri-apps/api/event';
  import { game } from '$lib/game.svelte';
  import { beginStart, start } from '$lib/start.svelte';
  import { cancelStart, getCharacter, showPortal } from '$lib/api';
  import type { CharacterView } from '$lib/types';

  const steps = ['로그인', '지정 PC 확인', '스타터', '게임 실행'];

  let view = $state<CharacterView | null>(null);

  const me = $derived(view?.current ?? null);
  const inProgress = $derived(!game.running && (start.busy || start.problem !== null));

  onMount(() => {
    const load = () => getCharacter().then((v) => (view = v));
    load();
    const unCharacter = listen('character-changed', load);
    return () => {
      unCharacter.then((f) => f());
    };
  });
</script>

<section class="panel hero" class:compact={game.running}>
  <div class="who">
    {#if me}
      <h1>{me.name}</h1>
      <p>{me.level}레벨 {me.class}</p>
    {:else}
      <h1 class="empty">캐릭터를 기다리는 중</h1>
      {#if !game.running}
        <p class="muted">게임에서 레벨업하거나 사망하면 자동으로 잡힙니다.</p>
      {/if}
    {/if}
  </div>

  {#if !game.running}
    <div class="action">
      <button class="start" onclick={beginStart} disabled={start.busy}>
        {start.busy ? '시작하는 중…' : '게임 시작'}
      </button>
      {#if inProgress}
        <div class="links">
          <button class="link" onclick={showPortal}>시작 창 보기</button>
          <!-- Once the starter has run, there is nothing left to call off. -->
          {#if start.busy && start.step < 2}
            <button class="link" onclick={cancelStart}>시작 취소</button>
          {/if}
        </div>
      {/if}
    </div>
  {/if}

  {#if inProgress && start.step >= 0}
    <ol aria-label="게임 시작 진행">
      {#each steps as label, i}
        <li
          class:done={start.step > i}
          class:now={start.step === i}
          class:stuck={start.step === i && start.problem !== null}
          aria-current={start.step === i ? 'step' : undefined}
        >
          {label}
          <span class="status">
            {#if start.step > i}완료{:else if start.step === i}{start.problem ? '확인 필요' : '진행 중'}{:else}대기{/if}
          </span>
        </li>
      {/each}
    </ol>
  {/if}
  {#if !game.running && start.problem}<p class="problem" role="alert">{start.problem}</p>{/if}
</section>

<style>
  .hero { display: grid; grid-template-columns: 1fr auto; gap: 12px 20px; align-items: center; padding: 18px 20px; }
  h1 { font-family: var(--display); font-weight: 400; font-size: 34px; line-height: 1.2; margin: 0; overflow-wrap: anywhere; }
  h1.empty { font-size: 24px; color: var(--muted); }
  .who p { margin: 4px 0 0; }
  /* While playing the history matters more than the start. */
  .compact { padding: 8px 20px; }
  .compact .who { display: flex; align-items: baseline; gap: 12px; flex-wrap: wrap; }
  .compact h1 { font-size: 20px; }
  .compact p { margin: 0; }
  .action { display: flex; flex-direction: column; align-items: center; gap: 4px; }
  .start { background: var(--accent); border-color: var(--accent); color: var(--accent-ink); font-size: 18px; font-weight: 700; padding: 12px 40px; }
  .links { display: flex; gap: 8px; }
  .link { background: none; border: none; color: var(--muted); font-size: 12px; text-decoration: underline; }
  ol { grid-column: 1 / -1; display: grid; grid-template-columns: repeat(4, 1fr); gap: 4px; margin: 0; padding: 0; list-style: none; }
  li { border-top: 4px solid var(--line); padding-top: 6px; font-size: 12px; color: var(--muted); }
  .status { display: block; }
  li.done { border-color: var(--good); color: var(--text); }
  li.now { border-color: var(--accent); color: var(--accent); }
  li.stuck { border-color: var(--warn); color: var(--warn); }
  .problem { grid-column: 1 / -1; margin: 0; color: var(--warn); }
</style>
