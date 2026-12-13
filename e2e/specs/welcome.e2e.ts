import { $, browser, expect } from "@wdio/globals";
import { readSettings } from "../helpers/app.ts";

// wdio.conf.ts sobe este spec com `theme: "light"` e `onboarded: false`.
describe("boas-vindas e tema", () => {
  it("a paleta mostra a dica com o atalho atual", async () => {
    const tip = $('[data-testid="palette-welcome"]');
    await tip.waitForDisplayed();
    await expect(tip).toHaveText(expect.stringContaining("bandeja"));
    // Com o app instalado rodando, o atalho já está em uso: a dica cai para a tray.
    const kbd = tip.$("kbd");
    if (await kbd.isExisting()) await expect(kbd).toHaveText("Ctrl+Alt+Space");
    else await expect(tip).toHaveText(expect.stringContaining("Clique no ícone"));
  });

  it("marca o onboarding como visto no settings.json", () => {
    expect(readSettings().onboarded).toBe(true);
  });

  it("tema claro forçado vale para a moldura e para o CSS", async () => {
    const scheme = await browser.execute(() => matchMedia("(prefers-color-scheme: light)").matches);
    expect(scheme).toBe(true);
    const bg = await browser.execute(() => getComputedStyle(document.body).backgroundColor);
    expect(bg).toBe("rgb(247, 247, 248)");
  });

  it("digitar esconde a dica", async () => {
    await $('[data-testid="palette-search"]').setValue("port");
    await expect($('[data-testid="palette-welcome"]')).not.toBeExisting();
  });
});
