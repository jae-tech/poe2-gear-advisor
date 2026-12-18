<script lang="ts">
  import { onMount } from 'svelte';
  import { listen } from '@tauri-apps/api/event';
  import ResultCard from '$lib/ResultCard.svelte';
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
  <button class="close" onclick={hideOverlay} aria-label="닫기">✕</button>
  {#if data}
    <ResultCard {data} />
  {:else}
    <p class="muted">핫키를 누르면 클립보드의 아이템을 감정합니다.</p>
  {/if}
</div>

<style>
  .frame { position: relative; padding: 14px; min-height: 100vh; background: rgba(20, 22, 26, 0.96); border: 1px solid var(--accent); }
  .close { position: absolute; top: 6px; right: 6px; padding: 0 6px; border: none; background: transparent; color: var(--muted); }
</style>
