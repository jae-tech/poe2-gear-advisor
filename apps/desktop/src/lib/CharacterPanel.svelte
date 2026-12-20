<script lang="ts">
  import { onMount } from 'svelte';
  import { listen } from '@tauri-apps/api/event';
  import { getCharacter, saveCharacter } from '$lib/api';
  import type { CharacterSettings, CharacterView } from '$lib/types';

  let view = $state<CharacterView | null>(null);
  let form = $state<CharacterSettings>({ name: null, str: null, dex: null, int: null, gameFolder: null });
  let message = $state<string | null>(null);

  const me = $derived(view?.current);

  onMount(() => {
    getCharacter().then((v) => {
      view = v;
      form = { ...v.settings };
    });
    // Keep what is being typed; only the log data is refreshed.
    const un = listen('character-changed', async () => (view = await getCharacter()));
    return () => {
      un.then((f) => f());
    };
  });

  async function save() {
    message = null;
    const num = (n: number | null) => (typeof n === 'number' && n >= 0 ? Math.floor(n) : null);
    try {
      view = await saveCharacter({
        name: form.name,
        str: num(form.str),
        dex: num(form.dex),
        int: num(form.int),
        gameFolder: form.gameFolder?.trim() || null
      });
      message = '저장했습니다.';
      // A success note goes away by itself; an error stays.
      setTimeout(() => {
        if (message === '저장했습니다.') message = null;
      }, 4000);
    } catch (e) {
      message = String(e);
    }
  }
</script>

<section class="panel">
  <h2>내 캐릭터</h2>
  {#if me}
    <p class="muted">{view?.settings.name ? '직접 고른 캐릭터' : '자동으로 고른 캐릭터'}</p>
  {:else}
    <p class="muted">레벨업이나 사망 기록이 생기면 캐릭터를 자동으로 잡습니다.</p>
  {/if}
  {#if view && !view.logFound}
    <p class="muted">게임 기록 파일을 찾지 못했습니다. 아래에 게임 설치 폴더를 입력해 주세요.</p>
  {/if}
  <details open={view ? !view.logFound : false}>
    <summary>바꾸기·능력치</summary>
  <label>
    캐릭터
    <select bind:value={form.name}>
      <option value={null}>자동</option>
      {#each (view?.candidates ?? []).filter((c) => !c.party) as c}
        <option value={c.name}>{c.name} ({c.class}, {c.level}레벨)</option>
      {/each}
    </select>
  </label>
  <div class="stats">
    <label>힘 <input type="number" min="0" bind:value={form.str} /></label>
    <label>민첩 <input type="number" min="0" bind:value={form.dex} /></label>
    <label>지능 <input type="number" min="0" bind:value={form.int} /></label>
  </div>
  <label>
    게임 설치 폴더 (비우면 자동)
    <input type="text" bind:value={form.gameFolder} />
  </label>
  <p class="muted">
    능력치는 비워 두어도 됩니다. 게임에서 복사한 아이템의 부족 표시로 판단합니다.
  </p>
  <button onclick={save}>저장</button>
  {#if message}<span class="muted">{message}</span>{/if}
  <p class="muted">
    자동은 파티원을 뺀 캐릭터 중 가장 최근에 레벨업하거나 사망한 캐릭터입니다. 캐릭터를 바꾼
    직후에 다르게 보이면 직접 고르세요. 거래 사이트에서 복사한 글에는 부족 표시가 없을 수 있습니다.
  </p>
  </details>
</section>

<style>
  label { display: flex; flex-direction: column; gap: 4px; margin-bottom: 8px; }
  .stats { display: flex; gap: 8px; }
  .stats input { width: 62px; }
  summary { cursor: pointer; margin-bottom: 8px; }
</style>
