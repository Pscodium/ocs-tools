// Roda com `pnpm test:ui`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { toAccelerator } from "./hotkey.ts";

const key = (code: string, mods: Partial<Record<"ctrlKey" | "altKey" | "shiftKey" | "metaKey", boolean>> = {}) => ({
  code,
  ctrlKey: false,
  altKey: false,
  shiftKey: false,
  metaKey: false,
  ...mods,
});

test("letra, dígito e tecla nomeada com modificadores", () => {
  assert.equal(toAccelerator(key("KeyC", { ctrlKey: true, altKey: true })), "Ctrl+Alt+C");
  assert.equal(toAccelerator(key("Digit1", { ctrlKey: true, shiftKey: true })), "Ctrl+Shift+1");
  assert.equal(toAccelerator(key("ArrowUp", { metaKey: true, shiftKey: true })), "Shift+Super+ArrowUp");
  assert.equal(toAccelerator(key("Space", { ctrlKey: true })), "Ctrl+Space");
});

test("F-keys valem sozinhas; letra solta não", () => {
  assert.equal(toAccelerator(key("F8")), "F8");
  assert.equal(toAccelerator(key("KeyA")), null);
});

test("só modificador ou tecla desconhecida ainda não forma atalho", () => {
  assert.equal(toAccelerator(key("ControlLeft", { ctrlKey: true })), null);
  assert.equal(toAccelerator(key("IntlRo", { ctrlKey: true })), null);
});
