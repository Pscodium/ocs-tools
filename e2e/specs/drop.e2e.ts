import { mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { $, $$, browser, expect } from "@wdio/globals";
import { webviewProcessCount } from "../helpers/app.ts";

const dir = mkdtempSync(join(tmpdir(), "ocs-drop-e2e-"));
const fileA = join(dir, "a.txt");
const fileB = join(dir, "b.txt");
writeFileSync(fileA, "a");
writeFileSync(fileB, "bb");

/** Invoca um comando e devolve "ok" ou a mensagem de erro. */
function call(cmd: string, args: Record<string, unknown>) {
  return browser.execute(
    (c, a) =>
      (window as any).__TAURI_INTERNALS__.invoke(c, a).then(
        () => "ok",
        (e: unknown) => String(e),
      ),
    cmd,
    args,
  );
}

/** O drag-drop do SO não é automatizável: o build de e2e expõe `drop_add_paths`. */
const addPaths = (paths: string[]) => call("drop_add_paths", { paths });
const items = () => $$('[data-testid="drop-item"]');

describe("drop", () => {
  it("abre vazia", async () => {
    await $('[data-testid="drop-empty"]').waitForDisplayed();
  });

  it("adiciona sem repetir e ignora caminho inexistente", async () => {
    await addPaths([fileA, fileB, fileA, join(dir, "nao-existe.txt")]);
    await browser.waitUntil(async () => (await items().length) === 2);
    await addPaths([fileB, dir]); // pasta entra; repetido não
    await browser.waitUntil(async () => (await items().length) === 3);
    await expect(items()[0]).toHaveText(expect.stringContaining("a.txt"));
  });

  it("drag-out sem botão pressionado é cancelado e não trava o app", async () => {
    expect(await call("drop_drag_out", { indices: [0] })).toBe("ok");
    expect(await call("drop_drag_out", { indices: [9] })).toContain("inexistente");
    await expect(items()).toBeElementsArrayOfSize(3);
  });

  it("remove item e limpa", async () => {
    await items()[0].moveTo();
    await items()[0].$('[data-testid="drop-remove"]').click();
    await browser.waitUntil(async () => (await items().length) === 2);
    await $('[data-testid="drop-clear"]').click();
    await $('[data-testid="drop-empty"]').waitForDisplayed();
  });

  it("Esc fecha e destrói a webview (ADR 0002)", async () => {
    await addPaths([fileA]);
    await browser.keys("Escape");
    await browser.waitUntil(() => webviewProcessCount() === 0, {
      timeout: 10_000,
      timeoutMsg: "processos WebView2 continuam vivos depois de fechar o drop",
    });
  });
});
