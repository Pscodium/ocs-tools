import { $, $$, browser, expect } from "@wdio/globals";
import { webviewProcessCount } from "../helpers/app.ts";

// Uma sessão = uma paleta aberta via `--open palette`. O teste de destruição fica
// por último: depois do Esc a webview some e a sessão do driver acaba junto.
describe("paleta", () => {
  it("abre com a busca focada e lista os comandos do registry", async () => {
    const search = await $('[data-testid="palette-search"]');
    await search.waitForDisplayed();
    await expect(search).toBeFocused();

    const items = await $$('[data-testid="palette-item"]');
    expect(items.length).toBeGreaterThanOrEqual(3);
    await expect(items[0]).toHaveAttribute("aria-selected", "true");
  });

  it("busca fuzzy ignora acentos e ordena pelo melhor resultado", async () => {
    await $('[data-testid="palette-search"]').setValue("atualizacoes");
    const first = await $('[data-testid="palette-item"]');
    await expect(first).toHaveAttribute("data-command", "dev.ocs.core/check-updates");
  });

  it("setas movem a seleção", async () => {
    await $('[data-testid="palette-search"]').setValue("o"); // casa vários
    await browser.keys("ArrowDown");
    const items = await $$('[data-testid="palette-item"]');
    await expect(items[1]).toHaveAttribute("aria-selected", "true");
    await browser.keys("ArrowUp");
    await expect(items[0]).toHaveAttribute("aria-selected", "true");
  });

  it("sem resultado mostra estado vazio", async () => {
    await $('[data-testid="palette-search"]').setValue("zzzz");
    await expect($('[data-testid="palette-empty"]')).toHaveText("Nenhum resultado.");
  });

  it("Esc fecha e destrói a webview (ADR 0002)", async () => {
    expect(webviewProcessCount()).toBeGreaterThan(0);
    await browser.keys("Escape");
    await browser.waitUntil(() => webviewProcessCount() === 0, {
      timeout: 10_000,
      timeoutMsg: "processos WebView2 continuam vivos depois de fechar a paleta",
    });
  });
});
