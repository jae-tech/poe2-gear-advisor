<script lang="ts">
  import { onMount } from 'svelte';
  import {
    archetypeWeights,
    clearEquipment,
    getProfile,
    listArchetypes,
    listStats,
    saveProfileSettings,
    setEquipment
  } from '$lib/api';
  import type { ArchetypeInfo, BuildProfile, StatInfo } from '$lib/types';

  const SLOTS: [string, string][] = [
    ['ring1', '반지 1'],
    ['ring2', '반지 2'],
    ['amulet', '목걸이'],
    ['belt', '허리띠'],
    ['helmet', '투구'],
    ['body', '갑옷'],
    ['gloves', '장갑'],
    ['boots', '장화'],
    ['shield', '방패']
  ];
  const TARGETS: [string, string][] = [
    ['fire_resistance', '화염 저항 합계 목표'],
    ['cold_resistance', '냉기 저항 합계 목표'],
    ['lightning_resistance', '번개 저항 합계 목표'],
    ['chaos_resistance', '카오스 저항 합계 목표']
  ];

  let profile = $state<BuildProfile | null>(null);
  let archetypes = $state<ArchetypeInfo[]>([]);
  let stats = $state<StatInfo[]>([]);
  let archetype = $state('');
  let weights = $state<Record<string, number>>({});
  let thresholds = $state<Record<string, number>>({});
  let pasteText = $state<Record<string, string>>({});
  let message = $state<string | null>(null);
  let error = $state<string | null>(null);

  function apply(p: BuildProfile) {
    profile = p;
    archetype = p.archetype ?? '';
    weights = { ...p.weights };
    thresholds = { ...p.thresholds };
  }

  onMount(async () => {
    [archetypes, stats] = await Promise.all([listArchetypes(), listStats()]);
    apply(await getProfile());
  });

  async function guard<T>(f: () => Promise<T>, ok: string) {
    error = null;
    message = null;
    try {
      await f();
      message = ok;
    } catch (e) {
      error = String(e);
    }
  }

  const saveSettings = () =>
    guard(async () => apply(await saveProfileSettings(archetype || null, weights, thresholds)), '저장했습니다.');

  async function fillWeights() {
    if (archetype) weights = await archetypeWeights(archetype);
  }

  const register = (slot: string) =>
    guard(async () => {
      apply(await setEquipment(slot, pasteText[slot] ?? ''));
      pasteText[slot] = '';
    }, '장비를 등록했습니다.');

  const clear = (slot: string) => guard(async () => apply(await clearEquipment(slot)), '장비를 해제했습니다.');

  function summary(slot: string): string | null {
    const item = profile?.equipment[slot];
    if (!item) return null;
    const mods = item.mods.filter((m) => m.kind !== 'unknown').length;
    return `${item.name ?? item.baseType} · ${item.baseType} · 옵션 ${mods}개`;
  }
</script>

<main>
  <p><a href="/">← 런처</a></p>
  <h1>빌드·장비</h1>
  <p class="muted small">
    여기서 등록한 장비와 가중치로 오버레이가 "교체"를 판단합니다. 저장 위치는 이 PC의 앱 설정
    폴더입니다. 외부로 전송하지 않습니다.
  </p>
  {#if message}<p class="ok">{message}</p>{/if}
  {#if error}<p class="err">{error}</p>{/if}

  <section class="panel">
    <h2>빌드 유형과 목표</h2>
    <label>
      빌드 유형
      <select bind:value={archetype}>
        <option value="">(선택 안 함)</option>
        {#each archetypes as a}<option value={a.id}>{a.labelKo}</option>{/each}
      </select>
    </label>
    <p class="muted small">
      유형을 고르면 해당 유형의 기본 가중치를 씁니다. 아래 가중치를 직접 채우면 그 값이 우선합니다.
      "보관"과 "판매" 판정은 이 유형을 기준으로 나뉩니다.
    </p>
    <div class="grid">
      {#each TARGETS as [id, label]}
        <label>{label}
          <input type="number" min="0" placeholder="예: 75" bind:value={thresholds[id]} />
        </label>
      {/each}
    </div>
    <p class="muted small">목표는 등록한 장비의 합계 기준이며 캐릭터 최종 저항이 아닙니다. 0이면 사용 안 함.</p>
    <details>
      <summary>옵션 가중치 직접 설정</summary>
      <div class="buttons"><button onclick={fillWeights} disabled={!archetype}>유형 기본값으로 채우기</button></div>
      <div class="grid">
        {#each stats as st}
          <label title={st.exampleKo}>{st.exampleKo.replace('#', '□')}
            <input type="number" min="0" max="1" step="0.1" bind:value={weights[st.id]} />
          </label>
        {/each}
      </div>
    </details>
    <div class="buttons"><button onclick={saveSettings}>저장</button></div>
  </section>

  <section class="panel">
    <h2>장착 장비 등록</h2>
    <p class="muted small">게임에서 Ctrl+C로 복사한 아이템 텍스트를 슬롯에 붙여넣으세요. 현재는 반지·목걸이만 감정이 지원됩니다.</p>
    {#each SLOTS as [slot, label]}
      <div class="slot">
        <div class="slot-head">
          <strong>{label}</strong>
          <span class="muted small">{summary(slot) ?? '비어 있음'}</span>
          {#if profile?.equipment[slot]}<button onclick={() => clear(slot)}>해제</button>{/if}
        </div>
        <textarea rows="3" placeholder="아이템 텍스트 붙여넣기" bind:value={pasteText[slot]}></textarea>
        <button onclick={() => register(slot)} disabled={!pasteText[slot]?.trim()}>등록</button>
      </div>
    {/each}
  </section>
</main>

<style>
  main { max-width: 760px; margin: 0 auto; padding: 20px; display: flex; flex-direction: column; gap: 14px; }
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(240px, 1fr)); gap: 8px; margin: 8px 0; }
  label { display: flex; flex-direction: column; gap: 3px; font-size: 13px; }
  input, select, textarea { background: #101216; color: var(--text); border: 1px solid var(--line); border-radius: 6px; padding: 5px 8px; font: inherit; }
  textarea { width: 100%; font-family: Consolas, monospace; }
  .slot { border-top: 1px solid var(--line); padding: 8px 0; display: flex; flex-direction: column; gap: 6px; align-items: flex-start; }
  .slot-head { display: flex; gap: 10px; align-items: center; }
  .buttons { display: flex; gap: 10px; margin-top: 8px; }
  .small { font-size: 12px; }
  .ok { color: var(--good); }
  .err { color: var(--bad); }
</style>
