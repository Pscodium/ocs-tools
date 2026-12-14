import { $, $$, browser, expect } from "@wdio/globals";
import { clipboardText } from "../helpers/clipboard.ts";
import { webviewProcessCount } from "../helpers/app.ts";

// Clipboard sem timestamp (wdio.conf.ts): abre mostrando agora.

describe("plugin oficial: data e hora", () => {
  it("abre mostrando agora", async () => {
    await expect($('[data-testid="time-status"]')).toHaveText("Mostrando agora");
  });

  it("timestamp em segundos vira ISO e copia ao clicar", async () => {
    await $('[data-testid="time-input"]').setValue("0");
    await expect($('[data-testid="time-rows"]')).toHaveText(expect.stringContaining("1970-01-01T00:00:00.000Z"));
    const iso = (await $$('[data-testid="time-rows"] td.value'))[2];
    await iso.click();
    expect(clipboardText()).toBe("1970-01-01T00:00:00.000Z");
  });

  it("conta relativa e fusos", async () => {
    await $('[data-testid="time-input"]').setValue("agora + 3h");
    await expect($('[data-testid="time-rows"]')).toHaveText(expect.stringContaining("em 3 horas"));
    await expect($('[data-testid="time-zones"]')).toHaveText(expect.stringContaining("Asia/Tokyo"));
  });

  it("entrada inválida explica", async () => {
    await $('[data-testid="time-input"]').setValue("agora + 3 luas");
    await expect($('[data-testid="time-status"]')).toHaveText(expect.stringContaining("unidade desconhecida"));
  });

  it("Esc fecha e destrói a webview (ADR 0002)", async () => {
    await browser.keys("Escape");
    await browser.waitUntil(() => webviewProcessCount() === 0, { timeout: 10_000 });
  });
});
