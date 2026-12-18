<script lang="ts">
  import { onMount } from 'svelte';
  import { getLlmConfig, saveLlmConfig, testLlmConnection } from '$lib/api';
  import type { LlmConfig, LlmProvider } from '$lib/types';

  let config = $state<LlmConfig | null>(null);
  let models = $state<string[]>([]);
  let msg = $state<string | null>(null);
  let err = $state<string | null>(null);
  let busy = $state(false);

  const DEFAULT_ENDPOINT: Record<LlmProvider, string> = {
    disabled: 'http://127.0.0.1:11434',
    ollama: 'http://127.0.0.1:11434',
    openAiCompatible: 'http://127.0.0.1:8080'
  };

  onMount(async () => {
    config = await getLlmConfig();
  });

  function providerChanged(p: LlmProvider) {
    if (!config) return;
    const wasDefault = Object.values(DEFAULT_ENDPOINT).includes(config.endpoint);
    config.provider = p;
    if (wasDefault) config.endpoint = DEFAULT_ENDPOINT[p];
    models = [];
  }

  async function run(f: () => Promise<void>) {
    msg = null;
    err = null;
    busy = true;
    try {
      await f();
    } catch (e) {
      err = String(e);
    } finally {
      busy = false;
    }
  }

  const save = () =>
    run(async () => {
      config = await saveLlmConfig(config!);
      msg = '저장했습니다.';
    });

  const test = () =>
    run(async () => {
      models = await testLlmConnection(config!);
      msg = models.length
        ? `연결됐습니다. 모델 ${models.length}개를 찾았습니다.`
        : '연결됐지만 모델 목록이 비어 있습니다. 모델 이름을 직접 입력하세요.';
    });
</script>

<main>
  <p><a href="/">← 런처</a></p>
  <h1>로컬 AI 설정</h1>
  <p class="muted small">
    선택 기능입니다. 꺼 두어도 감정·비교·판정은 모두 동작합니다. AI는 계산된 결과를 풀어서 설명할 뿐
    점수나 판정을 바꾸지 않습니다.
  </p>

  {#if config}
    <section class="panel form">
      <label>
        AI 제공자
        <select value={config.provider} onchange={(e) => providerChanged(e.currentTarget.value as LlmProvider)}>
          <option value="disabled">사용 안 함</option>
          <option value="ollama">Ollama</option>
          <option value="openAiCompatible">llama.cpp 서버 (OpenAI 호환)</option>
        </select>
      </label>

      {#if config.provider !== 'disabled'}
        <label>
          서버 주소
          <input bind:value={config.endpoint} placeholder="http://192.168.0.20:8080" />
        </label>
        <p class="muted small">
          이 PC(127.0.0.1, localhost)나 같은 공유기의 사설 주소(192.168.x.x, 10.x.x.x, 172.16–31.x.x)만
          쓸 수 있습니다. 도메인 이름과 인터넷 주소는 막혀 있습니다. 서버는 외부 인터넷에 열지 마세요.
        </p>
        <label>
          모델 이름
          <input list="models" bind:value={config.modelId} placeholder="예: qwen2.5:1.5b" />
          <datalist id="models">{#each models as m}<option value={m}></option>{/each}</datalist>
        </label>
        <div class="row">
          <label>최대 응답 토큰
            <input type="number" min="32" max="2000" bind:value={config.maxOutputTokens} />
          </label>
          <label>제한 시간(초)
            <input type="number" min="5" max="600" bind:value={config.timeoutSecs} />
          </label>
        </div>
        {#if models.length}
          <div class="chips">
            {#each models as m}<button onclick={() => (config!.modelId = m)}>{m}</button>{/each}
          </div>
        {/if}
        <p class="warn small">
          "AI 설명"을 누르면 아이템 이름, 옵션 문구, 감정 결과와 판정 이유가 위 주소의 서버로 전송됩니다.
          게임 계정이나 로그인 정보는 보내지 않습니다. http 주소는 암호화되지 않으니 믿을 수 있는 내 네트워크에서만
          쓰세요.
        </p>
      {/if}

      <div class="row">
        <button onclick={save} disabled={busy}>저장</button>
        {#if config.provider !== 'disabled'}
          <button onclick={test} disabled={busy}>{busy ? '확인 중…' : '연결 테스트'}</button>
        {/if}
      </div>
      {#if msg}<p class="ok">{msg}</p>{/if}
      {#if err}<p class="err">{err}</p>{/if}
    </section>
  {/if}
</main>

<style>
  main { max-width: 760px; margin: 0 auto; padding: 20px; display: flex; flex-direction: column; gap: 14px; }
  .form { display: flex; flex-direction: column; gap: 10px; }
  label { display: flex; flex-direction: column; gap: 3px; font-size: 13px; }
  input, select { background: #101216; color: var(--text); border: 1px solid var(--line); border-radius: 6px; padding: 5px 8px; font: inherit; }
  .row { display: flex; gap: 12px; align-items: flex-end; }
  .chips { display: flex; gap: 6px; flex-wrap: wrap; }
  .small { font-size: 12px; margin: 0; }
  .warn { color: var(--warn); }
  .ok { color: var(--good); margin: 0; }
  .err { color: var(--bad); margin: 0; }
</style>
