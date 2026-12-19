<script lang="ts">
  import { onMount } from 'svelte';
  import { listen } from '@tauri-apps/api/event';
  import ResultCard from '$lib/ResultCard.svelte';
  import AiExplain from '$lib/AiExplain.svelte';
  import TradeHelper from '$lib/TradeHelper.svelte';
  import { hideOverlay } from '$lib/api';
  import type { Assessment } from '$lib/types';

  let data = $state<Assessment | null>(null);

  // Background opacity in percent. Text stays fully opaque. Only the overlay
  // window uses it, so it lives in that window's local storage.
  const OPACITY_KEY = 'overlay-opacity';
  const MIN_OPACITY = 20;
  const DEFAULT_OPACITY = 96;
  function savedOpacity() {
    const v = Number(localStorage.getItem(OPACITY_KEY));
    return v >= MIN_OPACITY && v <= 100 ? v : DEFAULT_OPACITY;
  }
  let opacity = $state(DEFAULT_OPACITY);
  function setOpacity(v: number) {
    opacity = v;
    localStorage.setItem(OPACITY_KEY, String(v));
  }

  onMount(() => {
    opacity = savedOpacity();
    // The window itself is transparent; the page must not paint behind the frame.
    document.documentElement.style.background = 'transparent';
    document.body.style.background = 'transparent';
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

<div class="frame" style="--alpha: {opacity}%">
  <div class="bar" data-tauri-drag-region>
    <span class="title" data-tauri-drag-region>⠿ 끌어서 이동</span>
    <input
      class="opacity"
      type="range"
      min={MIN_OPACITY}
      max="100"
      value={opacity}
      oninput={(e) => setOpacity(Number(e.currentTarget.value))}
      aria-label="배경 불투명도"
      title="배경 불투명도 {opacity}%"
    />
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
  .frame {
    /* Panels inside the cards follow the same opacity as the frame. */
    --panel: color-mix(in srgb, #2e373c var(--alpha), transparent);
    padding: 0 14px 14px; min-height: 100vh; border: 1px solid var(--accent);
    background: color-mix(in srgb, #232a2e var(--alpha), transparent);
    text-shadow: 0 0 3px #000, 0 0 2px #000;
  }
  .bar { display: flex; justify-content: space-between; align-items: center; height: 30px; margin: 0 -14px 8px; padding: 0 8px 0 12px; background: color-mix(in srgb, #1c2226 var(--alpha), transparent); border-bottom: 1px solid var(--line); cursor: move; user-select: none; }
  .title { color: var(--muted); font-size: 12px; }
  .opacity { width: 90px; margin-left: auto; margin-right: 8px; accent-color: var(--accent); cursor: pointer; }
  .close { padding: 0 8px; border: none; background: transparent; color: var(--muted); cursor: pointer; }
</style>
