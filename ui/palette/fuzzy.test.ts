// Roda com `pnpm test:ui` (node --test, type stripping nativo do Node; sem dependências).
import { test } from "node:test";
import assert from "node:assert/strict";
import { normalize, score, search } from "./fuzzy.ts";

const items = [
  { title: "Procurar atualizações", subtitle: "OCS Tools" },
  { title: "Abrir arquivo de configurações", subtitle: "OCS Tools" },
  { title: "Sair do OCS Tools", subtitle: "OCS Tools" },
  { title: "Portas em uso", subtitle: "Ports" },
];
const titles = (list: typeof items) => list.map((i) => i.title);

test("normalize remove acentos e caixa", () => {
  assert.equal(normalize("Atualizações"), "atualizacoes");
});

test("query vazia devolve tudo na ordem original", () => {
  assert.deepEqual(search(items, "  "), items);
});

test("ignora acentos e espaços da query", () => {
  assert.equal(titles(search(items, "atualizacoes"))[0], "Procurar atualizações");
  assert.equal(titles(search(items, "proc atu"))[0], "Procurar atualizações");
});

test("início de palavra vence letras soltas", () => {
  assert.equal(titles(search(items, "sair"))[0], "Sair do OCS Tools");
  assert.equal(titles(search(items, "conf"))[0], "Abrir arquivo de configurações");
});

test("sem casamento devolve lista vazia", () => {
  assert.deepEqual(search(items, "xyz"), []);
  assert.equal(score("zz", "abc"), null);
});

test("subtítulo casa com peso menor que o título", () => {
  const result = titles(search(items, "ports"));
  assert.equal(result[0], "Portas em uso");
});

test("prefixo exato pontua mais que subsequência espalhada", () => {
  assert.ok(score("por", "Portas em uso")! > score("por", "Procurar atualizações")!);
});
