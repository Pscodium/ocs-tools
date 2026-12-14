import { $, $$, browser, expect } from "@wdio/globals";
import { clipboardText } from "../helpers/clipboard.ts";
import { webviewProcessCount } from "../helpers/app.ts";

describe("calc (janela)", () => {
  it("mostra o resultado enquanto digita", async () => {
    await $('[data-testid="calc-input"]').setValue("24px em rem");
    await expect($('[data-testid="calc-result"]')).toHaveText("= 1.5 rem");
  });

  it("explica o erro", async () => {
    await $('[data-testid="calc-input"]').setValue("1 / 0");
    await expect($('[data-testid="calc-result"]')).toHaveText(expect.stringContaining("divisão por zero"));
  });

  it("Enter copia e guarda no histórico", async () => {
    await $('[data-testid="calc-input"]').setValue("1.5 GB em MB");
    await browser.keys("Enter");
    await browser.waitUntil(() => clipboardText() === "1536 MB");
    await expect($$('[data-testid="calc-history"]')).toBeElementsArrayOfSize(1);
    await expect($('[data-testid="calc-input"]')).toHaveValue("");
  });

  it("Esc fecha e destrói a webview", async () => {
    await browser.keys("Escape");
    await browser.waitUntil(() => webviewProcessCount() === 0, { timeout: 10_000 });
  });
});
