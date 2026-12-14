import { $, browser, expect } from "@wdio/globals";
import { clipboardText } from "../helpers/clipboard.ts";
import { webviewProcessCount } from "../helpers/app.ts";

describe("plugin oficial: codificar / decodificar", () => {
  it("codifica em Base64 enquanto digita e copia", async () => {
    await $('[data-codec="base64"]').click();
    await $('[data-testid="encode-dir-encode"]').click();
    await $('[data-testid="encode-input"]').setValue("olá");
    await expect($('[data-testid="encode-output"]')).toHaveValue("b2zDoQ==");
    await $('[data-testid="encode-copy"]').click();
    expect(clipboardText()).toBe("b2zDoQ==");
  });

  it("decodificar lixo mostra erro claro", async () => {
    await $('[data-testid="encode-dir-decode"]').click();
    await $('[data-testid="encode-input"]').setValue("%%%");
    await expect($('[data-testid="encode-status"]')).toHaveText(expect.stringContaining("não é Base64 válido"));
  });

  it("URL decodifica", async () => {
    await $('[data-codec="url"]').click();
    await $('[data-testid="encode-input"]').setValue("a%20b%26c");
    await expect($('[data-testid="encode-output"]')).toHaveValue("a b&c");
  });

  it("Esc fecha e destrói a webview (ADR 0002)", async () => {
    await browser.keys("Escape");
    await browser.waitUntil(() => webviewProcessCount() === 0, { timeout: 10_000 });
  });
});
