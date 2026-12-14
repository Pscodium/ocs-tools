import assert from "node:assert/strict";
import { test } from "node:test";
import { generate, nanoid, ulid, uuidv4, uuidv7 } from "./lib.js";

test("v4 tem versão e variante certas", () => {
  for (let i = 0; i < 50; i++) assert.match(uuidv4(), /^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/);
});

test("v7 guarda o tempo e ordena", () => {
  const id = uuidv7(0x0123456789ab);
  assert.match(id, /^01234567-89ab-7[0-9a-f]{3}-[89ab]/);
  assert.ok(uuidv7(1000) < uuidv7(2000));
});

test("ULID: 26 caracteres Crockford, tempo ordenável", () => {
  assert.match(ulid(), /^[0-9A-HJKMNP-TV-Z]{26}$/);
  assert.equal(ulid(0).slice(0, 10), "0000000000");
  assert.ok(ulid(1000) < ulid(2000));
});

test("nanoid e opções de saída", () => {
  assert.match(nanoid(), /^[A-Za-z0-9_-]{21}$/);
  assert.match(generate("v4", { upper: true, hyphens: false }), /^[0-9A-F]{32}$/);
  assert.match(generate("nanoid", { upper: true }), /^[A-Za-z0-9_-]{21}$/);
});
