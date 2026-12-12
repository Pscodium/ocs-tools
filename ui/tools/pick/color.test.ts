// Roda com `pnpm test:ui`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { formatColor, nextFormat, parseHex, pushHistory, toHsl } from "./color.ts";

const theme = { r: 27, g: 28, b: 31 };

test("formata em HEX, RGB e HSL", () => {
  assert.equal(formatColor(theme, "hex"), "#1B1C1F");
  assert.equal(formatColor(theme, "rgb"), "rgb(27, 28, 31)");
  assert.equal(formatColor(theme, "hsl"), "hsl(225, 7%, 11%)");
});

test("HSL das cores primárias e cinzas", () => {
  assert.deepEqual(toHsl({ r: 255, g: 0, b: 0 }), { h: 0, s: 100, l: 50 });
  assert.deepEqual(toHsl({ r: 0, g: 255, b: 0 }), { h: 120, s: 100, l: 50 });
  assert.deepEqual(toHsl({ r: 0, g: 0, b: 255 }), { h: 240, s: 100, l: 50 });
  assert.deepEqual(toHsl({ r: 255, g: 0, b: 128 }).h, 330);
  assert.deepEqual(toHsl({ r: 128, g: 128, b: 128 }), { h: 0, s: 0, l: 50 });
});

test("parseHex aceita só #RRGGBB", () => {
  assert.deepEqual(parseHex("#1b1c1f"), theme);
  assert.equal(parseHex("#fff"), null);
  assert.equal(parseHex(42), null);
});

test("formato cicla HEX → RGB → HSL → HEX", () => {
  assert.equal(nextFormat("hex"), "rgb");
  assert.equal(nextFormat("hsl"), "hex");
});

test("histórico: mais recente primeiro, sem repetir, até 10", () => {
  assert.deepEqual(pushHistory(["#000000", "#FFFFFF"], "#ffffff"), ["#FFFFFF", "#000000"]);
  const full = Array.from({ length: 10 }, (_, i) => `#00000${i}`);
  const next = pushHistory(full, "#ABCDEF");
  assert.equal(next.length, 10);
  assert.equal(next[0], "#ABCDEF");
  assert.equal(next.at(-1), "#000008");
  assert.deepEqual(pushHistory(null, "#123456"), ["#123456"]);
  assert.deepEqual(pushHistory(["lixo", 3, "#AAAAAA"], "#123456"), ["#123456", "#AAAAAA"]);
});
