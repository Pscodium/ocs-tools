import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { $, browser, expect } from "@wdio/globals";
import { APP_DATA, webviewProcessCount } from "../helpers/app.ts";

const NOTE = join(APP_DATA, "notes", "nota.md");

describe("note", () => {
  it("carrega a nota salva e grava sozinha enquanto digita", async () => {
    // A janela já abriu: zera o arquivo e recarrega a página para partir do vazio.
    mkdirSync(dirname(NOTE), { recursive: true });
    writeFileSync(NOTE, "");
    await browser.refresh();
    const text = $('[data-testid="note-text"]');
    await text.waitForEnabled();
    await expect(text).toHaveValue("");
    await text.setValue("comprar café\nligar às 15h");
    await expect($('[data-testid="note-status"]')).toHaveText("Salvo");
    expect(readFileSync(NOTE, "utf8")).toBe("comprar café\nligar às 15h");
  });

  it("pino alterna o sempre por cima", async () => {
    const pin = $('[data-testid="note-pin"]');
    await expect(pin).toHaveElementClass("active");
    await pin.click();
    await expect(pin).not.toHaveElementClass("active");
  });

  it("Esc grava o que faltava e destrói a webview", async () => {
    await $('[data-testid="note-text"]').addValue("!");
    await browser.keys("Escape");
    await browser.waitUntil(() => webviewProcessCount() === 0, { timeout: 10_000 });
    expect(readFileSync(NOTE, "utf8")).toBe("comprar café\nligar às 15h!");
  });
});
