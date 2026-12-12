import { spawn, type ChildProcess } from "node:child_process";
import { createInterface } from "node:readline";
import { $, $$, browser, expect } from "@wdio/globals";
import { webviewProcessCount } from "../helpers/app.ts";

/** Processo descartável escutando numa porta TCP livre. */
function startListener(): Promise<{ child: ChildProcess; port: number }> {
  const child = spawn(process.execPath, [
    "-e",
    "const s=require('net').createServer().listen(0,'127.0.0.1',()=>console.log(s.address().port))",
  ]);
  return new Promise((ok, fail) => {
    createInterface({ input: child.stdout! }).once("line", (line) => ok({ child, port: Number(line) }));
    child.once("error", fail);
  });
}

const filter = () => $('[data-testid="ports-filter"]');
const rowFor = (port: number) => $(`[data-testid="ports-row"][data-port="${port}"]`);

describe("ports", () => {
  let listener: { child: ChildProcess; port: number };

  before(async () => {
    listener = await startListener();
  });

  after(() => {
    listener.child.kill();
  });

  it("abre e lista portas em uso", async () => {
    await filter().waitForDisplayed();
    await browser.waitUntil(async () => (await $$('[data-testid="ports-row"]')).length > 0, {
      timeoutMsg: "nenhuma porta listada",
    });
  });

  it("acha o processo de teste pela porta, com o PID certo", async () => {
    await $('[data-testid="ports-refresh"]').click();
    await filter().setValue(String(listener.port));
    const row = await rowFor(listener.port);
    await row.waitForDisplayed();
    await expect(row).toHaveAttribute("data-pid", String(listener.child.pid));
    await expect(row).toHaveText(expect.stringContaining("node"));
  });

  it("encerra o processo depois da confirmação", async () => {
    const exited = new Promise((ok) => listener.child.once("exit", ok));
    const kill = await rowFor(listener.port).$('[data-testid="ports-kill"]');
    await kill.click();
    await expect(kill).toHaveText("Confirmar?");
    await kill.click();

    await expect($('[data-testid="ports-message"]')).toHaveText(expect.stringContaining("encerrado"));
    await exited;
    await rowFor(listener.port).waitForExist({ reverse: true });
  });

  it("recusa encerrar processo do sistema com mensagem clara", async function () {
    await filter().setValue("4");
    const systemRows = await $$('[data-testid="ports-row"][data-pid="4"]');
    if (systemRows.length === 0) this.skip(); // nenhuma porta do System nesta máquina
    const kill = await systemRows[0].$('[data-testid="ports-kill"]');
    await kill.click();
    await kill.click();
    await expect($('[data-testid="ports-message"]')).toHaveText(expect.stringContaining("é do sistema"));
  });

  it("Esc fecha e destrói a webview (ADR 0002)", async () => {
    expect(webviewProcessCount()).toBeGreaterThan(0);
    await browser.keys("Escape");
    await browser.waitUntil(() => webviewProcessCount() === 0, {
      timeout: 10_000,
      timeoutMsg: "processos WebView2 continuam vivos depois de fechar o ports",
    });
  });
});
