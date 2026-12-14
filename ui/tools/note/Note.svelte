<script lang="ts">
  import { closeSelf, invoke } from "../../shared/tauri";

  let text = $state("");
  let loaded = $state(false);
  let status = $state("");
  let pinned = $state(true);
  let timer: ReturnType<typeof setTimeout> | undefined;
  let lastSaved = "";

  invoke<string>("note_load")
    .then((t) => {
      text = lastSaved = t;
      loaded = true;
    })
    .catch((e) => (status = String(e)));

  /** Grava agora se mudou. Debounce só enquanto se digita (nada de polling). */
  async function flush() {
    clearTimeout(timer);
    timer = undefined;
    if (!loaded || text === lastSaved) return;
    const snapshot = text;
    try {
      await invoke("note_save", { text: snapshot });
      lastSaved = snapshot;
      status = "Salvo";
    } catch (e) {
      status = String(e);
    }
  }

  function onInput() {
    status = "";
    clearTimeout(timer);
    timer = setTimeout(flush, 400);
  }

  async function close() {
    await flush();
    closeSelf();
  }

  async function togglePin() {
    pinned = !pinned;
    await invoke("window_set_always_on_top", { value: pinned }).catch((e) => (status = String(e)));
  }

  async function copyAll() {
    if (!text) return;
    await invoke("clipboard_write_text", { text });
    status = "Copiado";
  }

  function onKeydown(e: KeyboardEvent) {
    if (e.key === "Escape") {
      e.preventDefault();
      close();
    } else if (e.key === "s" && e.ctrlKey) {
      e.preventDefault();
      flush();
    }
  }
</script>

<svelte:window onkeydown={onKeydown} onblur={flush} />

<main>
  <!-- svelte-ignore a11y_autofocus -->
  <textarea
    data-testid="note-text"
    bind:value={text}
    oninput={onInput}
    disabled={!loaded}
    placeholder="Anote algo… (salva sozinho)"
    spellcheck="true"
    autofocus
  ></textarea>
  <footer>
    <span class="status" data-testid="note-status">{status}</span>
    <button
      data-testid="note-pin"
      class:active={pinned}
      title={pinned ? "Sempre por cima (clique para soltar)" : "Fixar por cima das janelas"}
      onclick={togglePin}>📌</button
    >
    <button title="Copiar tudo" onclick={copyAll}>Copiar</button>
    <button title="Abrir a pasta da nota" onclick={() => invoke("note_open_folder").catch((e) => (status = String(e)))}
      >Pasta</button
    >
  </footer>
</main>

<style>
  main {
    display: flex;
    flex-direction: column;
    height: 100vh;
  }
  textarea {
    flex: 1;
    resize: none;
    border: 0;
    padding: 12px 14px;
    background: transparent;
    color: var(--fg);
    font: 0.95rem/1.5 system-ui, "Segoe UI", sans-serif;
    outline: none;
    user-select: text;
  }
  footer {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 6px 8px;
    border-top: 1px solid var(--border);
  }
  .status {
    flex: 1;
    color: var(--fg-muted);
    font-size: 0.8rem;
  }
  button {
    font: inherit;
    font-size: 0.8rem;
    padding: 3px 9px;
    border-radius: 5px;
    border: 1px solid var(--border);
    background: transparent;
    color: var(--fg);
    cursor: pointer;
    opacity: 0.6;
  }
  button:hover,
  button.active {
    opacity: 1;
    border-color: var(--accent);
  }
</style>
