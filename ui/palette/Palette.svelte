<script lang="ts">
  // Só `core` (invoke): o módulo `window` puxa ~30 KB de classes que a paleta não usa.
  import { invoke } from "@tauri-apps/api/core";
  import { search } from "./fuzzy";

  interface Entry {
    toolId: string;
    commandId: string;
    title: string;
    subtitle: string;
    mode: "view" | "no-view" | "overlay";
  }

  let entries = $state<Entry[]>([]);
  let query = $state("");
  let selected = $state(0);
  let error = $state("");
  let list: HTMLUListElement | undefined = $state();

  const results = $derived(search(entries, query));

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
    list?.children[selected]?.scrollIntoView({ block: "nearest" });
  });

  function close() {
    // Destrói a janela (e a webview) no backend; nada fica escondido.
    invoke("plugin:window|close", { label: "palette" });
  }

  function run(entry: Entry | undefined) {
    if (!entry) return;
    invoke("run_command", { toolId: entry.toolId, commandId: entry.commandId }).catch(
      (e) => (error = String(e)),
    );
  }

  function onKeydown(e: KeyboardEvent) {
    switch (e.key) {
      case "Escape":
        close();
        break;
      case "ArrowDown":
        e.preventDefault();
        if (results.length) selected = (selected + 1) % results.length;
        break;
      case "ArrowUp":
        e.preventDefault();
        if (results.length) selected = (selected - 1 + results.length) % results.length;
        break;
      case "Enter":
        e.preventDefault();
        run(results[selected]);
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

  {#if error}
    <p class="message error" data-testid="palette-error">{error}</p>
  {:else if results.length === 0}
    <p class="message" data-testid="palette-empty">
      {entries.length ? "Nenhum resultado." : "Nenhuma ferramenta registrada."}
    </p>
  {:else}
    <ul bind:this={list} role="listbox">
      {#each results as entry, i (entry.toolId + "/" + entry.commandId)}
        <li
          role="option"
          aria-selected={i === selected}
          class:selected={i === selected}
          data-testid="palette-item"
          data-command={entry.toolId + "/" + entry.commandId}
          onmousemove={() => (selected = i)}
          onclick={() => run(entry)}
          onkeydown={undefined}
        >
          <span class="title">{entry.title}</span>
          <span class="subtitle">{entry.subtitle}</span>
        </li>
      {/each}
    </ul>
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
  li.selected {
    background: var(--selection);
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
