import { $, browser, expect } from "@wdio/globals";
import { clipboardText } from "../helpers/clipboard.ts";
import { webviewProcessCount } from "../helpers/app.ts";

describe("plugin oficial: gerador de ids", () => {
  it("abre com os tipos de id", async () => {
    await $('[data-testid="uuid-kinds"] [data-kind="v7"]').waitForDisplayed();
  });

  it("v7 gera, lista e copia", async () => {
    await $('[data-kind="v7"]').click();
    await $('[data-testid="uuid-generate"]').click();
    const item = $('[data-testid="uuid-item"]');
    await item.waitForDisplayed();
    const id = await item.getText();
    expect(id).toMatch(/^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/);
    expect(clipboardText()).toBe(id);
  });

  it("ULID em lote copia um por linha", async () => {
    await $('[data-kind="ulid"]').click();
    await $("#count").setValue("3");
    await $('[data-testid="uuid-generate"]').click();
    await expect($('[data-testid="uuid-status"]')).toHaveText(expect.stringContaining("3 ids"));
    const lines = clipboardText().split(/\r?\n/);
    expect(lines).toHaveLength(3);
    for (const l of lines) expect(l).toMatch(/^[0-9A-HJKMNP-TV-Z]{26}$/);
  });

  it("Esc fecha e destrói a webview (ADR 0002)", async () => {
    await browser.keys("Escape");
    await browser.waitUntil(() => webviewProcessCount() === 0, { timeout: 10_000 });
  });
});
