import { $, browser, expect } from "@wdio/globals";
import { clipboardText } from "../helpers/clipboard.ts";
import { webviewProcessCount } from "../helpers/app.ts";

// O plugin abre já com o JSON do clipboard: o wdio.conf.ts (CLIPBOARD_BY_SPEC)
// coloca um antes da janela abrir.

describe("plugin oficial: JSON", () => {
  it("abre com o JSON do clipboard já formatado", async () => {
    await expect($('[data-testid="json-status"]')).toHaveText(expect.stringContaining("JSON válido"));
    await expect($('[data-testid="json-output"]')).toHaveValue(expect.stringContaining('\n  "b": 1,'));
  });

  it("consulta por caminho", async () => {
    await $('[data-testid="json-query"]').setValue("users[*].name");
    await expect($('[data-testid="json-output"]')).toHaveValue('[\n  "Ana",\n  "Bia"\n]');
    await $('[data-testid="json-query"]').setValue("users[1].name");
    await expect($('[data-testid="json-output"]')).toHaveValue("Bia");
  });

  it("minificado e copiar", async () => {
    await $('[data-testid="json-query"]').setValue(" ");
    await $('[data-testid="json-indent"]').selectByAttribute("value", "0");
    await $('[data-testid="json-copy"]').click();
    expect(clipboardText()).toBe('{"b":1,"users":[{"name":"Ana"},{"name":"Bia"}]}');
  });

  it("JSON inválido mostra linha e coluna", async () => {
    await $('[data-testid="json-input"]').setValue('{\n  "a": 1,\n}');
    await expect($('[data-testid="json-status"]')).toHaveText(expect.stringContaining("linha 3"));
  });

  it("Esc fecha e destrói a webview (ADR 0002)", async () => {
    await browser.keys("Escape");
    await browser.waitUntil(() => webviewProcessCount() === 0, { timeout: 10_000 });
  });
});
