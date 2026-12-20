<script lang="ts">
  import type { Assessment } from './types';
  import { rarityLabel, slotLabel } from './labels';

  let { data }: { data: Assessment } = $props();

  const gradeLabel = { a: 'A', b: 'B', c: 'C', d: 'D' } as const;
  const confLabel = { low: '낮음', medium: '중간', high: '높음' } as const;

  const wearLabel = { ok: '착용 가능', blocked: '지금은 착용 불가', unsure: '착용 확인 필요' } as const;

  const v = $derived(data.verdict);
  const methodLabel = {
    salvageBench: '회수 작업대(퀄리티·룬 홈 있음)',
    disenchant: '마법사 상인 분해'
  } as const;
  const r = $derived(data.result);
  const item = $derived(data.item);
</script>

<section class="card">
  <header>
    <div>
      <h2>{item.name ?? item.baseType}</h2>
      <div class="muted">
        {item.baseType}{item.itemLevel ? ` · 아이템 레벨 ${item.itemLevel}` : ''} · {rarityLabel(item.rarity)}
      </div>
    </div>
    <div class="grade grade-{r.grade ?? 'none'}">
      <span class="g">{r.grade ? gradeLabel[r.grade] : '–'}</span>
      <span class="s">{r.score !== null ? r.score.toFixed(1) : '점수 없음'}</span>
    </div>
  </header>

  {#if data.wear}
    <div class="wear wear-{data.wear.status}">
      <strong>{wearLabel[data.wear.status]}</strong>
      {#if data.wear.reasons.length}<span class="small">{data.wear.reasons.join(' · ')}</span>{/if}
    </div>
  {/if}

  <div class="verdict verdict-{v.kind}">
    <div class="vhead">
      <strong>{v.labelKo}{v.slot ? ` → ${slotLabel(v.slot)}` : ''}</strong>
      {#if v.salvageMethod}<span class="muted small">{methodLabel[v.salvageMethod]}</span>{/if}
      {#if data.basis}<span class="muted small">{data.basis}</span>{/if}
    </div>
    <ul>{#each v.reasons as reason}<li>{reason}</li>{/each}</ul>
  </div>

  {#if data.comparisons.some((c) => c.compatible && c.rawDelta.length)}
    <details>
      <summary>장비 비교</summary>
      {#each data.comparisons.filter((c) => c.compatible) as c}
        <div class="cmp">
          <strong>{slotLabel(c.slot)}</strong>
          {#if c.score !== null}<span class="muted">점수 {c.score >= 0 ? '+' : ''}{c.score.toFixed(2)}</span>{/if}
          <ul>
            {#each c.rawDelta as d}
              <li class:neg={d.delta < 0}>
                {d.labelKo || d.canonicalStatId}: {d.before} → {d.after} ({d.delta >= 0 ? '+' : ''}{+d.delta.toFixed(1)})
              </li>
            {/each}
            {#each c.targetWarnings as w}<li class="neg">⚠ {w.message}</li>{/each}
          </ul>
        </div>
      {/each}
    </details>
  {/if}

  <div class="row">
    <span class="muted">신뢰도 {confLabel[r.confidence]}</span>
    <span class="market">{r.marketNote}</span>
  </div>

  {#if r.perMod.length}
    <ul class="mods">
      {#each r.perMod as m}
        <li class:ineffective={!m.effective} class:unsupported={!m.supported}>
          <span class="text">{m.text}</span>
          <span class="meta">
            {#if m.tier !== null}T{m.tier}{/if}
            {#if m.quality !== null}{Math.round(m.quality * 100)}%{/if}
            {#if !m.supported}미지원{:else if m.effective}유효{/if}
          </span>
        </li>
      {/each}
    </ul>
  {/if}

  {#if r.reasons.length}
    <ul class="reasons">
      {#each r.reasons as reason}<li>{reason}</li>{/each}
    </ul>
  {/if}

  {#if r.relevantArchetypes.length > 1}
    <div class="muted small">
      다른 빌드 유형:
      {r.relevantArchetypes
        .slice(1, 4)
        .map((a) => `${a.labelKo} ${a.score.toFixed(0)}`)
        .join(' · ')}
    </div>
  {/if}

  {#if r.unknowns.length}
    <details>
      <summary>인식하지 못한 줄 {r.unknowns.length}개</summary>
      <ul>{#each r.unknowns as u}<li>{u}</li>{/each}</ul>
    </details>
  {/if}

  <footer class="muted small">규칙 {r.ruleVersion} · 감정 점수는 가격이 아닙니다</footer>
</section>

<style>
  .card { display: flex; flex-direction: column; gap: 10px; }
  header { display: flex; justify-content: space-between; align-items: flex-start; gap: 12px; }
  .grade { text-align: center; min-width: 64px; }
  .grade .g { display: block; font-size: 28px; font-weight: 700; line-height: 1; }
  .grade .s { font-size: 12px; color: var(--muted); }
  .grade-a .g { color: var(--good); }
  .grade-b .g { color: #8bd16a; }
  .grade-c .g { color: var(--warn); }
  .grade-d .g { color: var(--bad); }
  .row { display: flex; gap: 10px; align-items: center; flex-wrap: wrap; }
  .tag { background: var(--raise); border: 1px solid var(--line); padding: 2px 8px; border-radius: 10px; }
  .market { margin-left: auto; color: var(--warn); }
  ul { margin: 0; padding-left: 18px; }
  .mods { list-style: none; padding: 0; display: flex; flex-direction: column; gap: 4px; }
  .mods li { display: flex; justify-content: space-between; gap: 8px; padding: 3px 6px; border-radius: 4px; background: var(--raise); }
  .mods li.ineffective { opacity: 0.6; }
  .mods li.unsupported { background: color-mix(in srgb, var(--warn) 16%, var(--raise)); }
  .meta { color: var(--muted); font-size: 12px; white-space: nowrap; }
  .reasons { color: var(--muted); font-size: 13px; }
  .small { font-size: 12px; }
  .verdict { border-left: 4px solid var(--line); background: var(--raise); padding: 8px 10px; border-radius: 4px; }
  .verdict .vhead { display: flex; justify-content: space-between; gap: 8px; font-size: 16px; }
  .verdict ul { margin-top: 4px; font-size: 13px; color: var(--muted); }
  .verdict-equip { border-color: var(--good); }
  .verdict-equipCaution { border-color: var(--warn); }
  .verdict-sell { border-color: var(--accent); }
  .verdict-keep { border-color: var(--keep); }
  .verdict-salvage { border-color: var(--bad); }
  .cmp { margin: 6px 0; }
  .neg { color: var(--bad); }
  .wear { display: flex; gap: 8px; align-items: baseline; flex-wrap: wrap; border-left: 4px solid var(--line); background: var(--raise); padding: 6px 10px; border-radius: 4px; }
  .wear-ok { border-color: var(--good); }
  .wear-blocked { border-color: var(--bad); }
  .wear-unsure { border-color: var(--warn); }
</style>
