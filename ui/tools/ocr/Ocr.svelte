<!--
  Overlay do OCR: frame congelado + seleção de área. Ao soltar, o Rust recorta,
  reconhece com o OCR do Windows e copia; o resultado aparece num cartão para
  conferir ou editar. Esc fecha (e libera o frame).
-->
<script lang="ts">
  import { onMount } from "svelte";
  import { closeSelf, invoke, showSelf } from "../../shared/tauri";
  import { drawFrame, fetchFrame } from "../../shared/frame";
  import RegionSelect from "../../shared/region-select/RegionSelect.svelte";
  import type { Rect } from "../../shared/region-select/rect";

  let canvas: HTMLCanvasElement;
  let size = $state<{ width: number; height: number; scale: number } | null>(null);
  let error = $state("");
  let busy = $state(false);
  /** `null` = ainda selecionando. */
  let text = $state<string | null>(null);
  let copied = $state(false);

  onMount(async () => {
    try {
      const frame = await fetchFrame();
      drawFrame(canvas, frame);
      size = { width: frame.width, height: frame.height, scale: frame.width / window.innerWidth };
    } catch (e) {
      error = String(e);
    }
    await showSelf();
  });

  async function select(region: Rect) {
    busy = true;
    error = "";
    try {
      text = await invoke<string>("ocr_region", { region });
      copied = text.length > 0;
    } catch (e) {
      error = String(e);
    } finally {
      busy = false;
    }
  }

  async function copyEdited() {
    if (text === null) return;
    try {
      await invoke("clipboard_write_text", { text });
      copied = true;
    } catch (e) {
      error = String(e);
    }
  }

  function key(e: KeyboardEvent) {
    if (e.key === "Escape") closeSelf();
    else if (text !== null && e.key === "Enter" && (e.ctrlKey || e.metaKey)) copyEdited().then(closeSelf);
  }
</script>

<svelte:window onkeydown={key} />

<canvas bind:this={canvas} class="frame"></canvas>
{#if size && text === null}
  <RegionSelect
    scale={size.scale}
    frameWidth={size.width}
    frameHeight={size.height}
    onselect={select}
    oncancel={closeSelf}
  />
{/if}

{#if text !== null}
  <div class="backdrop"></div>
  <section class="card" data-testid="ocr-result">
    {#if text}
      <header>
        <strong>{copied ? "Texto copiado" : "Texto reconhecido"}</strong>
        <span class="muted">Edite se quiser · Ctrl+Enter copia e fecha · Esc fecha</span>
      </header>
      <!-- svelte-ignore a11y_autofocus -->
      <textarea bind:value={text} oninput={() => (copied = false)} autofocus data-testid="ocr-text"></textarea>
      <footer>
        <button onclick={() => (text = null)}>Selecionar outra área</button>
        <button class="primary" onclick={() => copyEdited().then(closeSelf)}>Copiar e fechar</button>
      </footer>
    {:else}
      <header><strong>Nenhum texto encontrado nessa área.</strong></header>
      <footer>
        <button class="primary" onclick={() => (text = null)}>Tentar de novo</button>
        <button onclick={closeSelf}>Fechar</button>
      </footer>
    {/if}
  </section>
{:else}
  <p class="hint" class:error data-testid="ocr-hint">
    {error || (busy ? "Reconhecendo…" : "Arraste sobre o texto · Esc: cancelar")}
  </p>
{/if}

<style>
  .frame {
    position: fixed;
    inset: 0;
    width: 100vw;
    height: 100vh;
  }
  .backdrop {
    position: fixed;
    inset: 0;
    background: rgb(0 0 0 / 0.45);
  }
  .hint {
    position: fixed;
    top: 16px;
    left: 50%;
    transform: translateX(-50%);
    margin: 0;
    padding: 6px 12px;
    border-radius: 6px;
    background: var(--bg);
    border: 1px solid var(--border);
    color: var(--fg-muted);
    font-size: 12px;
    pointer-events: none;
  }
  .hint.error {
    color: var(--danger);
  }
  .card {
    position: fixed;
    left: 50%;
    top: 50%;
    transform: translate(-50%, -50%);
    width: min(560px, 90vw);
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 16px;
    border-radius: 10px;
    background: var(--bg);
    border: 1px solid var(--border);
    color: var(--fg);
    box-shadow: 0 12px 40px rgb(0 0 0 / 0.4);
  }
  header {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .muted {
    color: var(--fg-muted);
    font-size: 12px;
  }
  textarea {
    min-height: 140px;
    max-height: 50vh;
    resize: vertical;
    font: 13px/1.5 ui-monospace, "Cascadia Mono", monospace;
    padding: 8px;
    border-radius: 6px;
    border: 1px solid var(--border);
    background: transparent;
    color: var(--fg);
    user-select: text;
  }
  footer {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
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
  button:hover {
    border-color: var(--accent);
  }
  .primary {
    background: var(--accent);
    border-color: var(--accent);
    color: #fff;
  }
</style>
