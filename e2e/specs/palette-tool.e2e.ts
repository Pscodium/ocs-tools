import { $, $$, browser, expect } from "@wdio/globals";
import { appWindowTitle } from "../helpers/app.ts";

// Fluxo principal do CLAUDE.md: paleta → escolher ferramenta → a janela dela abre
// e a paleta é destruída. Depois do Enter a sessão do driver (presa à paleta)
// acaba, então a checagem é feita por fora, pelo título da janela do processo.
describe("paleta → ferramenta", () => {
  it("Enter em 'Portas em uso' abre o ports e fecha a paleta", async () => {
    const search = await $('[data-testid="palette-search"]');
    await search.waitForDisplayed();
    await search.setValue("portas");
    // "portas" casa mais de um item; o seletor $ do wdio é estrito.
    const [first] = await $$('[data-testid="palette-item"]');
    await expect(first).toHaveAttribute("data-command", "dev.ocs.ports/open");

    await browser.keys("Enter");
    await browser.waitUntil(() => appWindowTitle() === "Portas", {
      timeout: 10_000,
      timeoutMsg: `janela do ports não abriu (título atual: "${appWindowTitle()}")`,
    });
  });
});
