<script lang="ts">
  import { copyTradeChecklist, openTradeSite } from './api';
  import MarketPanel from './MarketPanel.svelte';
  import type { Assessment } from './types';

  let { data }: { data: Assessment } = $props();

  let preview = $state<string | null>(null);
  let message = $state<string | null>(null);
  let error = $state<string | null>(null);

  // A new item invalidates the previous checklist.
  $effect(() => {
    void data;
    preview = null;
    message = null;
    error = null;
  });

  async function copy() {
    error = null;
    try {
      preview = await copyTradeChecklist();
      message = '검색 조건을 클립보드에 복사했습니다. 거래소에서 붙여넣어 참고하세요.';
    } catch (e) {
      error = String(e);
    }
  }

  async function open() {
    error = null;
    try {
      await openTradeSite();
    } catch (e) {
      error = String(e);
    }
  }
</script>

<section class="trade">
  <div class="head">
    <strong>거래소 검색</strong>
    <span class="buttons">
      <button onclick={copy}>검색 조건 복사</button>
      <button onclick={open}>거래소 열기</button>
    </span>
  </div>
  {#if message}<p class="ok small">{message}</p>{/if}
  {#if error}<p class="err small">{error}</p>{/if}
  {#if preview}
    <details open>
      <summary class="small">복사한 내용 보기</summary>
      <pre>{preview}</pre>
    </details>
  {/if}
  <MarketPanel {data} />
</section>

<style>
  .trade { border-top: 1px solid var(--line); padding-top: 8px; display: flex; flex-direction: column; gap: 6px; }
  .head { display: flex; align-items: center; gap: 8px; }
  .buttons { margin-left: auto; display: flex; gap: 6px; }
  pre { margin: 4px 0 0; white-space: pre-wrap; font-size: 12px; background: #101216; padding: 8px; border-radius: 6px; max-height: 200px; overflow: auto; }
  .small { font-size: 12px; margin: 0; }
  .ok { color: var(--good); }
  .err { color: var(--bad); }
</style>
