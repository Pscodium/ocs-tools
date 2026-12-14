import assert from "node:assert/strict";
import { test } from "node:test";
import { evaluate, explain, formatNumber } from "./calc.ts";

const r = (s: string) => evaluate(s)?.text ?? null;

test("contas básicas com precedência, parênteses e potência", () => {
  assert.equal(r("2 + 3 * 4"), "14");
  assert.equal(r("(2 + 3) * 4"), "20");
  assert.equal(r("2 ^ 3 ^ 2"), "512");
  assert.equal(r("-3 + 1"), "-2");
  assert.equal(r("10 / 4"), "2.5");
  assert.equal(r("1,5 * 2"), "3");
  assert.equal(r("0.1 + 0.2"), "0.3");
  assert.equal(r("3 × 4 ÷ 2"), "6");
});

test("funções, constantes e porcentagem", () => {
  assert.equal(r("sqrt(16) + abs(-2)"), "6");
  assert.equal(r("max(1; 7; 3)"), "7");
  assert.equal(r("max(1, 7)"), "7");
  assert.equal(r("2 * pi"), "6.283185307");
  assert.equal(r("200 + 10%"), "220");
  assert.equal(r("200 - 25%"), "150");
  assert.equal(r("50% * 80"), "40");
});

test("unidades: px/rem/pt e bytes", () => {
  assert.equal(r("24px em rem"), "1.5 rem");
  assert.equal(r("1.5rem to px"), "24 px");
  assert.equal(r("12pt em px"), "16 px");
  assert.equal(r("16 em rem"), "1 rem");
  assert.equal(r("1rem + 8px"), "1.5 rem");
  assert.equal(r("1.5 GB em MB"), "1536 MB");
  assert.equal(r("1 GB + 512 MB"), "1.5 GB");
  assert.equal(r("1gb / 512mb"), "2");
  assert.equal(r("3 * 2kb"), "6 KB");
});

test("bases", () => {
  assert.equal(r("255 em hex"), "0xFF");
  assert.equal(r("0xff + 1"), "256");
  assert.equal(r("0b101 * 2"), "10");
  assert.equal(r("10 em bin"), "0b1010");
  assert.equal(r("0x10 em dec"), "16");
});

test("não é conta: número sozinho, palavra, unidade sem operação", () => {
  assert.equal(evaluate(""), null);
  assert.equal(evaluate("42"), null);
  assert.equal(evaluate("16px"), null);
  assert.equal(evaluate("portas"), null);
  assert.equal(evaluate("ocs 2"), null);
  assert.equal(evaluate("2 +"), null);
});

test("explain lança com o motivo", () => {
  assert.throws(() => explain("1 / 0"), /divisão por zero/);
  assert.throws(() => explain("1px + 1mb"), /incompatíveis/);
  assert.throws(() => explain("10 em xyz"), /desconhecida/);
  assert.throws(() => explain("(1 + 2"), /falta/);
});

test("formatNumber", () => {
  assert.equal(formatNumber(1 / 3), "0.3333333333");
  assert.equal(formatNumber(1e20), "1e+20");
  assert.equal(formatNumber(-0), "0");
});
