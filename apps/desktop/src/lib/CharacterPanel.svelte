<script lang="ts">
  import { onMount } from 'svelte';
  import { listen } from '@tauri-apps/api/event';
  import { getCharacter, saveCharacter } from '$lib/api';
  import type { CharacterSettings, CharacterView } from '$lib/types';

  let view = $state<CharacterView | null>(null);
  let form = $state<CharacterSettings>({ name: null, str: null, dex: null, int: null, gameFolder: null });
  let message = $state<string | null>(null);

  const me = $derived(view?.candidates.find((c) => c.name === view?.settings.name));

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
    } catch (e) {
      message = String(e);
    }
  }
</script>

<section class="panel">
  <h2>내 캐릭터</h2>
  {#if me}
    <p><strong>{me.name}</strong> · {me.class} · {me.level}레벨</p>
  {:else}
    <p class="muted">캐릭터를 고르면 아이템마다 착용 가능 여부를 보여 줍니다.</p>
  {/if}
  {#if view && !view.logFound}
    <p class="muted">게임 기록 파일을 찾지 못했습니다. 아래에 게임 설치 폴더를 입력해 주세요.</p>
  {/if}
  <label>
    캐릭터
    <select bind:value={form.name}>
      <option value={null}>선택 안 함</option>
      {#each view?.candidates ?? [] as c}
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
  <button onclick={save}>저장</button>
  {#if message}<span class="muted">{message}</span>{/if}
  <p class="muted">
    레벨과 직업은 게임 기록 파일의 레벨업 줄에서만 읽습니다. 파티원도 목록에 나오니 본인 캐릭터를
    고르세요. 능력치는 기록에 없어 직접 입력합니다.
  </p>
</section>

<style>
  label { display: flex; flex-direction: column; gap: 4px; margin-bottom: 8px; }
  .stats { display: flex; gap: 8px; }
  .stats input { width: 80px; }
</style>
