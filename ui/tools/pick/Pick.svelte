<!--
  Conta-gotas: frame congelado do monitor (capturado uma vez) + lupa.
  Clique/Enter copia a cor no formato atual; Tab troca o formato; setas movem
  1 px (Shift: 10); Esc ou botão direito cancela. Histórico das 10 últimas cores.
-->
<script lang="ts">
  import { onMount } from "svelte";
  import { closeSelf, invoke, showSelf } from "../../shared/tauri";
  import { drawFrame, fetchFrame, pixelAt, type Frame } from "../../shared/frame";
  import { FORMATS, formatColor, nextFormat, parseHex, pushHistory, toHex, type ColorFormat, type Rgb } from "./color";

  const CELLS = 11; // lupa: 11×11 pixels…
  const ZOOM = 12; // …ampliados 12x
  const LENS = CELLS * ZOOM;

  let canvas: HTMLCanvasElement;
  let lens: HTMLCanvasElement;
  let frame: Frame | null = null;
  let scale = 1;

  let pos = $state<{ x: number; y: number } | null>(null); // px do frame
  let color = $state<Rgb>({ r: 0, g: 0, b: 0 });
  let format = $state<ColorFormat>("hex");
  let history = $state<string[]>([]);
  let error = $state("");
  let overPanel = $state(false);

  const label = $derived(formatColor(color, format));
  const lensStyle = $derived.by(() => {
    if (!pos) return "";
    const cx = pos.x / scale;
    const cy = pos.y / scale;
    const flipX = cx + 24 + LENS > window.innerWidth;
    const flipY = cy + 24 + LENS + 28 > window.innerHeight;
    return `left:${flipX ? cx - 24 - LENS : cx + 24}px;top:${flipY ? cy - 24 - LENS - 28 : cy + 24}px`;
  });

  onMount(async () => {
    try {
      const [f, savedFormat, savedHistory] = await Promise.all([
        fetchFrame(),
        invoke<unknown>("storage_get", { key: "format" }),
        invoke<unknown>("storage_get", { key: "history" }),
      ]);
      frame = f;
      drawFrame(canvas, f);
      scale = f.width / window.innerWidth;
      if (FORMATS.includes(savedFormat as ColorFormat)) format = savedFormat as ColorFormat;
      history = Array.isArray(savedHistory) ? savedHistory.filter((h) => parseHex(h)) : [];
    } catch (e) {
      error = String(e);
    }
    await showSelf();
  });

  function moveTo(x: number, y: number) {
    if (!frame) return;
    const px = Math.min(frame.width - 1, Math.max(0, Math.floor(x)));
    const py = Math.min(frame.height - 1, Math.max(0, Math.floor(y)));
    pos = { x: px, y: py };
    color = pixelAt(frame, px, py);
    drawLens(px, py);
  }

  function drawLens(px: number, py: number) {
    if (!frame || !lens) return;
    const dpr = window.devicePixelRatio || 1;
    lens.width = lens.height = Math.round(LENS * dpr);
    const ctx = lens.getContext("2d")!;
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    const half = Math.floor(CELLS / 2);
    for (let dy = 0; dy < CELLS; dy++) {
      for (let dx = 0; dx < CELLS; dx++) {
        const x = px - half + dx;
        const y = py - half + dy;
        const inside = x >= 0 && y >= 0 && x < frame.width && y < frame.height;
        const c = inside ? pixelAt(frame, x, y) : { r: 0, g: 0, b: 0 };
        ctx.fillStyle = `rgb(${c.r},${c.g},${c.b})`;
        ctx.fillRect(dx * ZOOM, dy * ZOOM, ZOOM, ZOOM);
      }
    }
    // Pixel central: contorno duplo para aparecer em qualquer cor.
    ctx.lineWidth = 1;
    ctx.strokeStyle = "#000";
    ctx.strokeRect(half * ZOOM + 0.5, half * ZOOM + 0.5, ZOOM - 1, ZOOM - 1);
    ctx.strokeStyle = "#fff";
    ctx.strokeRect(half * ZOOM - 0.5, half * ZOOM - 0.5, ZOOM + 1, ZOOM + 1);
  }

  async function copy(text: string, hex: string) {
    try {
      await invoke("clipboard_write_text", { text });
      history = pushHistory(history, hex);
      await invoke("storage_set", { key: "history", value: history });
      await closeSelf();
    } catch (e) {
      error = String(e);
    }
  }

  function pick() {
    if (pos) copy(label, toHex(color));
  }

  function pickFromHistory(hex: string) {
    const rgb = parseHex(hex);
    if (rgb) copy(formatColor(rgb, format), hex);
  }

  function onPointerMove(e: PointerEvent) {
    moveTo(e.clientX * scale, e.clientY * scale);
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
    else if (e.key === "Enter") pick();
    else if (e.key === "Tab") {
      e.preventDefault();
      format = nextFormat(format);
      invoke("storage_set", { key: "format", value: format }).catch(() => {});
    } else if (moves[e.key] && frame) {
      e.preventDefault();
      const [dx, dy] = moves[e.key];
      const from = pos ?? { x: frame.width / 2, y: frame.height / 2 };
      moveTo(from.x + dx, from.y + dy);
    }
  }
