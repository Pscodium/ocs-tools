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

  it("botão direito edita o atalho, recusa conflito e restaura o padrão", async () => {
    // O padrão (Ctrl+Alt+P) pode estar preso pelo OCS Tools instalado: não depende dele.
    const search = () => $('[data-testid="palette-search"]');
    const item = (cmd: string) => $(`[data-testid="palette-item"][data-command="${cmd}"]`);
    const badge = (cmd: string) => item(cmd).$('[data-testid="palette-hotkey"]');
    const editor = () => $('[data-testid="hotkey-editor"]');
    const badgeText = async (cmd: string) => ((await badge(cmd).isExisting()) ? badge(cmd).getText() : null);

    await search().setValue("fixar area");
    const initial = await badgeText("dev.ocs.pin/pin");

    await item("dev.ocs.pin/pin").click({ button: "right" });
    await editor().waitForDisplayed();
    await browser.keys(["Control", "Alt", "Shift", "9"]);
    await expect($('[data-testid="hotkey-captured"]')).toHaveText("Ctrl+Alt+Shift+9");
    await browser.keys("Enter");
    await editor().waitForExist({ reverse: true });
    await expect(badge("dev.ocs.pin/pin")).toHaveText("Ctrl+Alt+Shift+9");

    await search().setValue("pegar cor");
    await item("dev.ocs.pick/pick").click({ button: "right" });
    await browser.keys(["Control", "Alt", "Shift", "9"]);
    await browser.keys("Enter");
    await expect($('[data-testid="hotkey-error"]')).toHaveText(expect.stringContaining("Fixar área da tela"));
    await browser.keys("Escape");
    await editor().waitForExist({ reverse: true });

    await search().setValue("fixar area");
    await item("dev.ocs.pin/pin").click({ button: "right" });
    await $('[data-testid="hotkey-reset"]').click();
    // Se o padrão estiver preso por outro app (ex.: OCS Tools instalado), o
    // erro aparece e nada muda; aí remove o atalho de teste.
    await browser.waitUntil(async () => !(await editor().isExisting()) || (await $('[data-testid="hotkey-error"]').isExisting()));
    if (await editor().isExisting()) {
      await expect($('[data-testid="hotkey-error"]')).toHaveText(expect.stringContaining("indisponível"));
      await $('[data-testid="hotkey-clear"]').click();
      await editor().waitForExist({ reverse: true });
      expect(await badgeText("dev.ocs.pin/pin")).toBe(null);
    } else {
      expect(await badgeText("dev.ocs.pin/pin")).toBe(initial);
    }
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
