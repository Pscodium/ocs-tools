// Conversões de cor e histórico do conta-gotas. Sem dependências: testado com node --test.

export type ColorFormat = "hex" | "rgb" | "hsl";
export const FORMATS: readonly ColorFormat[] = ["hex", "rgb", "hsl"];
export const HISTORY_MAX = 10;

export interface Rgb {
  r: number;
  g: number;
  b: number;
}

export function toHex({ r, g, b }: Rgb): string {
  return "#" + [r, g, b].map((v) => v.toString(16).padStart(2, "0")).join("").toUpperCase();
}

export function parseHex(hex: unknown): Rgb | null {
  if (typeof hex !== "string" || !/^#[0-9a-f]{6}$/i.test(hex)) return null;
  const n = parseInt(hex.slice(1), 16);
  return { r: n >> 16, g: (n >> 8) & 0xff, b: n & 0xff };
}

export function toHsl({ r, g, b }: Rgb): { h: number; s: number; l: number } {
  const [rn, gn, bn] = [r / 255, g / 255, b / 255];
  const max = Math.max(rn, gn, bn);
  const min = Math.min(rn, gn, bn);
  const l = (max + min) / 2;
  const d = max - min;
  if (d === 0) return { h: 0, s: 0, l: Math.round(l * 100) };
  const s = d / (1 - Math.abs(2 * l - 1));
  let h: number;
  if (max === rn) h = ((gn - bn) / d) % 6;
  else if (max === gn) h = (bn - rn) / d + 2;
  else h = (rn - gn) / d + 4;
  h = Math.round(h * 60);
  if (h < 0) h += 360;
  return { h, s: Math.round(s * 100), l: Math.round(l * 100) };
}

export function formatColor(rgb: Rgb, format: ColorFormat): string {
  switch (format) {
    case "hex":
      return toHex(rgb);
    case "rgb":
      return `rgb(${rgb.r}, ${rgb.g}, ${rgb.b})`;
    case "hsl": {
      const { h, s, l } = toHsl(rgb);
      return `hsl(${h}, ${s}%, ${l}%)`;
    }
  }
}

export function nextFormat(format: ColorFormat): ColorFormat {
  return FORMATS[(FORMATS.indexOf(format) + 1) % FORMATS.length];
}

/** Mais recente primeiro, sem repetir, no máximo `HISTORY_MAX`. Ignora lixo vindo do storage. */
export function pushHistory(history: unknown, hex: string): string[] {
  const valid = Array.isArray(history) ? history.filter((h) => parseHex(h)).map((h: string) => h.toUpperCase()) : [];
  const color = hex.toUpperCase();
  return [color, ...valid.filter((h) => h !== color)].slice(0, HISTORY_MAX);
}
