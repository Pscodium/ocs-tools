import { $, browser, expect } from "@wdio/globals";
import { clipboardText } from "../helpers/clipboard.ts";
import { webviewProcessCount } from "../helpers/app.ts";

describe("paleta: calculadora na busca", () => {
  it("texto comum não mostra conta", async () => {
    await $('[data-testid="palette-search"]').setValue("portas");
    await expect($('[data-testid="palette-calc"]')).not.toExist();
  });

  it("conta vira a primeira linha, selecionada", async () => {
    await $('[data-testid="palette-search"]').setValue("2 * (3 + 4)");
    const calc = $('[data-testid="palette-calc"]');
    await expect(calc).toHaveText(expect.stringContaining("= 14"));
    await expect(calc).toHaveAttribute("aria-selected", "true");
  });

  it("Enter copia o resultado e fecha a paleta", async () => {
    await $('[data-testid="palette-search"]').setValue("255 em hex");
    await expect($('[data-testid="palette-calc"]')).toHaveText(expect.stringContaining("0xFF"));
    await browser.keys("Enter");
    await browser.waitUntil(() => webviewProcessCount() === 0, { timeout: 10_000 });
    expect(clipboardText()).toBe("0xFF");
  });
});
