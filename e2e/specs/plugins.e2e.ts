import { existsSync } from "node:fs";
import { join } from "node:path";
import { $, browser, expect } from "@wdio/globals";
import { APP_DATA, EXAMPLE_PLUGIN, webviewProcessCount } from "../helpers/app.ts";

const item = () => $('[data-testid="plugin-item"][data-id="dev.exemplo.uuid"]');
const pluginDir = join(APP_DATA, "plugins", "dev.exemplo.uuid");

/** O diálogo nativo de confirmação não é automatizável: o build de e2e expõe `plugins_install_path`. */
function installPath(path: string) {
  return browser.execute(
    (p) =>
      (window as any).__TAURI_INTERNALS__.invoke("plugins_install_path", { path: p }).then(
        () => "ok",
        (e: unknown) => String(e),
      ),
    path,
  );
}

describe("plugins", () => {
  it("abre a janela de plugins", async () => {
    await $('[data-testid="plugins-install-folder"]').waitForDisplayed();
  });

  it("remove o plugin (dois cliques) e apaga a pasta", async () => {
    if (!(await item().isExisting())) {
      expect(await installPath(EXAMPLE_PLUGIN)).toBe("ok");
      await browser.keys("F5"); // sem efeito; a lista recarrega no foco
      await browser.execute(() => window.dispatchEvent(new Event("focus")));
      await item().waitForDisplayed();
    }
    const remove = await item().$('[data-testid="plugin-remove"]');
    await remove.click();
    await expect(remove).toHaveText("Confirmar?");
    await remove.click();
    await item().waitForExist({ reverse: true });
    expect(existsSync(pluginDir)).toBe(false);
  });

  it("instala de uma pasta: aparece com as permissões traduzidas", async () => {
    expect(await installPath(EXAMPLE_PLUGIN)).toBe("ok");
    await browser.execute(() => window.dispatchEvent(new Event("focus")));
    await item().waitForDisplayed();
    await expect(item()).toHaveText(expect.stringContaining("Escrever na área de transferência"));
    await expect(item()).toHaveText(expect.stringContaining("Gerar UUID e copiar"));
    expect(existsSync(join(pluginDir, "manifest.json"))).toBe(true);
  });

  it("recusa id reservado das nativas", async () => {
    const res = await installPath(join(EXAMPLE_PLUGIN, "..", "..", "src-tauri"));
    expect(res).not.toBe("ok");
  });

  it("Esc fecha e destrói a webview (ADR 0002)", async () => {
    await browser.keys("Escape");
    await browser.waitUntil(() => webviewProcessCount() === 0, {
      timeout: 10_000,
      timeoutMsg: "processos WebView2 continuam vivos depois de fechar plugins",
    });
  });
});
