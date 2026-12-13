import { execFileSync } from "node:child_process";
import { $, $$, browser, expect } from "@wdio/globals";
import { runCommand, webviewProcessCount } from "../helpers/app.ts";

// O plugin de exemplo (plugins-examples/uuid) é copiado para a pasta de
// plugins antes da sessão (wdio.conf.ts) e aberto com `--open=dev.exemplo.uuid`.
const UUID = /^[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-4[0-9a-fA-F]{3}-[89abAB][0-9a-fA-F]{3}-[0-9a-fA-F]{12}$/;

function clipboardText(): string {
  return execFileSync("powershell", ["-NoProfile", "-NonInteractive", "-Command", "Get-Clipboard"], {
    encoding: "utf8",
  }).trim();
}

function invoke(cmd: string, args: Record<string, unknown> = {}) {
  return browser.execute(
    (c, a) =>
      (window as any).__TAURI_INTERNALS__.invoke(c, a).then(
        (v: unknown) => ({ ok: true, v }),
        (e: unknown) => ({ ok: false, e: String(e) }),
      ),
    cmd,
    args,
  ) as Promise<{ ok: boolean; v?: unknown; e?: string }>;
}

describe("plugin de exemplo (uuid)", () => {
  it("abre na origem plugin:// com o SDK servido pelo app", async () => {
    await $("#generate").waitForDisplayed();
    expect(await browser.getUrl()).toMatch(/^http:\/\/plugin\.localhost\/dev\.exemplo\.uuid\/index\.html\?command=open$/);
  });

  it("gera, copia e guarda no storage do plugin", async () => {
    await $("#generate").click();
    const first = await $('[data-testid="uuid-item"]');
    await first.waitForDisplayed();
    const id = await first.getText();
    expect(id).toMatch(UUID);
    expect(clipboardText()).toBe(id);
  });

  it("permissão não declarada é recusada pela Core API", async () => {
    const res = await invoke("shell_open", { url: "https://example.com" });
    expect(res.ok).toBe(false);
    expect(res.e).toContain("não declarou a permissão 'shell:open'");
  });

  it("comando fora da Core API é bloqueado pela capability", async () => {
    const res = await invoke("ports_list");
    expect(res.ok).toBe(false);
  });

  it("comando no-view roda numa webview invisível, copia e fecha", async () => {
    const before = await $$('[data-testid="uuid-item"]').length;
    const clip = clipboardText();
    runCommand("dev.exemplo.uuid/generate");
    await browser.waitUntil(() => clipboardText() !== clip && UUID.test(clipboardText()), {
      timeoutMsg: "no-view não copiou um UUID novo",
    });
    // o histórico (storage) ganhou o novo item: aparece ao gerar de novo na janela
    await $("#generate").click();
    await browser.waitUntil(async () => (await $$('[data-testid="uuid-item"]').length) >= before + 2);
  });

  it("Esc fecha e destrói as webviews (ADR 0002)", async () => {
    await browser.keys("Escape");
    await browser.waitUntil(() => webviewProcessCount() === 0, {
      timeout: 10_000,
      timeoutMsg: "processos WebView2 continuam vivos depois de fechar o plugin",
    });
  });
});
