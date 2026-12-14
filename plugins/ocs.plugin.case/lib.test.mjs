import assert from "node:assert/strict";
import { test } from "node:test";
import { CASES, convert, words } from "./lib.js";

test("quebra palavras de qualquer formato", () => {
  assert.deepEqual(words("userIdHTTPServer"), ["user", "Id", "HTTP", "Server"]);
  assert.deepEqual(words("já_está-pronto.agora/sim"), ["já", "está", "pronto", "agora", "sim"]);
  assert.deepEqual(words("  "), []);
});

test("identificadores", () => {
  const t = "Olá mundo HTTP server";
  assert.equal(convert("camel", t), "oláMundoHttpServer");
  assert.equal(convert("pascal", t), "OláMundoHttpServer");
  assert.equal(convert("snake", "userIdValue"), "user_id_value");
  assert.equal(convert("constant", "user-id value"), "USER_ID_VALUE");
  assert.equal(convert("kebab", "UserIdValue"), "user-id-value");
  assert.equal(convert("dot", "user id"), "user.id");
  assert.equal(convert("slug", "Ação & Reação: São Paulo!"), "acao-reacao-sao-paulo");
});

test("uma linha por identificador", () => {
  assert.equal(convert("snake", "fooBar\nbazQux"), "foo_bar\nbaz_qux");
});

test("texto", () => {
  assert.equal(convert("title", "o senhor dos anéis e a sociedade"), "O Senhor dos Anéis e a Sociedade");
  assert.equal(convert("sentence", "OLÁ MUNDO. TUDO BEM? sim"), "Olá mundo. Tudo bem? Sim");
  assert.equal(convert("upper", "ação"), "AÇÃO");
  assert.equal(convert("lower", "AÇÃO"), "ação");
  assert.equal(convert("swap", "Olá"), "oLÁ");
});

test("todos os formatos aceitam vazio", () => {
  for (const k of Object.keys(CASES)) assert.equal(convert(k, ""), "", k);
});
