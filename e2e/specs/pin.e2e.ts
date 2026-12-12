import { $, browser, expect } from "@wdio/globals";
import { webviewProcessCount } from "../helpers/app.ts";

const layer = () => $('[data-testid="region-select"]');

describe("pin", () => {
  it("abre o overlay de seleção", async () => {
    await layer().waitForDisplayed();
    await expect($('[data-testid="pin-hint"]')).toHaveText(expect.stringContaining("Arraste"));
  });

  it("arrastar cria um pin com a área escolhida e fecha o overlay", async () => {
    const overlay = await browser.getWindowHandle();
    await browser
      .action("pointer")
      .move({ x: 100, y: 100 })
      .down()
      .move({ x: 180, y: 150, duration: 100 })
      .move({ x: 260, y: 220, duration: 100 })
      .up()
      .perform();

    let pin = "";
    await browser.waitUntil(
      async () => {
        const handles = await browser.getWindowHandles().catch(() => [] as string[]);
        pin = handles.find((h) => h !== overlay) ?? "";
        return pin !== "" && !handles.includes(overlay);
      },
      { timeoutMsg: "pin não abriu ou overlay não fechou" },
    );
    await browser.switchToWindow(pin);
    await $('[data-testid="pin-view"]').waitForDisplayed();
    const { width, height } = await browser.getWindowSize();
    expect(width).toBeGreaterThan(50);
    expect(height).toBeGreaterThan(30);
  });

  it("Esc fecha o pin e destrói a webview (ADR 0002)", async () => {
    await browser.keys("Escape");
    await browser.waitUntil(() => webviewProcessCount() === 0, {
      timeout: 10_000,
      timeoutMsg: "processos WebView2 continuam vivos depois de fechar o pin",
    });
  });
});
