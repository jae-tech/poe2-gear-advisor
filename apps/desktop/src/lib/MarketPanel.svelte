<script lang="ts">
  import { getMarketConfig, marketLookup } from './api';
  import type { Assessment, MarketSummary } from './types';

  let { data }: { data: Assessment } = $props();

  let enabled = $state(false);
  let busy = $state(false);
  let summary = $state<MarketSummary | null>(null);
  let error = $state<string | null>(null);

  // A new item invalidates the previous price lookup. Nothing is sent here:
  // lookups only start from the button.
  $effect(() => {
    void data;
    summary = null;
    error = null;
    getMarketConfig()
      .then((c) => (enabled = c.enabled))
      .catch(() => (enabled = false));
  });

  async function lookup() {
    busy = true;
    error = null;
    try {
      summary = await marketLookup();
    } catch (e) {
      summary = null;
      error = String(e);
    } finally {
      busy = false;
    }
  }

  const fmt = (n: number) => (Number.isInteger(n) ? String(n) : n.toFixed(2));
  const time = (t: number) => new Date(t * 1000).toLocaleTimeString('ko-KR');
</script>

{#if enabled}
  <section class="market">
    <div class="head">
      <strong>시세 확인</strong>
      <span class="muted small">감정 점수와는 별개입니다</span>
      <button class="go" onclick={lookup} disabled={busy}>{busy ? '조회 중…' : '시세 조회'}</button>
    </div>
    {#if error}<p class="err small">{error}</p>{/if}
    {#if summary}
      <div class="box">
        {#if summary.sampleCount === 0}
          <p class="small"><strong>판단 보류</strong> · 비슷한 매물을 찾지 못했습니다.</p>
        {:else}
          {#each summary.byCurrency as c}
            <p class="line">
              <strong>{c.currency}</strong>
              <span>{fmt(c.min)} ~ {fmt(c.max)} (중앙 {fmt(c.median)}) · {c.count}건</span>
            </p>
          {/each}
        {/if}
        <p class="muted small">
          등록된 <strong>희망 가격</strong>이며 실제 거래된 가격이 아닙니다. 낮은 가격순 {summary.sampleCount}건
          기준 (전체 {summary.totalMatches}건). 리그 {summary.league}, {time(summary.lookedUpAt)}{summary.fromCache ? ' (5분 내 저장된 결과)' : ''}.
        </p>
        {#if summary.caution}<p class="warn small">{summary.caution}</p>{/if}
        <details>
          <summary class="small">검색에 쓴 옵션</summary>
          <ul class="small">
            {#each summary.searchedMods as m}<li>{m}</li>{/each}
            {#each summary.skippedMods as m}<li class="muted">제외: {m}</li>{/each}
          </ul>
        </details>
      </div>
    {/if}
  </section>
{/if}

<style>
  .market { border-top: 1px solid var(--line); padding-top: 8px; display: flex; flex-direction: column; gap: 6px; }
  .head { display: flex; align-items: center; gap: 8px; }
  .go { margin-left: auto; }
  .box { background: #101216; border-radius: 6px; padding: 8px; display: flex; flex-direction: column; gap: 4px; }
  .line { margin: 0; display: flex; gap: 8px; }
  ul { margin: 4px 0 0; padding-left: 18px; }
  .small { font-size: 12px; margin: 0; }
  .warn { color: var(--warn); }
  .err { color: var(--bad); }
</style>
