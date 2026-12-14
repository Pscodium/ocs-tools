<script lang="ts">
  import { closeSelf, invoke } from "../shared/tauri";
  import { evaluate } from "../shared/calc";
  import { search } from "./fuzzy";
  import { toAccelerator } from "./hotkey";

  interface Entry {
    toolId: string;
    commandId: string;
    title: string;
    subtitle: string;
    mode: "view" | "no-view" | "overlay";
    hotkey: string | null;
    hotkeyEditable: boolean;
  }

  let entries = $state<Entry[]>([]);
  let query = $state("");
  let selected = $state(0);
  let error = $state("");
  let list: HTMLUListElement | undefined = $state();
  /** Editor de atalho aberto pelo botão direito. */
  let editing = $state<{ entry: Entry; captured: string | null; error: string } | null>(null);

  // Com o editor aberto os atalhos globais saem do ar para a tecla chegar aqui.
  let capturing = false;
  $effect(() => {
    const active = editing !== null;
    if (active !== capturing) {
      capturing = active;
      invoke("hotkey_capture", { active }).catch(() => {});
    }
  });

  const results = $derived(search(entries, query));
  /** ocs-calc: conta digitada na busca vira a primeira linha (Enter copia). */
  const calc = $derived(evaluate(query));
  const offset = $derived(calc ? 1 : 0);
  const total = $derived(results.length + offset);

  /** Primeira execução: o backend injeta o atalho da paleta ("" = nenhum). */
  const welcome = (window as unknown as { __OCS_WELCOME__?: string }).__OCS_WELCOME__;

  invoke<Entry[]>("registry_list")
    .then((list) => (entries = list))
    .catch((e) => (error = String(e)));

  // Nova busca → volta para o primeiro resultado.
  $effect(() => {
    query;
    selected = 0;
  });

  // Mantém o item selecionado visível ao navegar com as setas.
  $effect(() => {
    list?.children[selected - offset]?.scrollIntoView({ block: "nearest" });
  });

  function run(entry: Entry | undefined) {
    if (!entry) return;
    invoke("run_command", { toolId: entry.toolId, commandId: entry.commandId }).catch(
      (e) => (error = String(e)),
    );
  }

  async function copyCalc() {
    if (!calc) return;
    try {
      await invoke("calc_copy", { text: calc.text });
      closeSelf();
    } catch (e) {
      error = String(e);
    }
  }

  function openEditor(entry: Entry, e: MouseEvent) {
    e.preventDefault();
    if (entry.hotkeyEditable) editing = { entry, captured: null, error: "" };
  }

  /** `null` = padrão do manifest; `""` = nenhum. */
  async function saveHotkey(hotkey: string | null) {
    if (!editing) return;
    const { entry } = editing;
    try {
      const final = await invoke<string | null>("hotkey_set", {
        toolId: entry.toolId,
        commandId: entry.commandId,
        hotkey,
      });
      entries = entries.map((x) => (x === entry ? { ...x, hotkey: final } : x));
      editing = null;
    } catch (err) {
      if (editing) editing.error = String(err);
    }
  }

  function onEditorKeydown(e: KeyboardEvent) {
    if (!editing) return;
    e.preventDefault();
    if (e.key === "Escape") editing = null;
    else if (e.key === "Enter" && editing.captured) saveHotkey(editing.captured);
    else {
      const acc = toAccelerator(e);
      if (acc) editing = { ...editing, captured: acc, error: "" };
    }
  }

  function onKeydown(e: KeyboardEvent) {
    if (editing) return onEditorKeydown(e);
    switch (e.key) {
      case "Escape":
        // Destrói a janela (e a webview) no backend; nada fica escondido.
        closeSelf();
        break;
      case "ArrowDown":
        e.preventDefault();
        if (total) selected = (selected + 1) % total;
        break;
      case "ArrowUp":
        e.preventDefault();
        if (total) selected = (selected - 1 + total) % total;
        break;
      case "Enter":
        e.preventDefault();
        if (calc && selected === 0) copyCalc();
        else run(results[selected - offset]);
        break;
    }
  }
</script>

<svelte:window onkeydown={onKeydown} />

