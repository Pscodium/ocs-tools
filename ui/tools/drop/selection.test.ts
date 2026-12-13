import { test } from "node:test";
import assert from "node:assert/strict";
import { clickSelect, dragIndices } from "./selection.ts";

test("arrastar item selecionado leva a seleção ordenada", () => {
  assert.deepEqual(dragIndices(new Set([3, 1]), 1), [1, 3]);
  assert.deepEqual(dragIndices(new Set([3, 1]), 2), [2]);
});

test("clique, ctrl e shift", () => {
  const none = { ctrl: false, shift: false };
  assert.deepEqual([...clickSelect(new Set([1, 2]), 4, null, none)], [4]);
  assert.deepEqual([...clickSelect(new Set([1, 2]), 2, 1, { ctrl: true, shift: false })], [1]);
  assert.deepEqual([...clickSelect(new Set(), 4, 1, { ctrl: false, shift: true })], [1, 2, 3, 4]);
});
