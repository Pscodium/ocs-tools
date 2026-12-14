import { $, browser, expect } from "@wdio/globals";
import { webviewProcessCount } from "../helpers/app.ts";

describe("plugin oficial: texto para o celular", () => {
  it("abre com o link copiado e desenha o QR (Core API qr.svg)", async () => {
    await expect($('[data-testid="ts-input"]')).toHaveValue("https://example.com/ocs");
    await expect($('[data-testid="ts-info"]')).toHaveText(expect.stringContaining("Link"));
    await $('[data-testid="ts-qr"] svg').waitForExist();
  });

  it("recusa texto grande demais e apaga o QR", async () => {
    await $('[data-testid="ts-input"]').setValue("a".repeat(3000));
    await expect($('[data-testid="ts-info"]')).toHaveText(expect.stringContaining("Grande demais"));
    await expect($('[data-testid="ts-qr"] svg')).not.toBeExisting();
  });

  it("aba Wi-Fi gera QR de rede", async () => {
    await $('[data-testid="ts-tab-wifi"]').click();
    await $('[data-testid="ts-ssid"]').setValue("Casa");
    await $('[data-testid="ts-pass"]').setValue("segredo123");
    await expect($('[data-testid="ts-info"]')).toHaveText(expect.stringContaining("Wi-Fi"));
    await $('[data-testid="ts-qr"] svg').waitForExist();
  });

  it("Esc fecha e destrói a webview", async () => {
    await browser.keys("Escape");
    await browser.waitUntil(() => webviewProcessCount() === 0, { timeout: 10_000 });
  });
});
