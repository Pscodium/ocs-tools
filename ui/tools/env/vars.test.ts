import { test } from "node:test";
import assert from "node:assert/strict";
import { duplicates, filter, isList, merge, splitList } from "./vars.ts";

const v = (name: string, expanded: string, value = expanded) => ({ name, value, expanded });

test("merge ordena por nome e põe usuário antes do sistema", () => {
  const rows = merge([v("Path", "C:\\u"), v("TEMP", "C:\\t")], [v("path", "C:\\s"), v("OS", "Windows_NT")]);
  assert.deepEqual(
    rows.map((r) => `${r.name}:${r.scope}`),
    ["OS:system", "Path:user", "path:system", "TEMP:user"],
  );
});

test("filter busca no nome e no valor expandido, e por escopo", () => {
  const rows = merge([v("JAVA_HOME", "C:\\jdk")], [v("windir", "C:\\WINDOWS", "%SystemRoot%")]);
  assert.equal(filter(rows, "java").length, 1);
  assert.equal(filter(rows, "c:\\windows").length, 1);
  assert.equal(filter(rows, "systemroot").length, 0, "busca no valor expandido");
  assert.equal(filter(rows, "", "system").length, 1);
  assert.equal(filter(rows, "  ").length, 2);
});

test("listas separadas por ponto e vírgula", () => {
  assert.ok(isList(v("Path", "a;b")));
  assert.ok(!isList(v("OS", "Windows_NT")));
  assert.deepEqual(splitList(" C:\\a ;;C:\\b;"), ["C:\\a", "C:\\b"]);
});

test("duplicates ignora caixa e barra final", () => {
  assert.deepEqual([...duplicates(["C:\\Bin", "c:\\bin\\", "D:\\x", "C:\\bin"])], [1, 3]);
});
