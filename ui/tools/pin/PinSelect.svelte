<!-- Overlay do pin: frame congelado + seleção de área. Ao soltar, o Rust recorta e abre o pin. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { closeSelf, invoke, showSelf } from "../../shared/tauri";
  import { drawFrame, fetchFrame } from "../../shared/frame";
  import RegionSelect from "../../shared/region-select/RegionSelect.svelte";
  import type { Rect } from "../../shared/region-select/rect";

  let canvas: HTMLCanvasElement;
  let size = $state<{ width: number; height: number; scale: number } | null>(null);
  let error = $state("");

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
    try {
      await invoke("pin_create", { region });
      await closeSelf();
    } catch (e) {
      error = String(e);
    }
  }
</script>

<canvas bind:this={canvas} class="frame"></canvas>
{#if size}
  <RegionSelect
    scale={size.scale}
    frameWidth={size.width}
    frameHeight={size.height}
    onselect={select}
    oncancel={closeSelf}
  />
{/if}
<p class="hint" class:error data-testid="pin-hint">
  {error || "Arraste para escolher a área · Shift: quadrado · Esc: cancelar"}
</p>

<style>
  .frame {
    position: fixed;
    inset: 0;
    width: 100vw;
    height: 100vh;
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
</style>
