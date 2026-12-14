import { $, $$, browser, expect } from "@wdio/globals";
import { clipboardText } from "../helpers/clipboard.ts";
import { webviewProcessCount } from "../helpers/app.ts";

describe("plugin oficial: comparar textos", () => {
  it("mostra as diferenças lado a lado com a palavra trocada marcada", async () => {
    await $('[data-testid="diff-a"]').setValue("const total = 10;\nfim");
    await $('[data-testid="diff-b"]').setValue("const soma = 10;\nfim\nnova");
    await expect($('[data-testid="diff-stats"]')).toHaveText("+1 −0 ~1 linhas");
    const marks = await $$('[data-testid="diff-out"] mark');
    expect(await Promise.all(marks.map((m) => m.getText()))).toEqual(["total", "soma"]);
  });

  it("ignorar maiúsculas deixa iguais", async () => {
    await $('[data-testid="diff-a"]').setValue("Olá Mundo");
    await $('[data-testid="diff-b"]').setValue("olá mundo");
    await expect($('[data-testid="diff-stats"]')).toHaveText("+0 −0 ~1 linhas");
    await $('[data-testid="diff-ignore-case"]').click();
    await expect($('[data-testid="diff-stats"]')).toHaveText("Textos iguais");
  });

  it("copia o diff unificado", async () => {
    await $('[data-testid="diff-ignore-case"]').click();
    await $('[data-testid="diff-copy"]').click();
    await browser.waitUntil(() => clipboardText() === "- Olá Mundo\n+ olá mundo");
  });

  it("Esc fecha e destrói a webview", async () => {
    await browser.keys("Escape");
    await browser.waitUntil(() => webviewProcessCount() === 0, { timeout: 10_000 });
  });
});
