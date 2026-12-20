<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { listen } from '@tauri-apps/api/event';
  import ResultCard from '$lib/ResultCard.svelte';
  import AiExplain from '$lib/AiExplain.svelte';
  import TradeHelper from '$lib/TradeHelper.svelte';
  import { clearHistory, getHistory } from '$lib/api';
  import type { HistoryEntry, VerdictKind } from '$lib/types';

  type Group = 'equip' | 'sell' | 'salvage' | 'hold';
  const groupOf: Record<VerdictKind, Group> = {
    equip: 'equip',
    equipCaution: 'equip',
    sell: 'sell',
    keep: 'sell',
    salvage: 'salvage',
    hold: 'hold'
  };
  const filters: { id: Group | 'all'; label: string }[] = [
    { id: 'all', label: '전체' },
    { id: 'equip', label: '교체' },
    { id: 'sell', label: '판매·보관' },
    { id: 'salvage', label: '분해' },
    { id: 'hold', label: '보류' }
  ];
  const wearLabel = { ok: '착용 가능', blocked: '착용 불가', unsure: '착용 확인 필요' } as const;

  let entries = $state<HistoryEntry[]>([]);
  let filter = $state<Group | 'all'>('all');
  // Items are told apart by their own text: the list holds each one once.
  const keyOf = (e: HistoryEntry) => JSON.stringify(e.assessment.item);
  let open = $state<string | null>(null);
  /** An item appraised while another one was being read. */
  let fresh = $state<string | null>(null);
  let newest: string | null = null;
  let confirming = $state(false);

  const shown = $derived(
    entries
      .map((e, index) => ({ ...e, index, key: keyOf(e) }))
      .filter((e) => filter === 'all' || groupOf[e.assessment.verdict.kind] === filter)
  );
  const freshEntry = $derived(entries.find((e) => keyOf(e) === fresh) ?? null);

  async function showFresh() {
    open = fresh;
    fresh = null;
    await tick();
    document.querySelector<HTMLButtonElement>('.row[aria-expanded="true"]')?.focus();
  }

  const time = (at: number) =>
    new Date(at * 1000).toLocaleString('ko-KR', {
      month: 'numeric',
      day: 'numeric',
      hour: '2-digit',
      minute: '2-digit'
    });

  async function clear() {
    await clearHistory();
    confirming = false;
    open = null;
    fresh = null;
  }

  /** A new appraisal is never hidden, and never closes what is being read. */
  async function arrived() {
    entries = await getHistory();
    const key = entries.length ? keyOf(entries[0]) : null;
    if (key === null || key === newest) return;
    newest = key;
    filter = 'all';
    if (open === null || open === key) open = key;
    else fresh = key;
  }

  onMount(() => {
    getHistory().then((h) => {
      entries = h;
      newest = h.length ? keyOf(h[0]) : null;
    });
    const un = listen('history-changed', arrived);
    return () => {
      un.then((f) => f());
    };
  });
</script>

