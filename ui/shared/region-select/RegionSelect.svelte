<!--
  Seleção de área sobre um frame congelado (CLAUDE.md: componente único para
  pin, pick e ruler). Trabalha em px CSS e entrega a área em px do frame.
  Shift = quadrado. Esc/botão direito = cancelar.
-->
<script lang="ts">
  import { MIN_SIZE, rectFromPoints, toFramePixels, type Point, type Rect } from "./rect";

  interface Props {
    /** Pixels do frame por px CSS (≈ devicePixelRatio). */
    scale: number;
    frameWidth: number;
    frameHeight: number;
    onselect: (rect: Rect) => void;
    oncancel: () => void;
  }
  let { scale, frameWidth, frameHeight, onselect, oncancel }: Props = $props();

  let start = $state<Point | null>(null);
  let current = $state<Point>({ x: 0, y: 0 });
  let square = $state(false);

  const rect = $derived(start ? rectFromPoints(start, current, square) : null);
  const size = $derived(rect ? toFramePixels(rect, scale, frameWidth, frameHeight) : null);

  function down(e: PointerEvent) {
    if (e.button === 2) return oncancel();
    if (e.button !== 0) return;
    (e.currentTarget as Element).setPointerCapture(e.pointerId);
    start = { x: e.clientX, y: e.clientY };
    current = start;
  }

  function move(e: PointerEvent) {
    current = { x: e.clientX, y: e.clientY };
    square = e.shiftKey;
  }

  function up() {
    const picked = size; // `size` é derivado de `start`: ler antes de zerar
    start = null;
    if (picked && picked.width >= MIN_SIZE && picked.height >= MIN_SIZE) onselect(picked);
  }

  function key(e: KeyboardEvent) {
    if (e.key === "Escape") oncancel();
    else if (e.key === "Shift") square = e.type === "keydown";
  }
</script>

<svelte:window onkeydown={key} onkeyup={key} />

<div
  class="layer"
  class:dim={!rect}
  role="presentation"
  data-testid="region-select"
  onpointerdown={down}
  onpointermove={move}
  onpointerup={up}
  oncontextmenu={(e) => e.preventDefault()}
>
  {#if rect && size}
    <div
      class="selection"
      style:left="{rect.x}px"
      style:top="{rect.y}px"
      style:width="{rect.width}px"
      style:height="{rect.height}px"
    >
      <span class="size" class:inside={rect.y < 28}>{size.width} × {size.height}</span>
    </div>
  {/if}
</div>

<style>
  .layer {
    position: fixed;
    inset: 0;
    cursor: crosshair;
  }
  .dim {
    background: rgb(0 0 0 / 0.35);
  }
  .selection {
    position: absolute;
    outline: 1px solid var(--accent);
    box-shadow: 0 0 0 100vmax rgb(0 0 0 / 0.35);
  }
  .size {
    position: absolute;
    left: 0;
    bottom: calc(100% + 6px);
    padding: 2px 6px;
    border-radius: 4px;
    background: var(--bg);
    color: var(--fg);
    font: 12px/1.4 ui-monospace, "Cascadia Mono", monospace;
    white-space: nowrap;
  }
  .size.inside {
    bottom: auto;
    top: 6px;
    left: 6px;
  }
</style>
