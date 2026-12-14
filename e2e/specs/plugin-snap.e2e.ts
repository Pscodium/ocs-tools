import { $, browser, expect } from "@wdio/globals";
import { clipboardImageSize } from "../helpers/clipboard.ts";
import { webviewProcessCount } from "../helpers/app.ts";

async function drag(x1: number, y1: number, x2: number, y2: number) {
  await browser
    .action("pointer")
    .move({ x: x1, y: y1 })
    .down()
    .move({ x: (x1 + x2) / 2, y: (y1 + y2) / 2, duration: 80 })
    .move({ x: x2, y: y2, duration: 80 })
    .up()
    .perform();
}

describe("plugin oficial: captura com anotação", () => {
  let scale = 1;

  it("abre o overlay pedindo a área", async () => {
    await expect($('[data-testid="snap-hint"]')).toHaveText(expect.stringContaining("Arraste"));
    scale = await browser.execute(() => devicePixelRatio);
  });

  it("escolhe a área e mostra a barra de ferramentas", async () => {
    await drag(100, 100, 400, 260);
    await $('[data-testid="snap-bar"]').waitForDisplayed();
  });

  it("anota com retângulo, seta e texto", async () => {
    await browser.keys("r");
    await drag(120, 120, 200, 180);
    await browser.keys("a");
    await drag(300, 240, 220, 150);
    await browser.keys("t");
    await browser.action("pointer").move({ x: 250, y: 200 }).down().up().perform();
    await $('[data-testid="snap-text"]').waitForDisplayed();
    await $('[data-testid="snap-text"]').setValue("ok");
    await browser.keys("Enter");
    await $('[data-testid="snap-text"]').waitForDisplayed({ reverse: true });
  });

  it("Copiar põe a imagem da área no clipboard e fecha", async () => {
    await $('[data-testid="snap-copy"]').click();
    await browser.waitUntil(() => webviewProcessCount() === 0, { timeout: 10_000 });
    const [w, h] = clipboardImageSize().split("x").map(Number);
    expect(Math.abs(w - 300 * scale)).toBeLessThanOrEqual(2);
    expect(Math.abs(h - 160 * scale)).toBeLessThanOrEqual(2);
  });
});
