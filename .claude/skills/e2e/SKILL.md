---
name: e2e
description: Escreve, roda e mantém testes end-to-end do ocs-tools (Tauri v2 + tauri-driver + WebdriverIO), salvando os specs no projeto em e2e/specs. Use quando o usuário pedir "e2e", "teste ponta a ponta", "testa no app de verdade", "/e2e", ao terminar uma ferramenta nova, ou antes de um release.
---

# E2E (ocs-tools)

Guia completo e estado da cobertura em `docs/testing.md`. Esta skill é o procedimento.

## Stack
- **tauri-driver** (`cargo install tauri-driver --locked`) como proxy WebDriver.
- **msedgedriver** com a **mesma versão do WebView2** instalado. `e2e/scripts/setup-driver.mjs` lê a versão no registro e baixa para `e2e/.bin/` (ignorado no git); roda sozinho antes dos testes. Manual: `pnpm -C e2e run driver` (**nunca** `pnpm -C e2e setup`: é um comando embutido do pnpm que mexe no PATH).
- **WebdriverIO + Mocha** em `e2e/` (pacote próprio, devDependencies só ali — não entra no bundle do app).
- macOS não é suportado pelo tauri-driver; e2e roda em Windows (local e CI).

## Estrutura (salvar sempre no projeto)
```
e2e/
├─ package.json          # "test": baixa driver + wdio run wdio.conf.ts
├─ wdio.conf.ts          # sobe tauri-driver no beforeSession, mata app+driver no afterSession
├─ scripts/setup-driver.mjs
├─ helpers/app.ts        # APP_PATH, webviewProcessCount(), killApp()
└─ specs/
   ├─ palette.e2e.ts     # lista, busca, setas, vazio, Esc destrói
   └─ <tool>.e2e.ts      # um spec por ferramenta (ports, pick, pin, share, ruler, drop)
```
Script na raiz: `pnpm e2e` → `pnpm build:isolated` (debug, `tauri.isolated.conf.json`: identifier `dev.ocs.tools.isolated`, binário `ocs-tools-isolated.exe`, roda ao lado do app instalado e com settings próprias) + `pnpm -C e2e test`.

## Requisitos no app (implementar se ainda não existir)
1. **Abrir por argumento:** `--open=<palette|tool-id>` (forma com `=`: o msedgedriver prefixa `--` em args soltos). O app sobe sem janela (só tray) e o WebDriver precisa de uma webview. No `wdio.conf.ts`, o alvo vem de `OPEN_BY_SPEC` (nome do spec → `palette` ou id da ferramenta) e vai em `tauri:options.args` no `beforeSession`. Spec novo de ferramenta = nova entrada ali.
2. **Destruição verificada por fora**: `webviewProcessCount()` conta processos `msedgewebview2.exe` filhos do app (0 = nenhuma webview viva). Depois que a última janela fecha a sessão do driver acaba, então o teste de destruição é sempre o **último** do spec. Para recursos Rust (servidor do share, captura), se precisar inspecionar por dentro, criar comandos só de teste atrás de uma feature cargo `e2e`, **nunca** no binário de release.
3. Seletores estáveis via `data-testid` na UI. Nada de seletor por texto/CSS de layout.

## O que todo spec de ferramenta deve cobrir
1. Abrir pela paleta (busca pelo nome → Enter) e pelo `--open <tool>`.
2. Ação principal da ferramenta (ex.: ports lista ≥1 porta; share gera URL com token e QR).
3. Fechar (Esc / botão) e **verificar destruição**: `webviewProcessCount()` volta a 0 (e recursos Rust liberados, quando houver). Isso é o teste do princípio "tudo é lazy" — nunca pular.
4. Casos de erro relevantes com mensagem clara (ex.: matar processo sem permissão).

Overlays (pick, ruler, região do pin) têm partes que o WebDriver não cobre bem (captura de tela, DPI, multi-monitor): automatizar o que der (abrir, Esc fecha, destruição) e manter o **checklist manual** em `docs/testing.md`.

## Seletivo (ADR 0018)
- `pnpm e2e:status`: quais specs estão pendentes e por quê. `pnpm e2e` roda **só** as pendentes (sem pendente, nem builda); `pnpm e2e:all` roda tudo.
- Specs verdes ficam em `e2e/status.json` (commitar junto). Spec nova = entrada em `e2e/impact.json`.
- **Antes de rodar local, avisar o usuário** (ele usa o PC): quais specs, quantas são de ponteiro, e esperar ok. Alternativa: deixar o job `e2e` do CI rodar e depois `node scripts/affected.mjs --pull-ci`.

## Passo a passo
1. Ler `docs/testing.md` (cobertura atual) e o código da feature a testar.
2. Garantir os requisitos acima; se faltar, implementar o mínimo.
3. Escrever/atualizar `e2e/specs/<tool>.e2e.ts` usando os helpers. Testes independentes entre si (cada um abre e fecha o que usa).
4. Rodar: `pnpm e2e` (só pendentes) ou `node scripts/affected.mjs --run --only <spec>`. Se falhar, investigar a causa raiz — não aumentar timeout às cegas nem marcar `.skip` sem avisar.
5. Atualizar a tabela de cobertura e o checklist manual em `docs/testing.md`.
6. Reportar: specs criados/alterados, resultado (passou/falhou com a saída), o que ficou manual.
7. Sugerir commit `test(e2e): cobre <tool> ...` via skill `commit`.

## Regras
- Etapa do roadmap com e2e falhando **não** está concluída.
- Nada de `sleep` fixo: usar `waitUntil` / `waitForDisplayed`.
- WebdriverIO v10: `$()` é estrito (falha se casar mais de um elemento) → `const [first] = await $$(...)`; contar com `(await $$(...)).length`; não existe `executeAsync`.
- Quando a sessão do driver morre (a janela dela fechou, ex.: paleta → ferramenta), checar por fora: `appWindowTitle()`, `webviewProcessCount()`.
- E2E não substitui teste unitário de Rust (registry, manifest/permissões, settings): esses ficam em `cargo test`.