<main>
  <!-- svelte-ignore a11y_autofocus -->
  <input
    data-testid="palette-search"
    placeholder="Buscar ferramenta…"
    bind:value={query}
    autofocus
    spellcheck="false"
  />

  {#if welcome !== undefined && !query}
    <p class="welcome" data-testid="palette-welcome">
      O OCS Tools fica na bandeja do Windows, sem gastar nada enquanto espera.
      {#if welcome}Abra esta paleta de qualquer lugar com <kbd>{welcome}</kbd>.{:else}Clique no ícone da bandeja para abrir esta paleta.{/if}
      Botão direito num item muda o atalho dele.
    </p>
  {/if}

  {#if calc}
    <!-- svelte-ignore a11y_click_events_have_key_events -->
    <div
      class="calc"
      class:selected={selected === 0}
      role="option"
      aria-selected={selected === 0}
      tabindex="-1"
      data-testid="palette-calc"
      onmousemove={() => (selected = 0)}
      onclick={copyCalc}
    >
      <span class="calc-value">= {calc.text}</span>
      <span class="subtitle">Enter copia</span>
    </div>
  {/if}

  {#if error}
    <p class="message error" data-testid="palette-error">{error}</p>
  {:else if results.length === 0 && !calc}
    <p class="message" data-testid="palette-empty">
      {entries.length ? "Nenhum resultado." : "Nenhuma ferramenta registrada."}
    </p>
  {:else}
    <ul bind:this={list} role="listbox">
      {#each results as entry, j (entry.toolId + "/" + entry.commandId)}
        {@const i = j + offset}
        <li
          role="option"
          aria-selected={i === selected}
          class:selected={i === selected}
          data-testid="palette-item"
          data-command={entry.toolId + "/" + entry.commandId}
          onmousemove={() => (selected = i)}
          onclick={() => run(entry)}
          oncontextmenu={(e) => openEditor(entry, e)}
          onkeydown={undefined}
        >
          <span class="title">{entry.title}</span>
          <span class="meta">
            {#if entry.hotkey}<kbd data-testid="palette-hotkey">{entry.hotkey}</kbd>{/if}
            <span class="subtitle">{entry.subtitle}</span>
          </span>
        </li>
      {/each}
    </ul>
  {/if}

  {#if editing}
    <div class="editor" data-testid="hotkey-editor" role="dialog" aria-label="Editar atalho">
      <p class="editor-title">Atalho de <strong>{editing.entry.title}</strong></p>
      <p class="captured" data-testid="hotkey-captured">
        {editing.captured ?? editing.entry.hotkey ?? "nenhum"}
      </p>
      <p class="editor-hint">
        {editing.captured ? "Enter salva · Esc cancela" : "Pressione a nova combinação…"}
      </p>
      {#if editing.error}<p class="error" data-testid="hotkey-error">{editing.error}</p>{/if}
      <div class="editor-actions">
        <button disabled={!editing.captured} onclick={() => saveHotkey(editing!.captured)}>Salvar</button>
        <button data-testid="hotkey-clear" onclick={() => saveHotkey("")}>Remover</button>
        <button data-testid="hotkey-reset" onclick={() => saveHotkey(null)}>Restaurar padrão</button>
        <button onclick={() => (editing = null)}>Cancelar</button>
      </div>
    </div>
  {/if}
</main>

<style>
  main {
    display: flex;
    flex-direction: column;
    height: 100vh;
  }
  input {
    font: inherit;
    font-size: 1.1rem;
    padding: 14px 16px;
    border: 0;
    border-bottom: 1px solid var(--border);
    background: transparent;
    color: var(--fg);
    outline: none;
  }
  .welcome {
    margin: 8px 10px 0;
    padding: 10px 12px;
    border-radius: 8px;
    background: var(--selection);
    font-size: 0.9rem;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 6px;
    overflow-y: auto;
    flex: 1;
  }
  li {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 9px 12px;
    border-radius: 6px;
    cursor: default;
  }
  .calc {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin: 6px 6px 0;
    padding: 9px 12px;
    border-radius: 6px;
    border: 1px solid var(--border);
  }
  .calc.selected {
    background: var(--selection);
  }
  .calc-value {
    font: 1.05rem ui-monospace, "Cascadia Mono", monospace;
    user-select: text;
  }
  li.selected {
    background: var(--selection);
  }
  .meta {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  kbd {
    font: 0.75rem ui-monospace, "Cascadia Mono", monospace;
    padding: 1px 6px;
    border: 1px solid var(--border);
    border-radius: 4px;
    color: var(--fg-muted);
  }
  main {
    position: relative;
  }
  .editor {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 6px;
    background: var(--bg);
    padding: 16px;
    text-align: center;
  }
  .editor p {
    margin: 0;
  }
  .captured {
    font: 1.4rem ui-monospace, "Cascadia Mono", monospace;
    padding: 8px 16px;
    border: 1px solid var(--border);
    border-radius: 6px;
    min-width: 200px;
  }
  .editor-hint {
    color: var(--fg-muted);
    font-size: 0.85rem;
  }
  .editor-actions {
    display: flex;
    gap: 8px;
    margin-top: 10px;
  }
  button {
    font: inherit;
    font-size: 0.85rem;
    padding: 5px 12px;
    border-radius: 5px;
    border: 1px solid var(--border);
    background: transparent;
    color: var(--fg);
  }
  button:hover:not(:disabled) {
    border-color: var(--accent);
  }
  button:disabled {
    opacity: 0.5;
  }
  .subtitle {
    color: var(--fg-muted);
    font-size: 0.85rem;
  }
  .message {
    margin: auto;
    color: var(--fg-muted);
  }
  .error {
    color: var(--danger);
    padding: 0 16px;
    text-align: center;
  }
</style>
