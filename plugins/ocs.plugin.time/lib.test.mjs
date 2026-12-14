import assert from "node:assert/strict";
import { test } from "node:test";
import { inZone, parseInput, relative, rows } from "./lib.js";

const NOW = Date.UTC(2026, 11, 13, 15, 0, 0); // 13/12/2026 15:00 UTC

test("números: segundos, ms e µs", () => {
  assert.deepEqual(parseInput("1765638000", NOW), { ms: 1765638000000, unit: "segundos" });
  assert.deepEqual(parseInput("1765638000123", NOW), { ms: 1765638000123, unit: "milissegundos" });
  assert.equal(parseInput("1765638000123456", NOW).unit, "microssegundos");
});

test("datas absolutas", () => {
  assert.equal(parseInput("2026-12-13T15:00:00Z", NOW).ms, NOW);
  assert.equal(parseInput("agora", NOW).ms, NOW);
  assert.equal(parseInput("", NOW).ms, NOW);
  const br = new Date(parseInput("13/12/2026 10:30", NOW).ms);
  assert.deepEqual([br.getDate(), br.getMonth(), br.getHours(), br.getMinutes()], [13, 11, 10, 30]);
  assert.equal(new Date(parseInput("2026-12-13 08:05", NOW).ms).getHours(), 8);
});

test("deslocamentos", () => {
  assert.equal(parseInput("agora + 3h", NOW).ms, NOW + 3 * 3600e3);
  assert.equal(parseInput("+90min", NOW).ms, NOW + 90 * 60e3);
  assert.equal(parseInput("agora - 2 dias + 1,5h", NOW).ms, NOW - 2 * 86400e3 + 1.5 * 3600e3);
  assert.equal(new Date(parseInput("2026-01-31T00:00:00Z + 1 ano", NOW).ms).getUTCFullYear(), 2027);
  assert.match(parseInput("agora + 3 luas", NOW).error, /unidade desconhecida/);
  assert.match(parseInput("ontem à tarde", NOW).error, /não entendi/);
});

test("relativo e fusos", () => {
  assert.equal(relative(NOW + 3 * 3600e3, NOW), "em 3 horas");
  assert.equal(relative(NOW - 86400e3, NOW), "ontem");
  assert.match(inZone(NOW, "America/Sao_Paulo"), /^13\/12\/2026,? 12:00:00 \(UTC-03:00\)$/);
  assert.match(inZone(NOW, "UTC"), /15:00:00 \(UTC\+00:00\)$/);
  assert.equal(rows(NOW, NOW)[0][1], String(NOW / 1000));
  assert.equal(rows(NOW, NOW)[2][1], "2026-12-13T15:00:00.000Z");
});
