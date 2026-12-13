// Roda com `pnpm test:ui`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { describe, measure } from "./measure.ts";

test("distância em qualquer direção", () => {
  const m = measure({ x: 10, y: 10 }, { x: 13, y: 6 });
  assert.equal(m.dx, 3);
  assert.equal(m.dy, 4);
  assert.equal(m.length, 5);
});

test("Shift prende ao eixo dominante", () => {
  assert.deepEqual(measure({ x: 0, y: 0 }, { x: 50, y: 8 }, true).end, { x: 50, y: 0 });
  assert.deepEqual(measure({ x: 0, y: 0 }, { x: 3, y: -40 }, true).end, { x: 0, y: -40 });
});

test("rótulos de linha e caixa", () => {
  assert.equal(describe(measure({ x: 0, y: 0 }, { x: 120, y: 0 }), "line"), "120 px");
  assert.equal(describe(measure({ x: 0, y: 0 }, { x: 0, y: 33 }), "line"), "33 px");
  assert.equal(describe(measure({ x: 0, y: 0 }, { x: 3, y: 4 }), "line"), "5 px (3 × 4)");
  assert.equal(describe(measure({ x: 0, y: 0 }, { x: 1, y: 1 }), "line"), "1,4 px (1 × 1)");
  assert.equal(describe(measure({ x: 5, y: 5 }, { x: 105, y: 55 }), "box"), "100 × 50 px");
});
