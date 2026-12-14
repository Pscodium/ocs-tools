import { $, browser, expect } from "@wdio/globals";
import { webviewProcessCount } from "../helpers/app.ts";

const stat = (key: string) => $(`[data-stat="${key}"] b`);

describe("plugin oficial: contar texto", () => {
  it("abre contando o texto copiado", async () => {
    await expect($('[data-testid="count-input"]')).toHaveValue("Olá mundo. Olá de novo!");
    await expect(stat("words")).toHaveText("5");
    await expect(stat("sentences")).toHaveText("2");
    await expect($('[data-testid="count-top"]')).toHaveText(expect.stringContaining("olá (2)"));
  });

  it("recalcula enquanto digita", async () => {
    await $('[data-testid="count-input"]').setValue("a b\nc");
    await expect(stat("words")).toHaveText("3");
    await expect(stat("lines")).toHaveText("2");
    await expect(stat("chars")).toHaveText("5");
  });

  it("Esc fecha e destrói a webview", async () => {
    await browser.keys("Escape");
    await browser.waitUntil(() => webviewProcessCount() === 0, { timeout: 10_000 });
  });
});
