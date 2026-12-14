import assert from "node:assert/strict";
import { test } from "node:test";
import { bytes, kind, MAX_BYTES, size, wifi } from "./lib.js";

test("bytes contam UTF-8", () => {
  assert.equal(bytes("ação"), 6);
});

test("tipo do conteúdo", () => {
  assert.equal(kind(" https://ex.com/a?b=1 "), "url");
  assert.equal(kind("https://ex.com e mais"), "text");
  assert.equal(kind("WIFI:T:WPA;S:x;P:y;;"), "wifi");
  assert.equal(kind("olá"), "text");
});

test("limites de tamanho", () => {
  assert.equal(size("  "), "empty");
  assert.equal(size("oi"), "ok");
  assert.equal(size("a".repeat(1000)), "dense");
  assert.equal(size("a".repeat(MAX_BYTES)), "dense");
  assert.equal(size("a".repeat(MAX_BYTES + 1)), "too-big");
});

test("QR de Wi-Fi escapa caracteres especiais", () => {
  assert.equal(wifi("Casa;1", 'p"w'), 'WIFI:T:WPA;S:Casa\\;1;P:p\\"w;;');
  assert.equal(wifi("Livre", ""), "WIFI:T:nopass;S:Livre;;");
  assert.equal(wifi("X", "y", true), "WIFI:T:WPA;S:X;P:y;H:true;;");
});
