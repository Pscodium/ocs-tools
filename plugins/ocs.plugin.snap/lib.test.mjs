import assert from "node:assert/strict";
import { test } from "node:test";
import { arrowHead, barPosition, fileName, rectFrom } from "./lib.js";

test("retângulo normalizado", () => {
  assert.deepEqual(rectFrom({ x: 10, y: 50 }, { x: 4, y: 20 }), { x: 4, y: 20, w: 6, h: 30 });
});

test("cabeça da seta aponta para trás", () => {
  const [a, b] = arrowHead({ x: 0, y: 0 }, { x: 100, y: 0 }, 20);
  assert.ok(a.x < 100 && b.x < 100);
  assert.ok(Math.abs(a.y + b.y) < 1e-9);
});

test("barra: abaixo, acima ou dentro, sempre na tela", () => {
  const screen = { w: 1000, h: 800 };
  const bar = { w: 300, h: 40 };
  assert.deepEqual(barPosition({ x: 100, y: 100, w: 400, h: 200 }, bar, screen), { left: 200, top: 308 });
  assert.equal(barPosition({ x: 100, y: 600, w: 400, h: 190 }, bar, screen).top, 552);
  assert.equal(barPosition({ x: 0, y: 0, w: 1000, h: 800 }, bar, screen).top, 752);
  assert.equal(barPosition({ x: 0, y: 0, w: 100, h: 100 }, bar, screen).left, 0);
});

test("nome do arquivo", () => {
  assert.equal(fileName(new Date(2026, 11, 3, 9, 5, 7)), "captura 2026-12-03 09-05-07.png");
});
