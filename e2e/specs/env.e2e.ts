import { $, $$, browser, expect } from "@wdio/globals";
import { clipboardText } from "../helpers/clipboard.ts";
import { webviewProcessCount } from "../helpers/app.ts";

const row = (name: string, scope: string) => $(`[data-testid="env-row"][data-name="${name}"][data-scope="${scope}"]`);

describe("env", () => {
  it("lista variáveis do usuário e do sistema", async () => {
    await row("windir", "system").waitForExist();
    await expect(row("windir", "system").$('[data-testid="env-value"]')).toHaveText(
      expect.stringMatching(/^[A-Z]:\\WINDOWS$/i),
    );
    expect((await $$('[data-testid="env-row"][data-scope="user"]')).length).toBeGreaterThan(0);
  });

  it("busca por nome e filtra por escopo", async () => {
    await $('[data-testid="env-search"]').setValue("windir");
    await browser.waitUntil(async () => (await $$('[data-testid="env-row"]')).length === 1);
    await $('[data-testid="env-scope-user"]').click();
    await browser.waitUntil(async () => (await $$('[data-testid="env-row"]')).length === 0);
    await $('[data-testid="env-scope-all"]').click();
  });

  it("quebra o PATH em linhas e copia um item", async () => {
    // setValue("") não dispara `input`: busca algo que mantém o PATH na lista.
    await $('[data-testid="env-search"]').setValue("path");
    const path = row("path", "system");
    await path.$('[data-testid="env-toggle"]').click();
    const [first] = await path.$$('[data-testid="env-items"] button');
    const text = await first.getText();
    expect(text).not.toContain(";");
    await first.click();
    await browser.waitUntil(() => clipboardText() === text);
  });

  it("Esc fecha e destrói a webview", async () => {
    await browser.keys("Escape");
    await browser.waitUntil(() => webviewProcessCount() === 0, { timeout: 10_000 });
  });
});
