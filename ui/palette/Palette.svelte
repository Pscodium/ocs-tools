<script lang="ts">
  // Só `core` (invoke): o módulo `window` puxa ~30 KB de classes que a paleta não usa.
  import { invoke } from "@tauri-apps/api/core";

  let query = $state("");

  function onKeydown(e: KeyboardEvent) {
    // Fechar destrói a janela (e a webview) no backend; nada fica escondido.
    // Mesmo comando que `getCurrentWindow().close()` usa; liberado em capabilities/palette.json.
    if (e.key === "Escape") invoke("plugin:window|close", { label: "palette" });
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
  />
  <p class="empty" data-testid="palette-empty">Nenhuma ferramenta registrada ainda.</p>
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
  .empty {
    margin: auto;
    color: var(--fg-muted);
  }
</style>