<div class="bar">
  <h2>감정 기록</h2>
  <div class="filters" role="group" aria-label="판정으로 거르기">
    {#each filters as f}
      <button aria-pressed={filter === f.id} onclick={() => (filter = f.id)}>{f.label}</button>
    {/each}
  </div>
</div>

{#if freshEntry}
  <button class="fresh" onclick={showFresh}>
    새로 감정: {freshEntry.assessment.item.name ?? freshEntry.assessment.item.baseType}
    ({freshEntry.assessment.verdict.labelKo}) 보기
  </button>
{/if}

{#if !entries.length}
  <p class="panel muted">
    게임에서 아이템에 마우스를 올리고 Ctrl+C를 누르면 여기에 쌓입니다. 감정 점수는 지금 희귀
    반지와 목걸이에만 나옵니다.
  </p>
{:else if !shown.length}
  <p class="panel muted">이 판정의 아이템은 아직 없습니다.</p>
{/if}

<ul>
  {#each shown as e (e.key)}
    {@const a = e.assessment}
    <li class="entry {groupOf[a.verdict.kind]}">
      <button class="row" aria-expanded={open === e.key} onclick={() => (open = open === e.key ? null : e.key)}>
        <span class="verdict">{a.verdict.labelKo}</span>
        <span class="item">
          <span class="name rarity-{a.item.rarity}">{a.item.name ?? a.item.baseType}</span>
          <span class="muted small">
            {a.item.name ? a.item.baseType : ''}
            {#if a.wear}<span class="wear-{a.wear.status}">{wearLabel[a.wear.status]}</span>{/if}
          </span>
        </span>
        <span class="score">
          <strong>{a.result.grade?.toUpperCase() ?? '–'}</strong>
          <span class="muted small">{a.result.score?.toFixed(1) ?? '점수 없음'}</span>
        </span>
        <span class="muted small when">{time(e.at)}</span>
        <svg class="chevron" viewBox="0 0 16 16" width="14" height="14" aria-hidden="true">
          <path d="M4 6l4 4 4-4" fill="none" stroke="currentColor" stroke-width="1.8" />
        </svg>
      </button>
      {#if open === e.key}
        <div class="detail">
          <ResultCard data={a} />
          {#if e.index === 0}<TradeHelper data={a} /><AiExplain data={a} />{/if}
        </div>
      {/if}
    </li>
  {/each}
</ul>

{#if entries.length}
  <div class="clear">
    {#if confirming}
      <span class="small">기록 {entries.length}개를 지웁니다. 되돌릴 수 없습니다.</span>
      <button onclick={clear}>지우기</button>
      <button onclick={() => (confirming = false)}>취소</button>
    {:else}
      <button onclick={() => (confirming = true)}>기록 지우기</button>
    {/if}
  </div>
{/if}

<style>
  .bar { display: flex; justify-content: space-between; align-items: center; gap: 8px; flex-wrap: wrap; }
  .bar h2 { margin: 0; }
  .filters { display: flex; gap: 4px; }
  .filters button { font-size: 12px; padding: 3px 10px; }
  .filters button[aria-pressed='true'] { background: var(--accent); border-color: var(--accent); color: var(--accent-ink); }
  p { margin: 0; }
  .fresh { text-align: left; border-color: var(--accent); }
  ul { margin: 0; padding: 0; list-style: none; display: flex; flex-direction: column; gap: 6px; }
  .entry { --tone: var(--line); border-left: 6px solid var(--tone); border-radius: 4px; background: color-mix(in srgb, var(--tone) 14%, var(--panel)); }
  .entry.equip { --tone: var(--good); }
  .entry.sell { --tone: var(--accent); }
  .entry.salvage { --tone: var(--bad); }
  .entry.hold { --tone: var(--keep); }
  .row { width: 100%; display: grid; grid-template-columns: 76px 1fr 56px 84px 14px; gap: 10px; align-items: center; text-align: left; background: none; border: 1px solid transparent; }
  /* Lifted towards the text colour to stay readable on the tinted row. */
  .verdict { font-weight: 700; color: color-mix(in srgb, var(--tone) 55%, var(--text)); }
  .row .muted { color: color-mix(in srgb, var(--muted) 55%, var(--text)); }
  .chevron { color: var(--muted); }
  .row[aria-expanded='true'] .chevron { transform: rotate(180deg); }
  .item { display: flex; flex-direction: column; min-width: 0; }
  .name { font-family: var(--display); font-size: 18px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .rarity-normal { color: var(--rarity-normal); }
  .rarity-magic { color: var(--rarity-magic); }
  .rarity-rare { color: var(--rarity-rare); }
  .rarity-unique { color: var(--rarity-unique); }
  .wear-blocked { color: var(--bad); }
  .wear-unsure { color: var(--warn); }
  .score { display: flex; flex-direction: column; align-items: center; line-height: 1.2; }
  .score strong { font-size: 20px; }
  .when { text-align: right; }
  .detail { padding: 10px 12px; border-top: 1px solid var(--line); background: var(--panel); display: flex; flex-direction: column; gap: 10px; }
  .clear { display: flex; justify-content: flex-end; align-items: center; gap: 8px; }
  .clear button { font-size: 12px; }
</style>
