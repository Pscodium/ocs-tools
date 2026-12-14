import assert from "node:assert/strict";
import { test } from "node:test";
import { duration, graphemes, stats, topWords } from "./lib.js";

test("conta o básico", () => {
  const s = stats("Olá, mundo! Tudo bem?\nSim.\n\nNovo parágrafo d'água guarda-chuva.");
  assert.equal(s.words, 9);
  assert.equal(s.lines, 4);
  assert.equal(s.paragraphs, 2);
  assert.equal(s.sentences, 4);
});

test("texto vazio", () => {
  assert.deepEqual(stats(""), {
    chars: 0, charsNoSpaces: 0, words: 0, lines: 0, paragraphs: 0, sentences: 0, bytes: 0, readSeconds: 0, speakSeconds: 0,
  });
});

test("caracteres visíveis e bytes UTF-8", () => {
  assert.equal(graphemes("👍🏽é"), 2);
  const s = stats("a é");
  assert.equal(s.chars, 3);
  assert.equal(s.charsNoSpaces, 2);
  assert.equal(s.bytes, 4);
});

test("tempo de leitura", () => {
  assert.equal(stats(Array(400).fill("palavra").join(" ")).readSeconds, 120);
  assert.equal(duration(0), "0 s");
  assert.equal(duration(75), "1 min 15 s");
  assert.equal(duration(3660), "1 h 1 min");
});

test("palavras repetidas", () => {
  assert.deepEqual(topWords("casa casa bola bola bola de de gato"), [["bola", 3], ["casa", 2]]);
});
