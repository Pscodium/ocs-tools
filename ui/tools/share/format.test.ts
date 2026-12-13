// Roda com `pnpm test:ui`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { countdown, humanSize } from "./format.ts";

test("tamanho legível igual ao da página do celular", () => {
  assert.equal(humanSize(512), "512 B");
  assert.equal(humanSize(1536), "1,5 KB");
  assert.equal(humanSize(5 * 1024 * 1024), "5,0 MB");
});

test("contagem regressiva m:ss", () => {
  assert.equal(countdown(545), "9:05");
  assert.equal(countdown(0), "0:00");
  assert.equal(countdown(-3), "0:00");
});
