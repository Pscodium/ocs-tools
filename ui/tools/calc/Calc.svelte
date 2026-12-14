<script lang="ts">
  import { explain } from "../../shared/calc";
  import { closeSelf, invoke } from "../../shared/tauri";

  /** Histórico só da sessão: fechar a janela descarta tudo (nada em disco). */
  let history = $state<{ expr: string; text: string }[]>([]);
  let input = $state("");
  let copied = $state("");

  const live = $derived.by(() => {
    try {
      return { result: explain(input), error: "" };
    } catch (e) {
      return { result: null, error: (e as Error).message };
    }
  });

  async function copy(text: string) {
    await invoke("clipboard_write_text", { text });
    copied = text;
  }

  async function commit() {
    const r = live.result;
    if (!r) return;
    history = [{ expr: input.trim(), text: r.text }, ...history].slice(0, 50);
    await copy(r.text);
    input = "";
  }

  function onKeydown(e: KeyboardEvent) {
    if (e.key === "Escape") closeSelf();
    else if (e.key === "Enter") {
      e.preventDefault();
      commit();
    } else if (e.key === "ArrowUp" && !input && history.length) {
      e.preventDefault();
      input = history[0].expr;
    }
  }
</script>

<main>
  <!-- svelte-ignore a11y_autofocus -->
  <input
    data-testid="calc-input"
    placeholder="2 * (3 + 4), 24px em rem, 1.5 GB em MB, 255 em hex…"
    bind:value={input}
    onkeydown={onKeydown}
    autofocus
    spellcheck="false"
  />
  <p class="live" data-testid="calc-result">
    {#if live.result}= {live.result.text}{:else if live.error && input.trim()}<span class="error">{live.error}</span>{/if}
  </p>

  <ul>
    {#each history as h, i (i + h.expr)}
      <li>
        <button data-testid="calc-history" title="Copiar" onclick={() => copy(h.text)}>
          <span class="expr">{h.expr}</span>
          <span class="value">= {h.text}</span>
        </button>
      </li>
    {/each}
  </ul>
  <p class="hint">
    {#if copied}Copiado: {copied}{:else}Enter copia · ↑ repete a última · Esc fecha{/if}
  </p>
</main>

<style>
  main {
    display: flex;
    flex-direction: column;
    height: 100vh;
    padding: 14px;
    gap: 6px;
  }
  input {
    font: 1.1rem ui-monospace, "Cascadia Mono", monospace;
    padding: 10px 12px;
    border-radius: 6px;
    border: 1px solid var(--border);
    background: transparent;
    color: var(--fg);
    outline: none;
  }
  input:focus {
    border-color: var(--accent);
  }
  .live {
    margin: 0;
    min-height: 1.6em;
    font: 1.3rem ui-monospace, "Cascadia Mono", monospace;
    user-select: text;
  }
  .error {
    font-size: 0.85rem;
    color: var(--danger);
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    flex: 1;
    overflow-y: auto;
  }
  li button {
    display: flex;
    justify-content: space-between;
    gap: 12px;
    width: 100%;
    padding: 6px 8px;
    border: 0;
    border-radius: 5px;
    background: transparent;
    color: var(--fg);
    font: 0.9rem ui-monospace, "Cascadia Mono", monospace;
    text-align: left;
    cursor: pointer;
  }
  li button:hover {
    background: var(--selection);
  }
  .expr {
    color: var(--fg-muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .value {
    white-space: nowrap;
  }
  .hint {
    margin: 0;
    color: var(--fg-muted);
    font-size: 0.8rem;
  }
</style>
