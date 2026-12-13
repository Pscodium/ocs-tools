import { existsSync, mkdtempSync, readFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { $, $$, browser, expect } from "@wdio/globals";
import { webviewProcessCount } from "../helpers/app.ts";

const dir = mkdtempSync(join(tmpdir(), "ocs-receive-e2e-"));

/** O seletor de pasta é nativo: o build de e2e expõe `receive_set_folder`. */
function setFolder(path: string) {
  return browser.execute(
    (p) => (window as any).__TAURI_INTERNALS__.invoke("receive_set_folder", { path: p }),
    path,
  );
}

function upload(url: string, name: string, body: string) {
  return fetch(new URL(`upload?name=${encodeURIComponent(name)}`, url), { method: "PUT", body });
}

describe("receive", () => {
  let url = "";

  it("abre com o servidor no ar, URL com token e QR", async () => {
    await $('[data-testid="receive-url"]').waitForDisplayed();
    url = await $('[data-testid="receive-url"]').getText();
    expect(url).toMatch(/^http:\/\/\d+\.\d+\.\d+\.\d+:\d+\/[0-9a-f]{32}\/$/);
    await expect($('[data-testid="receive-qr"] svg')).toExist();
    await setFolder(dir);
  });

  it("o celular (aqui, o Node) abre a página de envio", async () => {
    const page = await fetch(url);
    expect(page.status).toBe(200);
    expect(await page.text()).toContain("Enviar para o PC");
  });

  it("recebe um arquivo e grava na pasta escolhida", async () => {
    const res = await upload(url, "relatório final.txt", "olá do celular");
    expect(res.status).toBe(200);
    expect(await res.text()).toBe("relatório final.txt");
    expect(readFileSync(join(dir, "relatório final.txt"), "utf8")).toBe("olá do celular");
    await $('[data-testid="receive-file"]').waitForDisplayed();
  });

  it("não sobrescreve: mesmo nome vira 'nome (1)'", async () => {
    const res = await upload(url, "relatório final.txt", "segundo");
    expect(await res.text()).toBe("relatório final (1).txt");
    await browser.waitUntil(async () => (await $$('[data-testid="receive-file"]').length) === 2);
  });

  it("nome com caminho é reduzido ao nome do arquivo", async () => {
    const res = await upload(url, "..\\..\\fora.txt", "x");
    expect(await res.text()).toBe("fora.txt");
    expect(existsSync(join(dir, "fora.txt"))).toBe(true);
  });

  it("token errado dá 404", async () => {
    const wrong = url.replace(/[0-9a-f]{32}/, "0".repeat(32));
    expect((await upload(wrong, "x.txt", "x")).status).toBe(404);
  });

  it("Esc fecha, derruba o servidor e destrói a webview (ADR 0002)", async () => {
    await browser.keys("Escape");
    await browser.waitUntil(() => webviewProcessCount() === 0, { timeout: 10_000 });
    await expect(fetch(url, { signal: AbortSignal.timeout(3000) })).rejects.toThrow();
  });
});
