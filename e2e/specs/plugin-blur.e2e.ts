import { execFileSync } from "node:child_process";
import { $, browser, expect } from "@wdio/globals";
import { webviewProcessCount } from "../helpers/app.ts";

/** Tamanho da imagem no clipboard (px), ou "" se não houver imagem. */
function clipboardImageSize(): string {
  return execFileSync(
    "powershell",
    [
      "-NoProfile",
      "-NonInteractive",
      "-Command",
      "Add-Type -AssemblyName System.Windows.Forms; $i = [System.Windows.Forms.Clipboard]::GetImage(); if ($i) { \"$($i.Width)x$($i.Height)\" }",
    ],
    { encoding: "utf8" },
  ).trim();
}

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

describe("plugin oficial: print com desfoque", () => {
  let scale = 1;

  it("abre o overlay com o frame congelado", async () => {
    await $('[data-testid="blur-bar"]').waitForDisplayed();
    scale = await browser.execute(() => devicePixelRatio);
  });

  it("escolhe a área, aplica uma tarja e Enter copia a imagem e fecha", async () => {
    await drag(100, 100, 300, 200);
    await $('[data-testid="blur-copy"]').waitForDisplayed();
    await drag(120, 120, 200, 160);
    await browser.keys("Enter");
    await browser.waitUntil(() => webviewProcessCount() === 0, { timeout: 10_000 });
    const [w, h] = clipboardImageSize().split("x").map(Number);
    expect(Math.abs(w - 200 * scale)).toBeLessThanOrEqual(2);
    expect(Math.abs(h - 100 * scale)).toBeLessThanOrEqual(2);
  });
});
