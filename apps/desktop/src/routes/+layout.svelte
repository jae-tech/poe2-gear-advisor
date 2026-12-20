<script lang="ts">
  import { onMount } from 'svelte';
  import { page } from '$app/state';
  import 'pretendard/dist/web/variable/pretendardvariable-dynamic-subset.css';
  import '@fontsource/song-myung/400.css';
  import '../app.css';
  import { listen } from '@tauri-apps/api/event';
  import { game } from '$lib/game.svelte';
  import { onPortalStatus, resetStart } from '$lib/start.svelte';
  import { gameProcessRunning } from '$lib/api';

  let { children } = $props();

  const overlay = $derived(page.url.pathname.startsWith('/overlay'));
  const inSettings = $derived(
    page.url.pathname.startsWith('/settings') || page.url.pathname.startsWith('/builds')
  );
  const sub = [
    { href: '/settings', label: '일반' },
    { href: '/builds', label: '빌드·장비' },
    { href: '/settings/ai', label: 'AI·시세' }
  ];

  onMount(() => {
    if (window.location.pathname.startsWith('/overlay')) return;
    const check = () =>
      gameProcessRunning().then((r) => {
        // A game that is up ends whatever the start was still saying.
        if (r && !game.running) resetStart();
        game.running = r;
        game.checked = true;
      });
    check();
    const timer = setInterval(check, 3000);
    const unStart = listen<string>('portal-status', (e) => onPortalStatus(e.payload));
    return () => {
      clearInterval(timer);
      unStart.then((f) => f());
    };
  });
</script>

{#if !overlay}
  <header>
    <div class="inner">
      <strong class="brand">POE2 Advisor</strong>
      <nav aria-label="주 메뉴">
        <a href="/" aria-current={inSettings ? undefined : 'page'}>홈</a>
        <a href="/settings" aria-current={inSettings ? 'page' : undefined}>설정</a>
      </nav>
      <span class="state" class:on={game.running} role="status">
        {!game.checked ? '게임 확인 중' : game.running ? '● 게임 실행 중' : '○ 게임 꺼짐'}
      </span>
    </div>
    {#if inSettings}
      <nav class="inner sub" aria-label="설정 메뉴">
        {#each sub as s}
          <a href={s.href} aria-current={page.url.pathname === s.href ? 'page' : undefined}>{s.label}</a>
        {/each}
      </nav>
    {/if}
  </header>
{/if}

{@render children()}

<style>
  header { background: var(--field); border-bottom: 1px solid var(--line); }
  .inner { max-width: 1040px; margin: 0 auto; padding: 0 20px; display: flex; align-items: center; gap: 24px; }
  .brand { font-family: var(--display); font-weight: 400; font-size: 20px; color: var(--accent); }
  nav { display: flex; gap: 4px; }
  nav a { padding: 12px 14px; color: var(--muted); text-decoration: none; border-bottom: 3px solid transparent; }
  nav a[aria-current='page'] { color: var(--text); border-bottom-color: var(--accent); }
  .sub { gap: 4px; }
  .sub a { padding: 6px 10px; font-size: 13px; }
  .state { margin-left: auto; color: var(--muted); font-size: 13px; }
  .state.on { color: var(--good); }
</style>
