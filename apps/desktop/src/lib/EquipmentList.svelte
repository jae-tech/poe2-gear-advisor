<script lang="ts">
  import { onMount } from 'svelte';
  import { listen } from '@tauri-apps/api/event';
  import { getProfile } from '$lib/api';
  import type { Item } from '$lib/types';
  import { slotLabel } from '$lib/labels';

  let equipment = $state<[string, Item][]>([]);

  onMount(() => {
    const load = () => getProfile().then((p) => (equipment = Object.entries(p.equipment)));
    load();
    const un = listen('equipment-changed', load);
    return () => {
      un.then((f) => f());
    };
  });
</script>

<section class="panel">
  <h2>착용 장비</h2>
  {#if equipment.length}
    <ul>
      {#each equipment as [slot, item]}
        <li><span class="muted small">{slotLabel(slot)}</span> {item.name ?? item.baseType}</li>
      {/each}
    </ul>
  {:else}
    <p class="muted">등록한 장비가 없습니다. 등록하면 새 아이템과 비교합니다.</p>
  {/if}
  <a href="/builds">{equipment.length ? '장비 관리' : '장비 등록'}</a>
</section>

<style>
  ul { margin: 0 0 8px; padding: 0; list-style: none; }
  li { display: flex; gap: 8px; align-items: baseline; }
</style>
