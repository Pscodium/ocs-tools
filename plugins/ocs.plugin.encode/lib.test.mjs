import assert from "node:assert/strict";
import { test } from "node:test";
import { CODECS, convert, guess } from "./lib.js";

const SAMPLE = 'Olá, "mundo" <tag> & 😀 a+b/c?=1';

test("todo formato volta ao original", () => {
  for (const key of Object.keys(CODECS)) {
    const enc = convert(key, "encode", SAMPLE);
    assert.ok(enc.ok, key);
    const dec = convert(key, "decode", enc.text);
    assert.deepEqual(dec, { ok: true, text: SAMPLE }, key);
  }
});

test("valores conhecidos", () => {
  assert.equal(convert("base64", "encode", "olá").text, "b2zDoQ==");
  assert.equal(convert("base64url", "encode", "??>").text, "Pz8-");
  assert.equal(convert("url", "encode", "a b&c").text, "a%20b%26c");
  assert.equal(convert("url", "decode", "a+b").text, "a b");
  assert.equal(convert("html", "decode", "&lt;&#233;&#xe9;&nbsp;&foo;").text, "<éé &foo;");
  assert.equal(convert("hex", "encode", "Hi").text, "48 69");
  assert.equal(convert("hex", "decode", "0x48:0x69").text, "Hi");
  assert.equal(convert("unicode", "encode", "é😀").text, "\\u00e9\\ud83d\\ude00");
});

test("erro claro ao decodificar lixo", () => {
  const r = convert("base64", "decode", "%%%");
  assert.equal(r.ok, false);
  assert.match(r.error, /não é Base64 válido/);
  assert.equal(convert("hex", "decode", "abc").ok, false);
  assert.equal(convert("url", "decode", "%E0%A4%A").ok, false);
});

test("palpite de formato", () => {
  assert.equal(guess("b2zDoQ=="), "base64");
  assert.equal(guess("a%20b"), "url");
  assert.equal(guess("&lt;b&gt;"), "html");
  assert.equal(guess("48 69 21"), "hex");
  assert.equal(guess("\\u00e9"), "unicode");
  assert.equal(guess("texto normal"), null);
});
