// Geometria da régua, em pixels do frame (físicos). Sem dependências: testado com node --test.
import type { Point } from "../../shared/region-select/rect.ts";

export type RulerMode = "line" | "box";

export interface Measurement {
  start: Point;
  end: Point;
  /** Distâncias absolutas em x e y (= largura e altura no modo caixa). */
  dx: number;
  dy: number;
  /** Comprimento da linha (diagonal no modo caixa). */
  length: number;
}

/** `lockAxis` (Shift) prende a linha ao eixo dominante: só horizontal ou só vertical. */
export function measure(start: Point, end: Point, lockAxis = false): Measurement {
  let to = end;
  if (lockAxis) {
    to = Math.abs(end.x - start.x) >= Math.abs(end.y - start.y) ? { x: end.x, y: start.y } : { x: start.x, y: end.y };
  }
  const dx = Math.abs(to.x - start.x);
  const dy = Math.abs(to.y - start.y);
  return { start, end: to, dx, dy, length: Math.hypot(dx, dy) };
}

/** Texto copiado e mostrado no rótulo. */
export function describe(m: Measurement, mode: RulerMode): string {
  if (mode === "box") return `${m.dx} × ${m.dy} px`;
  if (m.dy === 0) return `${m.dx} px`;
  if (m.dx === 0) return `${m.dy} px`;
  return `${round1(m.length)} px (${m.dx} × ${m.dy})`;
}

function round1(v: number): string {
  return (Math.round(v * 10) / 10).toString().replace(".", ",");
}
