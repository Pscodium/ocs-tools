import { mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { $, $$, browser, expect } from "@wdio/globals";
import { webviewProcessCount } from "../helpers/app.ts";

const CONTENT = "conteúdo de teste do share";
const dir = mkdtempSync(join(tmpdir(), "ocs-share-e2e-"));
const fileA = join(dir, "relatório final.txt");
const fileB = join(dir, "b.bin");
writeFileSync(fileA, CONTENT);
writeFileSync(fileB, Buffer.alloc(2048, 7));

/** O seletor nativo não é automatizável: o build de e2e expõe `share_add_paths`. */
function addPaths(paths: string[]) {
  return browser.execute(
    (p) => (window as any).__TAURI_INTERNALS__.invoke("share_add_paths", { paths: p }),
    paths,
  );
}

describe("share", () => {
  let url = "";

  it("abre vazio, sem servidor", async () => {
    await $('[data-testid="share-empty"]').waitForDisplayed();
    await expect($('[data-testid="share-pick"]')).toBeDisplayed();
  });

  it("adicionar arquivos sobe o servidor com URL, QR e lista", async () => {
    await addPaths([fileA, fileB, dir]); // pasta é ignorada
    await $('[data-testid="share-url"]').waitForDisplayed();
    url = await $('[data-testid="share-url"]').getText();
    expect(url).toMatch(/^http:\/\/\d+\.\d+\.\d+\.\d+:\d+\/[0-9a-f]{32}\/$/);
    await expect($('[data-testid="share-qr"] svg')).toExist();
    expect(await $$('[data-testid="share-file"]').length).toBe(2);
  });

  it("o celular (aqui, o Node) lista e baixa o arquivo pela LAN", async () => {
    const index = await fetch(url);
    expect(index.status).toBe(200);
    const html = await index.text();
    expect(html).toContain("relatório final.txt");

    const link = html.match(/href="([^"]+)"/)![1];
    const file = await fetch(new URL(link, url));
    expect(file.status).toBe(200);
    expect(file.headers.get("content-disposition")).toContain("filename*=UTF-8''relat%C3%B3rio%20final.txt");
    expect(await file.text()).toBe(CONTENT);
    await expect($('[data-testid="share-status"]')).toHaveText(expect.stringContaining("1 download"));
  });

  it("token errado dá 404", async () => {
    const wrong = url.replace(/[0-9a-f]{32}/, "0".repeat(32));
    expect((await fetch(wrong)).status).toBe(404);
  });

  it("parar derruba o servidor", async () => {
    await $('[data-testid="share-stop"]').click();
    await $('[data-testid="share-empty"]').waitForDisplayed();
    await expect(fetch(url, { signal: AbortSignal.timeout(3000) })).rejects.toThrow();
  });

  it("Esc fecha, derruba o servidor e destrói a webview (ADR 0002)", async () => {
    await addPaths([fileA]);
    await $('[data-testid="share-url"]').waitForDisplayed();
    const live = await $('[data-testid="share-url"]').getText();
    await browser.keys("Escape");
    await browser.waitUntil(() => webviewProcessCount() === 0, {
      timeout: 10_000,
      timeoutMsg: "processos WebView2 continuam vivos depois de fechar o share",
    });
    await expect(fetch(live, { signal: AbortSignal.timeout(3000) })).rejects.toThrow();
  });
});
