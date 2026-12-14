import assert from "node:assert/strict";
import { test } from "node:test";
import { diffSeq, sideBySide, stats, unified, wordDiff } from "./lib.js";

const apply = (a, b, ops) => {
  const left = ops.filter((o) => o.op !== "ins").map((o) => a[o.a]);
  const right = ops.filter((o) => o.op !== "del").map((o) => b[o.b]);
  return [left.join(""), right.join("")];
};

test("diffSeq reconstrói os dois lados e é mínimo", () => {
  const cases = [["ABCABBA", "CBABAC"], ["", "abc"], ["abc", ""], ["abc", "abc"], ["", ""], ["kitten", "sitting"]];
  for (const [a, b] of cases) {
    const ops = diffSeq([...a], [...b]);
    assert.deepEqual(apply([...a], [...b], ops), [a, b], `${a} → ${b}`);
  }
  // Exemplo clássico do artigo do Myers: D = 5.
  assert.equal(diffSeq([..."ABCABBA"], [..."CBABAC"]).filter((o) => o.op !== "eq").length, 5);
});

test("diffSeq aleatório reconstrói", () => {
  let seed = 7;
  const rnd = () => (seed = (seed * 1103515245 + 12345) & 0x7fffffff) % 4;
  for (let i = 0; i < 200; i++) {
    const a = Array.from({ length: rnd() * 3 }, rnd).join("");
    const b = Array.from({ length: rnd() * 3 }, rnd).join("");
    assert.deepEqual(apply([...a], [...b], diffSeq([...a], [...b])), [a, b]);
  }
});

test("lado a lado pareia trocas e conta", () => {
  const rows = sideBySide("a\nb\nc\nd", "a\nB\nc\nd\ne\n");
  assert.deepEqual(rows.map((r) => r.type), ["eq", "chg", "eq", "eq", "ins"]);
  assert.deepEqual(stats(rows), { added: 1, removed: 0, changed: 1 });
  assert.equal(rows[4].right.n, 5);
  assert.equal(unified(rows), "  a\n- b\n+ B\n  c\n  d\n+ e");
});

test("ignorar caixa e espaços", () => {
  assert.deepEqual(sideBySide("Foo  bar", "foo bar", { ignoreCase: true, ignoreWhitespace: true }).map((r) => r.type), ["eq"]);
  assert.deepEqual(sideBySide("Foo", "foo").map((r) => r.type), ["chg"]);
  assert.deepEqual(sideBySide("a\r\nb", "a\nb").map((r) => r.type), ["eq", "eq"]);
});

test("diff de palavras marca só o que mudou", () => {
  const w = wordDiff("const total = 10;", "const soma = 10;");
  assert.deepEqual(w.left.filter((p) => p.changed).map((p) => p.text), ["total"]);
  assert.deepEqual(w.right.filter((p) => p.changed).map((p) => p.text), ["soma"]);
  assert.equal(w.left.map((p) => p.text).join(""), "const total = 10;");
});
