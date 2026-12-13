import { $, browser, expect } from "@wdio/globals";
import { webviewProcessCount } from "../helpers/app.ts";

// O frame é a tela real: o texto reconhecido varia. Aqui se confere o fluxo
// (overlay → seleção → OCR do Windows → cartão); o reconhecimento em si tem
// teste unitário com texto desenhado (platform::ocr).
describe("ocr", () => {
  it("abre o overlay de seleção", async () => {
    await $('[data-testid="region-select"]').waitForDisplayed();
    await expect($('[data-testid="ocr-hint"]')).toHaveText(expect.stringContaining("Arraste"));
  });

  it("selecionar uma área roda o OCR e mostra o resultado", async () => {
    await browser
      .action("pointer")
      .move({ x: 40, y: 40 })
      .down()
      .move({ x: 300, y: 120, duration: 100 })
      .move({ x: 600, y: 240, duration: 100 })
      .up()
      .perform();
    await $('[data-testid="ocr-result"]').waitForDisplayed({ timeout: 15_000 });
  });

  it("Esc fecha e destrói a webview (ADR 0002)", async () => {
    await browser.keys("Escape");
    await browser.waitUntil(() => webviewProcessCount() === 0, {
      timeout: 10_000,
      timeoutMsg: "processos WebView2 continuam vivos depois de fechar o ocr",
    });
  });
});
