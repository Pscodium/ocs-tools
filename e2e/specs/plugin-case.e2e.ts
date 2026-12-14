import { $, browser, expect } from "@wdio/globals";
import { clipboardText } from "../helpers/clipboard.ts";
import { webviewProcessCount } from "../helpers/app.ts";

const row = (key: string) => $(`[data-case="${key}"] .value`);

describe("plugin oficial: maiúsculas e formatos", () => {
  it("abre convertendo o texto copiado", async () => {
    await expect($('[data-testid="case-input"]')).toHaveValue("user id value");
    await expect(row("camel")).toHaveText("userIdValue");
    await expect(row("snake")).toHaveText("user_id_value");
  });

  it("clique copia no formato escolhido", async () => {
    await $('[data-testid="case-input"]').setValue("Ação Rápida");
    await expect(row("slug")).toHaveText("acao-rapida");
    await $('[data-case="slug"]').click();
    await browser.waitUntil(() => clipboardText() === "acao-rapida");
    await expect($('[data-testid="case-status"]')).toHaveText(expect.stringContaining("slug"));
  });

  it("Esc fecha e destrói a webview", async () => {
    await browser.keys("Escape");
    await browser.waitUntil(() => webviewProcessCount() === 0, { timeout: 10_000 });
  });
});
