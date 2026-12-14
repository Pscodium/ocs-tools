import { $, browser, expect } from "@wdio/globals";
import { clipboardText } from "../helpers/clipboard.ts";
import { webviewProcessCount } from "../helpers/app.ts";

const EXPIRED = "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJzdWIiOiIxIiwiZXhwIjoxMDAwMDAwMDAwfQ.sig";

describe("plugin oficial: JWT", () => {
  it("abre decodificando o token copiado (com Bearer)", async () => {
    await expect($('[data-testid="jwt-payload"]')).toHaveText(expect.stringContaining('"name": "Ana"'));
    await expect($('[data-testid="jwt-status"]')).toHaveText("válido");
    await expect($('[data-testid="jwt-alg"]')).toHaveText("alg: HS256");
    await expect($('[data-claim="exp"]')).toHaveText(expect.stringContaining("2100"));
  });

  it("marca expirado e mostra erro para lixo", async () => {
    const input = $('[data-testid="jwt-input"]');
    await input.setValue(EXPIRED);
    await expect($('[data-testid="jwt-status"]')).toHaveText("expirado");
    await input.setValue("não é token");
    await expect($('[data-testid="jwt-error"]')).toHaveText(expect.stringContaining("3 partes"));
  });

  it("copia o payload formatado", async () => {
    await $('[data-testid="jwt-input"]').setValue(EXPIRED);
    await $('[data-testid="jwt-copy-payload"]').click();
    await browser.waitUntil(() => clipboardText().includes('"exp": 1000000000'));
  });

  it("Esc fecha e destrói a webview", async () => {
    await browser.keys("Escape");
    await browser.waitUntil(() => webviewProcessCount() === 0, { timeout: 10_000 });
  });
});
