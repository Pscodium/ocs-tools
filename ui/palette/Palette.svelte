<script lang="ts">
  import { getCurrentWindow } from "@tauri-apps/api/window";

  let query = $state("");

  function onKeydown(e: KeyboardEvent) {
    // Fechar destrói a janela (e a webview) no backend; nada fica escondido.
    if (e.key === "Escape") getCurrentWindow().close();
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
