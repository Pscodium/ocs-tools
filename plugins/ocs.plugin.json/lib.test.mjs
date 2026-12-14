import assert from "node:assert/strict";
import { test } from "node:test";
import { describe, parse, query, sortKeys, stringify, tokenize } from "./lib.js";

const DATA = { users: [{ name: "Ana", tags: ["a"] }, { name: "Bia", "e-mail": "b@x" }], "a b": { c: 1 }, z: null };

test("parse com erro mostra linha e coluna", () => {
  assert.equal(parse('{"a":1}').ok, true);
  const r = parse('{\n  "a": 1,\n  "b": }');
  assert.equal(r.ok, false);
  assert.match(r.error, /linha 3, coluna 8\): valor inesperado '\}'/);
  assert.match(parse("{'a': 1}").error, /chave precisa estar entre aspas/);
  assert.match(parse('[1, 2,]').error, /vírgula sobrando/);
  assert.match(parse('{"a": 1} x').error, /sobrando/);
  assert.match(parse('{"a": "x').error, /acabou/);
});

test("formatar, minificar e ordenar", () => {
  assert.equal(stringify({ b: 1, a: [2] }, 0), '{"b":1,"a":[2]}');
  assert.equal(stringify({ b: 1, a: 2 }, 2, true), '{\n  "a": 2,\n  "b": 1\n}');
  assert.deepEqual(Object.keys(sortKeys({ b: { d: 1, c: 2 }, a: 1 }).b), ["c", "d"]);
});

test("caminhos", () => {
  assert.deepEqual(tokenize("$.users[0].name"), ["users", 0, "name"]);
  assert.deepEqual(tokenize('["a b"].c'), ["a b", "c"]);
  assert.equal(query(DATA, "users[1].name").value, "Bia");
  assert.equal(query(DATA, "users[-1]['e-mail']").value, "b@x");
  assert.equal(query(DATA, 'users[1].e-mail').value, "b@x");
  assert.deepEqual(query(DATA, "users[*].name").value, ["Ana", "Bia"]);
  assert.deepEqual(query(DATA, "users.*.tags[0]").value, ["a"]);
  assert.equal(query(DATA, '["a b"].c').value, 1);
  assert.equal(query(DATA, "z").value, null);
  assert.equal(query(DATA, "nada.aqui").ok, false);
  assert.equal(query(DATA, "users[").ok, false);
  assert.deepEqual(query(DATA, "$").value, DATA);
});

test("resumo", () => {
  assert.equal(describe([1, 2]), "array com 2 itens");
  assert.equal(describe({ a: 1 }), "objeto com 1 chave");
  assert.equal(describe(null), "null");
});
