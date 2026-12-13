import { existsSync } from "node:fs";
import { join } from "node:path";
import { $, browser, expect } from "@wdio/globals";
import { APP_DATA, webviewProcessCount } from "../helpers/app.ts";

// Build de e2e: a loja lê e2e/.store (OCS_STORE_DIR, gerado no onPrepare), sem rede.
// Com a loja local o build de e2e pula o diálogo nativo de permissões.
const ID = "ocs.plugin.teste";
const card = () => $(`[data-testid="store-item"][data-id="${ID}"]`);

describe("loja de plugins", () => {
  it("abre na aba Loja com o catálogo local", async () => {
    await card().waitForDisplayed({ timeout: 15_000 });
    await expect(card()).toHaveText(expect.stringContaining("Teste da loja"));
    await expect(card()).toHaveText(expect.stringContaining("Oficial"));
    await expect(card()).toHaveText(expect.stringContaining("Escrever na área de transferência"));
  });

  it("instala pela loja: vira 'Instalado' e aparece como Oficial", async () => {
    const install = card().$('[data-testid="store-install"]');
    if (await install.isExisting()) {
      await expect(install).toHaveText("Instalar");
      await install.click();
    }
    await card().$('[data-testid="store-installed"]').waitForDisplayed({ timeout: 15_000 });
    expect(existsSync(join(APP_DATA, "plugins", ID, "manifest.json"))).toBe(true);
    await $('[data-testid="tab-installed"]').click();
    const item = $(`[data-testid="plugin-item"][data-id="${ID}"]`);
    await expect(item).toHaveText(expect.stringContaining("Oficial"));
  });

  it("remove o oficial pela aba Instalados", async () => {
    const remove = $(`[data-testid="plugin-item"][data-id="${ID}"] [data-testid="plugin-remove"]`);
    await remove.click();
    await remove.click();
    await $(`[data-testid="plugin-item"][data-id="${ID}"]`).waitForExist({ reverse: true });
    expect(existsSync(join(APP_DATA, "plugins", ID))).toBe(false);
    await $('[data-testid="tab-store"]').click();
  });

  it("busca filtra o catálogo", async () => {
    await $('[data-testid="store-search"]').setValue("nada-disso");
    await $('[data-testid="store-empty"]').waitForDisplayed();
    await $('[data-testid="store-search"]').setValue("teste");
    await card().waitForDisplayed();
  });

  it("Esc fecha e destrói a webview (ADR 0002)", async () => {
    await browser.keys("Escape");
    await browser.waitUntil(() => webviewProcessCount() === 0, { timeout: 10_000 });
  });
});
