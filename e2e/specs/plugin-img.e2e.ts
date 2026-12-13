import { mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { $, browser, expect } from "@wdio/globals";
import { webviewProcessCount } from "../helpers/app.ts";

// PNG 4×2 vermelho gerado na hora (sem fixture binária no repo).
function png(): string {
  const dir = mkdtempSync(join(tmpdir(), "ocs-img-e2e-"));
  const file = join(dir, "foto teste.png");
  const b64 =
    "iVBORw0KGgoAAAANSUhEUgAAAAQAAAACCAYAAAB/qH1jAAAAEklEQVR4nGP4z8DwHxkzoAsAAA8hD/EEN8afAAAAAElFTkSuQmCC";
  writeFileSync(file, Buffer.from(b64, "base64"));
  return file;
}

describe("plugin oficial: imagens", () => {
  it("abre na origem plugin:// com a área de soltar", async () => {
    await $('[data-testid="img-drop"]').waitForDisplayed();
    expect(await browser.getUrl()).toMatch(/^http:\/\/plugin\.localhost\/ocs\.plugin\.img\//);
  });

  it("carrega a imagem escolhida e mostra o resultado em WebP", async () => {
    // Seletor de arquivo pelo WebDriver: o input precisa estar visível.
    await browser.execute(() => (document.getElementById("file")!.hidden = false));
    await $("#file").setValue(png());
    await expect($('[data-testid="img-info"]')).toHaveText(expect.stringContaining("4 × 2"));
    await expect($('[data-testid="img-result"]')).toHaveText(expect.stringContaining("WEBP"));
  });

  it("50% e PNG atualizam o resultado", async () => {
    await $('[data-scale="0.5"]').click();
    await $('[data-testid="img-format"]').selectByAttribute("value", "image/png");
    await expect($('[data-testid="img-result"]')).toHaveText(expect.stringContaining("2 × 1 · PNG"));
  });

  it("Esc fecha e destrói a webview (ADR 0002)", async () => {
    await browser.keys("Escape");
    await browser.waitUntil(() => webviewProcessCount() === 0, { timeout: 10_000 });
  });
});
