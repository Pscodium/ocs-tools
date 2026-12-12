import { execFileSync } from "node:child_process";
import { $, browser, expect } from "@wdio/globals";
import { webviewProcessCount } from "../helpers/app.ts";

const frame = () => $('[data-testid="pick-frame"]');
const colorLabel = () => $('[data-testid="pick-color"]');

function clipboardText(): string {
  return execFileSync("powershell", ["-NoProfile", "-NonInteractive", "-Command", "Get-Clipboard"], {
    encoding: "utf8",
  }).trim();
}

describe("pick", () => {
  it("abre o overlay com o frame congelado do monitor", async () => {
    await frame().waitForDisplayed();
    // canvas com o tamanho do frame (px físicos), não o padrão 300×150
    await browser.waitUntil(async () => (await frame().getProperty("width")) !== 300, {
      timeoutMsg: "frame não desenhado",
    });
  });

  it("a lupa mostra a cor do pixel sob o cursor", async () => {
    await frame().moveTo({ xOffset: 40, yOffset: 40 });
    await expect(colorLabel()).toHaveAttribute("data-hex", /^#[0-9A-F]{6}$/);
  });

  it("Tab troca o formato: HEX → RGB → HSL → HEX", async () => {
    // O formato fica salvo entre execuções: começa de HEX.
    for (let i = 0; i < 3 && !(await colorLabel().getText()).startsWith("#"); i++) await browser.keys("Tab");
    await expect(colorLabel()).toHaveText(/^#[0-9A-F]{6}$/);
    await browser.keys("Tab");
    await expect(colorLabel()).toHaveText(/^rgb\(\d+, \d+, \d+\)$/);
    await browser.keys("Tab");
    await expect(colorLabel()).toHaveText(/^hsl\(\d+, \d+%, \d+%\)$/);
    await browser.keys("Tab");
    await expect(colorLabel()).toHaveText(/^#/);
  });

  it("clique copia a cor e destrói o overlay (ADR 0002)", async () => {
    const hex = await colorLabel().getText();
    await frame().click();
    await browser.waitUntil(() => webviewProcessCount() === 0, {
      timeout: 10_000,
      timeoutMsg: "processos WebView2 continuam vivos depois do pick",
    });
    // A lupa pode ter andado 1 px até o clique: confere só o formato.
    expect(hex).toMatch(/^#[0-9A-F]{6}$/);
    expect(clipboardText()).toMatch(/^#[0-9A-F]{6}$/);
  });
});
