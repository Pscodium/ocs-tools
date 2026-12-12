// Roda com `pnpm test:ui`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { rectFromPoints, toFramePixels } from "./rect.ts";

test("retângulo em qualquer direção do arraste", () => {
  assert.deepEqual(rectFromPoints({ x: 10, y: 10 }, { x: 30, y: 15 }), { x: 10, y: 10, width: 20, height: 5 });
  assert.deepEqual(rectFromPoints({ x: 30, y: 15 }, { x: 10, y: 10 }), { x: 10, y: 10, width: 20, height: 5 });
});

test("shift trava em quadrado pelo maior lado, mantendo a direção", () => {
  assert.deepEqual(rectFromPoints({ x: 50, y: 50 }, { x: 40, y: 80 }, true), { x: 20, y: 50, width: 30, height: 30 });
});

test("converte para pixels do frame com escala e limita à imagem", () => {
  assert.deepEqual(toFramePixels({ x: 10.2, y: 5, width: 20, height: 10 }, 1.5, 1000, 1000), {
    x: 15,
    y: 8,
    width: 30,
    height: 15,
  });
  assert.deepEqual(toFramePixels({ x: -5, y: 90, width: 20, height: 50 }, 1, 100, 100), {
    x: 0,
    y: 90,
    width: 15,
    height: 10,
  });
});
