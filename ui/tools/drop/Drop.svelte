<!--
  ocs-drop: prateleira flutuante. Arquivos entram por drag-drop nativo e saem
  por drag nativo do SO (o backend chama SHDoDragDrop). Fechar esvazia tudo.
-->
<script lang="ts">
  import { onDestroy } from "svelte";
  import { listen } from "@tauri-apps/api/event";
  import { closeSelf, invoke } from "../../shared/tauri";
  import { humanSize } from "../share/format";
  import { clickSelect, dragIndices } from "./selection";

  interface Item {
    name: string;
    dir: boolean;
    size: number;
  }

  /** Distância (px) antes de virar arrasto; abaixo disso é clique. */
  const DRAG_THRESHOLD = 4;

  let items = $state<Item[]>([]);
  let selected = $state(new Set<number>());
  let anchor: number | null = null;
  let error = $state("");
  let press: { x: number; y: number; indices: number[] } | null = null;

  async function refresh() {
    try {
      items = await invoke<Item[]>("drop_state");
      selected = new Set([...selected].filter((i) => i < items.length));
    } catch (e) {
      error = String(e);
    }
  }

  async function call(cmd: string, args?: Record<string, unknown>) {
    error = "";
    try {
      await invoke(cmd, args);
    } catch (e) {
      error = String(e);
    }
    selected = new Set();
    anchor = null;
    await refresh();
  }

  function onPointerDown(e: PointerEvent, index: number | null) {
    if (e.button !== 0) return;
    const indices = index === null ? items.map((_, i) => i) : dragIndices(selected, index);
    press = { x: e.clientX, y: e.clientY, indices };
  }

  function onPointerMove(e: PointerEvent) {
    if (!press || !(e.buttons & 1)) return;
    if (Math.hypot(e.clientX - press.x, e.clientY - press.y) < DRAG_THRESHOLD) return;
    const indices = press.indices;
    press = null;
    // Botão ainda pressionado: o SO assume o arrasto a partir daqui.
    invoke("drop_drag_out", { indices }).catch((err) => (error = String(err)));
  }

  function onClick(e: MouseEvent, index: number) {
    selected = clickSelect(selected, index, anchor, { ctrl: e.ctrlKey, shift: e.shiftKey });
    if (!e.shiftKey) anchor = index;
  }

  const unlisten = listen("drop-changed", refresh);
  onDestroy(() => unlisten.then((f) => f()));
  refresh();

  function onKeydown(e: KeyboardEvent) {
    if (e.key === "Escape") closeSelf();
    else if (e.key === "Delete" && selected.size > 0) call("drop_remove", { indices: [...selected] });
    else if (e.key === "a" && e.ctrlKey) {
      e.preventDefault();
      selected = new Set(items.map((_, i) => i));
    }
  }
</script>

<svelte:window onkeydown={onKeydown} onpointermove={onPointerMove} onpointerup={() => (press = null)} />

<main>
  {#if items.length === 0}
    <section class="empty" data-testid="drop-empty">
      <p class="big">Arraste arquivos para cá</p>
      <p class="muted">Depois arraste daqui para outro lugar.</p>
    </section>
  {:else}
    <header>
      <!-- svelte-ignore a11y_no_static_element_interactions -->
      <div class="all" data-testid="drop-all" onpointerdown={(e) => onPointerDown(e, null)} title="Arraste para levar todos">
        ⠿ {items.length} {items.length === 1 ? "item" : "itens"}
      </div>
      <button onclick={() => call("drop_clear")} data-testid="drop-clear">Limpar</button>
    </header>
    <ul>
      {#each items as item, i (i)}
        <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
        <li
          class:selected={selected.has(i)}
          data-testid="drop-item"
          onpointerdown={(e) => onPointerDown(e, i)}
          onclick={(e) => onClick(e, i)}
          title={item.name}
        >
          <span class="icon">{item.dir ? "📁" : "📄"}</span>
          <span class="name">{item.name}</span>
          {#if !item.dir}<span class="muted size">{humanSize(item.size)}</span>{/if}
          <button
            class="remove"
            aria-label="Remover"
            data-testid="drop-remove"
            onpointerdown={(e) => e.stopPropagation()}
            onclick={(e) => {
              e.stopPropagation();
              call("drop_remove", { indices: [i] });
            }}>×</button
          >
        </li>
      {/each}
    </ul>
  {/if}
  {#if error}<p class="error" data-testid="drop-error">{error}</p>{/if}
</main>

<style>
  main {
    display: flex;
    flex-direction: column;
    gap: 8px;
    height: 100vh;
    padding: 10px;
  }
  .empty {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 6px;
    border: 2px dashed var(--border);
    border-radius: 12px;
    padding: 16px;
    text-align: center;
  }
  .big {
    font-size: 1.05rem;
    margin: 0;
  }
  .muted {
    color: var(--fg-muted);
    margin: 0;
  }
  header {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .all {
    flex: 1;
    padding: 6px 8px;
    border: 1px solid var(--border);
    border-radius: 8px;
    cursor: grab;
  }
  ul {
    flex: 1;
    margin: 0;
    padding: 0;
    list-style: none;
    overflow-y: auto;
  }
  li {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 6px 8px;
    border-radius: 6px;
    cursor: grab;
  }
  li.selected {
    background: var(--selection);
  }
  .name {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .size {
    font-size: 0.8rem;
  }
  button {
    font: inherit;
    color: inherit;
    background: transparent;
    border: 1px solid var(--border);
    border-radius: 6px;
    padding: 4px 10px;
    cursor: pointer;
  }
  .remove {
    border: none;
    padding: 0 4px;
    color: var(--fg-muted);
    visibility: hidden;
  }
  li:hover .remove {
    visibility: visible;
  }
  .error {
    color: var(--danger);
    margin: 0;
    font-size: 0.85rem;
  }
</style>