</script>

<svelte:window onkeydown={onKeydown} />

<canvas
  bind:this={canvas}
  class="frame"
  data-testid="pick-frame"
  onpointermove={onPointerMove}
  onclick={pick}
  oncontextmenu={(e) => {
    e.preventDefault();
    closeSelf();
  }}
></canvas>

<div class="lens" class:hidden={!pos || overPanel} style={lensStyle}>
  <canvas bind:this={lens} style:width="{LENS}px" style:height="{LENS}px"></canvas>
  <div class="label">
    <span class="swatch" style:background={toHex(color)}></span>
    <span data-testid="pick-color" data-hex={toHex(color)}>{label}</span>
  </div>
</div>

<aside
  class="panel"
  aria-label="Histórico de cores"
  onpointerenter={() => (overPanel = true)}
  onpointerleave={() => (overPanel = false)}
>
  {#if error}
    <p class="error" data-testid="pick-error">{error}</p>
  {/if}
  {#if history.length}
    <div class="history" data-testid="pick-history">
      {#each history as hex (hex)}
        <button
          class="swatch big"
          style:background={hex}
          title={hex}
          aria-label={hex}
          data-hex={hex}
          onclick={() => pickFromHistory(hex)}
        ></button>
      {/each}
    </div>
  {/if}
  <p class="hint">Clique copia · <kbd>Tab</kbd> {format.toUpperCase()} · setas ajustam · <kbd>Esc</kbd> sai</p>
</aside>

<style>
  .frame {
    position: fixed;
    inset: 0;
    width: 100vw;
    height: 100vh;
    cursor: crosshair;
  }
  .lens {
    position: fixed;
    pointer-events: none;
    border-radius: 8px;
    overflow: hidden;
    background: var(--bg);
    box-shadow: 0 4px 16px rgb(0 0 0 / 0.45);
    border: 1px solid var(--border);
  }
  .lens canvas {
    display: block;
    image-rendering: pixelated;
  }
  .hidden {
    display: none;
  }
  .label {
    display: flex;
    align-items: center;
    gap: 6px;
    height: 28px;
    padding: 0 8px;
    font: 12px ui-monospace, "Cascadia Mono", monospace;
  }
  .swatch {
    width: 12px;
    height: 12px;
    border-radius: 3px;
    border: 1px solid rgb(128 128 128 / 0.6);
    padding: 0;
  }
  .panel {
    position: fixed;
    left: 16px;
    bottom: 16px;
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 10px 12px;
    border-radius: 8px;
    background: var(--bg);
    border: 1px solid var(--border);
    box-shadow: 0 4px 16px rgb(0 0 0 / 0.35);
    max-width: 360px;
  }
  .history {
    display: flex;
    gap: 6px;
  }
  .swatch.big {
    width: 24px;
    height: 24px;
    cursor: pointer;
  }
  .swatch.big:hover {
    outline: 2px solid var(--accent);
  }
  .hint {
    margin: 0;
    color: var(--fg-muted);
    font-size: 12px;
  }
  .error {
    margin: 0;
    color: var(--danger);
    font-size: 12px;
  }
  kbd {
    font: 11px ui-monospace, monospace;
    padding: 0 4px;
    border: 1px solid var(--border);
    border-radius: 3px;
  }
</style>
