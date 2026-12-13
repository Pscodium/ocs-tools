import { execFileSync } from "node:child_process";
import { $, browser, expect } from "@wdio/globals";
import { webviewProcessCount } from "../helpers/app.ts";

/** Código WebDriver da tecla Shift. */
const SHIFT = "\uE008";
const label = () => $('[data-testid="ruler-label"]');

function clipboardText(): string {
  return execFileSync("powershell", ["-NoProfile", "-NonInteractive", "-Command", "Get-Clipboard"], {
    encoding: "utf8",
  }).trim();
}

/** Arrasta em px CSS. O e2e roda em escala 100%: px CSS = px do frame. */
async function drag(from: [number, number], to: [number, number], shift = false) {
  if (shift) await browser.action("key").down(SHIFT).perform(true);
  await browser
    .action("pointer")
    .move({ x: from[0], y: from[1] })
    .down()
    .move({ x: Math.round((from[0] + to[0]) / 2), y: Math.round((from[1] + to[1]) / 2), duration: 50 })
    .move({ x: to[0], y: to[1], duration: 50 })
    .up()
    .perform();
  if (shift) await browser.action("key").up(SHIFT).perform();
}

describe("ruler", () => {
  before(async () => {
    await $('[data-testid="ruler-layer"]').waitForDisplayed();
    // O modo fica salvo entre execuções: começa em "linha".
    if ((await $('[data-testid="ruler-hint"]').getText()).includes("Tab: caixa")) await browser.keys("Tab");
  });

  it("arrastar mede a distância em linha reta", async () => {
    await drag([100, 100], [130, 140]);
    await expect(label()).toHaveText("50 px (30 × 40)");
  });

  it("setas ajustam a ponta 1 px", async () => {
    await browser.keys("ArrowRight");
    await expect(label()).toHaveText(expect.stringContaining("(31 × 40)"));
  });

  it("Tab troca para caixa (largura × altura)", async () => {
    await browser.keys("Tab");
    await expect(label()).toHaveText("31 × 40 px");
    await browser.keys("Tab");
  });

  it("Shift prende ao eixo dominante", async () => {
    await drag([200, 200], [320, 212], true);
    await expect(label()).toHaveText("120 px");
  });

  it("Enter copia a medida", async () => {
    await browser.keys("Enter");
    await expect(label()).toHaveText(expect.stringContaining("copiado"));
    expect(clipboardText()).toBe("120 px");
  });

  it("Esc fecha e destrói a webview (ADR 0002)", async () => {
    await browser.keys("Escape");
    await browser.waitUntil(() => webviewProcessCount() === 0, {
      timeout: 10_000,
      timeoutMsg: "processos WebView2 continuam vivos depois de fechar a régua",
    });
  });
});
