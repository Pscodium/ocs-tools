// Geometria da seleção de área, compartilhada por pin, pick e ruler.

export interface Point {
  x: number;
  y: number;
}

export interface Rect {
  x: number;
  y: number;
  width: number;
  height: number;
}

/** Abaixo disto (px do frame) o arraste é tratado como clique e ignorado. */
export const MIN_SIZE = 4;

/** Retângulo entre o ponto inicial e o atual, em qualquer direção. `square` trava a proporção 1:1. */
export function rectFromPoints(a: Point, b: Point, square = false): Rect {
  let dx = b.x - a.x;
  let dy = b.y - a.y;
  if (square) {
    const side = Math.max(Math.abs(dx), Math.abs(dy));
    dx = (dx < 0 ? -1 : 1) * side;
    dy = (dy < 0 ? -1 : 1) * side;
  }
  return {
    x: Math.min(a.x, a.x + dx),
    y: Math.min(a.y, a.y + dy),
    width: Math.abs(dx),
    height: Math.abs(dy),
  };
}

const clamp = (v: number, min: number, max: number) => Math.min(max, Math.max(min, v));

/** Converte de px CSS para px do frame (físicos), arredondando e limitando à imagem. */
export function toFramePixels(r: Rect, scale: number, frameWidth: number, frameHeight: number): Rect {
  const x0 = clamp(Math.round(r.x * scale), 0, frameWidth);
  const y0 = clamp(Math.round(r.y * scale), 0, frameHeight);
  const x1 = clamp(Math.round((r.x + r.width) * scale), 0, frameWidth);
  const y1 = clamp(Math.round((r.y + r.height) * scale), 0, frameHeight);
  return { x: x0, y: y0, width: x1 - x0, height: y1 - y0 };
}
