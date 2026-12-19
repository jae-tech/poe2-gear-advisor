<script lang="ts">
  import { onMount } from 'svelte';
  import { getProfile } from '$lib/api';
  import type { Item } from '$lib/types';

  let equipment = $state<[string, Item][]>([]);

  onMount(() => {
    getProfile().then((p) => (equipment = Object.entries(p.equipment)));
  });
</script>

<section class="panel">
  <h2>착용 장비</h2>
  {#if equipment.length}
    <ul>
      {#each equipment as [slot, item]}
        <li><span class="muted small">{slot}</span> {item.name ?? item.baseType}</li>
      {/each}
    </ul>
  {:else}
    <p class="muted">등록한 장비가 없습니다. 등록하면 새 아이템과 비교합니다.</p>
  {/if}
  <a href="/builds">장비 등록</a>
</section>

<style>
  ul { margin: 0 0 8px; padding: 0; list-style: none; }
  li { display: flex; gap: 8px; align-items: baseline; }
</style>
