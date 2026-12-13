<!--
  Régua: frame congelado + medição manual. Arraste mede; Shift prende o eixo;
  Tab alterna linha/caixa; setas ajustam a ponta 1 px (Shift: 10);
  Enter copia a medida; Esc ou botão direito sai.
-->
<script lang="ts">
  import { onMount } from "svelte";
  import { closeSelf, invoke, showSelf } from "../../shared/tauri";
  import { drawFrame, fetchFrame } from "../../shared/frame";
  import type { Point } from "../../shared/region-select/rect";
  import { describe, measure, type RulerMode } from "./measure";

  let canvas: HTMLCanvasElement;
  let scale = $state(1); // px do frame por px CSS
  let size = { width: 0, height: 0 };
  let start = $state<Point | null>(null);
  let end = $state<Point | null>(null);
  let dragging = $state(false);
  let lock = $state(false);
  let mode = $state<RulerMode>("line");
  let copied = $state(false);
  let error = $state("");

  const m = $derived(start && end ? measure(start, end, lock) : null);
  const label = $derived(m ? describe(m, mode) : "");
  // Coordenadas CSS para o SVG; +0.5 alinha a linha de 1 px ao centro do pixel.
  const css = (v: number) => v / scale + 0.5 / scale;

  onMount(async () => {
    try {
      const [frame, saved] = await Promise.all([fetchFrame(), invoke<unknown>("storage_get", { key: "mode" })]);
      drawFrame(canvas, frame);
      size = { width: frame.width, height: frame.height };
      scale = frame.width / window.innerWidth;
      if (saved === "line" || saved === "box") mode = saved;
    } catch (e) {
      error = String(e);
    }
    await showSelf();
  });

  function toFrame(e: PointerEvent): Point {
    return {
      x: Math.min(size.width - 1, Math.max(0, Math.floor(e.clientX * scale))),
      y: Math.min(size.height - 1, Math.max(0, Math.floor(e.clientY * scale))),
    };
  }

  function down(e: PointerEvent) {
    if (e.button === 2) return closeSelf();
    if (e.button !== 0) return;
    (e.currentTarget as Element).setPointerCapture(e.pointerId);
    start = end = toFrame(e);
    dragging = true;
    copied = false;
  }

  function move(e: PointerEvent) {
    lock = e.shiftKey;
    if (dragging) end = toFrame(e);
  }

  function up() {
    dragging = false;
    // A medida fica na tela; a ponta final passa a ser a travada (Shift).
    if (m) end = m.end;
    lock = false;
  }

  async function copy() {
    if (!label) return;
    try {
      await invoke("clipboard_write_text", { text: label });
      copied = true;
    } catch (e) {
      error = String(e);
    }
  }

  function onKeydown(e: KeyboardEvent) {
    const step = e.shiftKey ? 10 : 1;
    const moves: Record<string, [number, number]> = {
      ArrowLeft: [-step, 0],
      ArrowRight: [step, 0],
      ArrowUp: [0, -step],
      ArrowDown: [0, step],
    };
    if (e.key === "Escape") closeSelf();
    else if (e.key === "Enter" || (e.ctrlKey && e.key.toLowerCase() === "c")) copy();
    else if (e.key === "Tab") {
      e.preventDefault();
      mode = mode === "line" ? "box" : "line";
      invoke("storage_set", { key: "mode", value: mode }).catch(() => {});
    } else if (e.key === "Shift") lock = dragging;
    else if (moves[e.key] && end) {
      e.preventDefault();
      const [dx, dy] = moves[e.key];
      end = {
        x: Math.min(size.width - 1, Math.max(0, end.x + dx)),
        y: Math.min(size.height - 1, Math.max(0, end.y + dy)),
      };
      copied = false;
    }
  }
</script>

<svelte:window onkeydown={onKeydown} onkeyup={(e) => e.key === "Shift" && (lock = false)} />

<canvas bind:this={canvas} class="frame"></canvas>

<svg
  class="layer"
  role="presentation"
  data-testid="ruler-layer"
  onpointerdown={down}
  onpointermove={move}
  onpointerup={up}
  oncontextmenu={(e) => e.preventDefault()}
>
  {#if m}
    {#if mode === "box"}
      <rect
        x={css(Math.min(m.start.x, m.end.x))}
        y={css(Math.min(m.start.y, m.end.y))}
        width={m.dx / scale}
        height={m.dy / scale}
        class="shape"
      />
    {:else}
      <line x1={css(m.start.x)} y1={css(m.start.y)} x2={css(m.end.x)} y2={css(m.end.y)} class="halo" />
      <line x1={css(m.start.x)} y1={css(m.start.y)} x2={css(m.end.x)} y2={css(m.end.y)} class="shape" />
      <circle cx={css(m.start.x)} cy={css(m.start.y)} r="3" class="dot" />
      <circle cx={css(m.end.x)} cy={css(m.end.y)} r="3" class="dot" />
    {/if}
  {/if}
</svg>

{#if m}
  <span
    class="label"
    data-testid="ruler-label"
    style:left="{css(m.end.x) + 12}px"
    style:top="{css(m.end.y) + 12}px"
  >
    {label}{copied ? " · copiado" : ""}
  </span>
{/if}

<p class="hint" class:error data-testid="ruler-hint">
  {error ||
    `Arraste para medir · Tab: ${mode === "line" ? "linha" : "caixa"} · Shift trava o eixo · setas ajustam · Enter copia · Esc sai`}
</p>

<style>
  .frame,
  .layer {
    position: fixed;
    inset: 0;
    width: 100vw;
    height: 100vh;
  }
  .layer {
    cursor: crosshair;
  }
  .shape {
    stroke: var(--accent);
    stroke-width: 1;
    fill: rgb(91 140 255 / 0.12);
    vector-effect: non-scaling-stroke;
  }
  .halo {
    stroke: rgb(0 0 0 / 0.5);
    stroke-width: 3;
  }
  .dot {
    fill: var(--accent);
    stroke: #fff;
    stroke-width: 1;
  }
  .label {
    position: fixed;
    padding: 2px 8px;
    border-radius: 4px;
    background: var(--bg);
    color: var(--fg);
    border: 1px solid var(--border);
    font: 12px/1.5 ui-monospace, "Cascadia Mono", monospace;
    white-space: nowrap;
    pointer-events: none;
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
    white-space: nowrap;
  }
  .hint.error {
    color: var(--danger);
  }
</style>
