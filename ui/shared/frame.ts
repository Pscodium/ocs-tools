// Frame congelado vindo do Rust (`screen_frame`, `pin_image`): u32 largura,
// u32 altura (little-endian) e os pixels RGBA. Chega como ArrayBuffer, sem JSON.
import { invoke } from "./tauri";

export interface Frame {
  width: number;
  height: number;
  data: Uint8ClampedArray<ArrayBuffer>;
}

export async function fetchFrame(command = "screen_frame"): Promise<Frame> {
  const buf = await invoke<ArrayBuffer>(command);
  const view = new DataView(buf);
  const width = view.getUint32(0, true);
  const height = view.getUint32(4, true);
  return { width, height, data: new Uint8ClampedArray(buf, 8, width * height * 4) };
}

/** Desenha 1:1 em pixels físicos; o CSS estica o canvas para a janela. */
export function drawFrame(canvas: HTMLCanvasElement, frame: Frame): void {
  canvas.width = frame.width;
  canvas.height = frame.height;
  canvas.getContext("2d")!.putImageData(new ImageData(frame.data, frame.width, frame.height), 0, 0);
}

/** RGB do pixel (x, y) do frame. */
export function pixelAt(frame: Frame, x: number, y: number): { r: number; g: number; b: number } {
  const i = (y * frame.width + x) * 4;
  return { r: frame.data[i], g: frame.data[i + 1], b: frame.data[i + 2] };
}
