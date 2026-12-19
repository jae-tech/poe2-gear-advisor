<script lang="ts">
  import StartHeader from '$lib/StartHeader.svelte';
  import CharacterPanel from '$lib/CharacterPanel.svelte';
  import EquipmentList from '$lib/EquipmentList.svelte';
  import HistoryList from '$lib/HistoryList.svelte';
  import { assessText } from '$lib/api';

  let pasted = $state('');
  let error = $state<string | null>(null);

  async function assess() {
    error = null;
    try {
      await assessText(pasted);
      pasted = '';
    } catch (e) {
      error = String(e);
    }
  }
</script>

<main class="page">
  <StartHeader />
  <div class="columns">
    <aside>
      <CharacterPanel />
      <EquipmentList />
    </aside>
    <div class="feed">
      <HistoryList />
      <details class="panel">
        <summary>글을 붙여넣어 감정</summary>
        <textarea bind:value={pasted} rows="7" aria-label="아이템 글" placeholder="Ctrl+C로 복사한 아이템 글을 붙여넣으세요"></textarea>
        <button onclick={assess} disabled={!pasted.trim()}>감정</button>
        {#if error}<p class="err" role="alert">{error}</p>{/if}
      </details>
    </div>
  </div>
</main>

<style>
  .columns { display: grid; grid-template-columns: 260px minmax(0, 1fr); gap: 14px; align-items: start; }
  aside, .feed { display: flex; flex-direction: column; gap: 10px; }
  textarea { width: 100%; margin: 8px 0; font-family: Consolas, monospace; }
  summary { cursor: pointer; }
  .err { color: var(--bad); }
  @media (max-width: 760px) {
    .columns { grid-template-columns: 1fr; }
  }
</style>
