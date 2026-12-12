<!--
  Pin: imagem fixada always-on-top. Arrastar move; roda = zoom; Ctrl+roda =
  opacidade; 0 volta a 100%; Esc fecha (e libera a imagem).
-->
<script lang="ts">
  import { onMount } from "svelte";
  import { closeSelf, currentLabel, invoke, showSelf } from "../../shared/tauri";
  import { drawFrame, fetchFrame } from "../../shared/frame";

  const MIN_ZOOM = 0.2;
  const MAX_ZOOM = 8;
  const MIN_OPACITY = 0.2;

  let canvas: HTMLCanvasElement;
  let base = { width: 0, height: 0 };
  let zoom = $state(1);
  let opacity = $state(1);
  let badge = $state(false);
  let badgeTimer: ReturnType<typeof setTimeout> | undefined;

  onMount(async () => {
    try {
      const frame = await fetchFrame("pin_image");
      base = { width: frame.width, height: frame.height };
      drawFrame(canvas, frame);
      await showSelf();
    } catch {
      closeSelf();
    }
  });

  const clamp = (v: number, min: number, max: number) => Math.min(max, Math.max(min, v));

  /** Mostra zoom/opacidade por um instante. O timer só existe com o pin visível e em uso. */
  function flashBadge() {
    badge = true;
    clearTimeout(badgeTimer);
    badgeTimer = setTimeout(() => (badge = false), 1200);
  }

  function applyZoom(next: number) {
    zoom = clamp(next, MIN_ZOOM, MAX_ZOOM);
    const width = Math.max(1, Math.round(base.width * zoom));
    const height = Math.max(1, Math.round(base.height * zoom));
    invoke("plugin:window|set_size", { label: currentLabel(), value: { Physical: { width, height } } });
    flashBadge();
  }

  function onWheel(e: WheelEvent) {
    e.preventDefault();
    const up = e.deltaY < 0;
    if (e.ctrlKey) {
      opacity = clamp(Math.round((opacity + (up ? 0.1 : -0.1)) * 10) / 10, MIN_OPACITY, 1);
      flashBadge();
    } else {
      applyZoom(zoom * (up ? 1.1 : 1 / 1.1));
    }
  }

  function onKeydown(e: KeyboardEvent) {
    if (e.key === "Escape") closeSelf();
    else if (e.key === "0") applyZoom(1);
    else if (e.key === "+" || e.key === "=") applyZoom(zoom * 1.1);
    else if (e.key === "-") applyZoom(zoom / 1.1);
  }

  function onPointerDown(e: PointerEvent) {
    if (e.button === 0) invoke("plugin:window|start_dragging", { label: currentLabel() });
  }
</script>

<svelte:window onkeydown={onKeydown} />

<main onwheel={onWheel} onpointerdown={onPointerDown} style:opacity data-testid="pin-view">
  <canvas bind:this={canvas}></canvas>
  {#if badge}
    <span class="badge">{Math.round(zoom * 100)}% · {Math.round(opacity * 100)}%</span>
  {/if}
</main>

<style>
  :global(html),
  :global(body) {
    background: transparent;
  }
  main {
    position: fixed;
    inset: 0;
    cursor: move;
    outline: 1px solid rgb(91 140 255 / 0.7);
    outline-offset: -1px;
  }
  canvas {
    display: block;
    width: 100%;
    height: 100%;
    image-rendering: pixelated;
  }
  .badge {
    position: absolute;
    right: 4px;
    bottom: 4px;
    padding: 1px 6px;
    border-radius: 4px;
    background: rgb(0 0 0 / 0.7);
    color: #fff;
    font: 11px ui-monospace, monospace;
    pointer-events: none;
  }
</style>
