<script lang="ts">
  import { onMount } from 'svelte';
  import { listen } from '@tauri-apps/api/event';
  import ResultCard from '$lib/ResultCard.svelte';
  import AiExplain from '$lib/AiExplain.svelte';
  import TradeHelper from '$lib/TradeHelper.svelte';
  import { hideOverlay } from '$lib/api';
  import type { Assessment } from '$lib/types';

  let data = $state<Assessment | null>(null);

  onMount(() => {
    const un = listen<Assessment>('overlay:result', (e) => (data = e.payload));
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') hideOverlay();
    };
    window.addEventListener('keydown', onKey);
    return () => {
      un.then((f) => f());
      window.removeEventListener('keydown', onKey);
    };
  });
</script>

<div class="frame">
  <div class="bar" data-tauri-drag-region>
    <span class="title" data-tauri-drag-region>⠿ 끌어서 이동</span>
    <button class="close" onclick={hideOverlay} aria-label="닫기">✕</button>
  </div>
  {#if data}
    <ResultCard {data} />
    <TradeHelper {data} />
    <AiExplain {data} />
  {:else}
    <p class="muted">핫키를 누르면 클립보드의 아이템을 감정합니다.</p>
  {/if}
</div>

<style>
  .frame { padding: 0 14px 14px; min-height: 100vh; background: rgba(20, 22, 26, 0.96); border: 1px solid var(--accent); }
  .bar { display: flex; justify-content: space-between; align-items: center; height: 30px; margin: 0 -14px 8px; padding: 0 8px 0 12px; background: #1a1d22; border-bottom: 1px solid var(--line); cursor: move; user-select: none; }
  .title { color: var(--muted); font-size: 12px; }
  .close { padding: 0 8px; border: none; background: transparent; color: var(--muted); cursor: pointer; }
</style>
