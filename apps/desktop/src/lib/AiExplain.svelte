<script lang="ts">
  import { onMount } from 'svelte';
  import { listen } from '@tauri-apps/api/event';
  import { getLlmConfig, llmCancel, llmExplain } from './api';
  import type { Assessment, LlmConfig, LlmEvent } from './types';

  let { data }: { data: Assessment } = $props();

  let config = $state<LlmConfig | null>(null);
  let requestId = $state<number | null>(null);
  let text = $state('');
  let phase = $state<'idle' | 'waiting' | 'streaming' | 'done' | 'cancelled' | 'error'>('idle');
  let error = $state<string | null>(null);

  const enabled = $derived(config !== null && config.provider !== 'disabled');
  const busy = $derived(phase === 'waiting' || phase === 'streaming');

  // A different item invalidates the old explanation.
  $effect(() => {
    void data;
    requestId = null;
    text = '';
    phase = 'idle';
    error = null;
  });

  onMount(() => {
    getLlmConfig().then((c) => (config = c));
    const unConfig = listen('llm-config-changed', () => getLlmConfig().then((c) => (config = c)));
    const unEvent = listen<LlmEvent>('llm:event', (e) => {
      const ev = e.payload;
      if (requestId === null || ev.requestId !== requestId) return; // late or foreign event
      if (ev.kind === 'started') phase = 'streaming';
      else if (ev.kind === 'delta') text += ev.text ?? '';
      else if (ev.kind === 'completed') phase = 'done';
      else if (ev.kind === 'cancelled') phase = 'cancelled';
      else if (ev.kind === 'error') {
        phase = 'error';
        error = ev.message;
      }
    });
    return () => {
      unConfig.then((f) => f());
      unEvent.then((f) => f());
    };
  });

  async function ask() {
    text = '';
    error = null;
    phase = 'waiting';
    try {
      requestId = await llmExplain();
    } catch (e) {
      phase = 'error';
      error = String(e);
    }
  }
</script>

{#if enabled}
  <section class="ai">
    <div class="head">
      <strong>AI 설명</strong>
      <span class="muted small">{config?.modelId} (로컬)</span>
      {#if busy}
        <button onclick={() => llmCancel()}>취소</button>
      {:else}
        <button onclick={ask}>{phase === 'idle' ? 'AI 설명 보기' : '다시 요청'}</button>
      {/if}
    </div>
    {#if phase === 'waiting'}<p class="muted small">응답을 기다리는 중… (위 결과는 그대로입니다)</p>{/if}
    {#if text}<p class="text">{text}</p>{/if}
    {#if phase === 'cancelled'}<p class="muted small">취소했습니다.</p>{/if}
    {#if phase === 'error'}<p class="err">{error}</p>{/if}
    <p class="muted small">AI는 위 결과를 풀어 설명할 뿐이며 점수와 판정은 바꾸지 않습니다. 틀릴 수 있습니다.</p>
  </section>
{/if}

<style>
  .ai { border-top: 1px solid var(--line); padding-top: 8px; display: flex; flex-direction: column; gap: 6px; }
  .head { display: flex; align-items: center; gap: 8px; }
  .head button { margin-left: auto; }
  .text { margin: 0; white-space: pre-wrap; line-height: 1.5; }
  .small { font-size: 12px; margin: 0; }
  .err { color: var(--bad); margin: 0; font-size: 13px; }
</style>
