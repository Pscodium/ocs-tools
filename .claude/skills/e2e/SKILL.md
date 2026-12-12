---
name: e2e
description: Escreve, roda e mantém testes end-to-end do ocs-tools (Tauri v2 + tauri-driver + WebdriverIO), salvando os specs no projeto em e2e/specs. Use quando o usuário pedir "e2e", "teste ponta a ponta", "testa no app de verdade", "/e2e", ao terminar uma ferramenta nova, ou antes de um release.
---

# E2E (ocs-tools)

Guia completo e estado da cobertura em `docs/testing.md`. Esta skill é o procedimento.

## Stack
- **tauri-driver** (`cargo install tauri-driver --locked`) como proxy WebDriver.
- **msedgedriver** com a **mesma versão do WebView2** instalado (Windows). Versão do WebView2: `reg query "HKLM\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}" /v pv`. Baixar o driver correspondente e colocar no PATH ou em `e2e/.bin/` (ignorado no git).
- **WebdriverIO + Mocha** em `e2e/` (pacote próprio, devDependencies só ali — não entra no bundle do app).
- macOS não é suportado pelo tauri-driver; e2e roda em Windows (local e CI).

## Estrutura (salvar sempre no projeto)
```
e2e/
├─ package.json          # scripts: "test": "wdio run wdio.conf.ts"
├─ wdio.conf.ts          # sobe tauri-driver no onPrepare, mata no onComplete
├─ helpers/              # app.ts (abrir ferramenta, contar janelas), selectors.ts
└─ specs/
   ├─ smoke.e2e.ts       # app sobe, paleta abre, fecha e é destruída
   └─ <tool>.e2e.ts      # um spec por ferramenta (ports, pick, pin, share, ruler, drop)
```
Script na raiz: `pnpm e2e` → build debug + `pnpm -C e2e test`.

## Requisitos no app (implementar se ainda não existir)
1. **Abrir por argumento:** `ocs-tools.exe --open <palette|tool-id>`. O app sobe sem janela (só tray), e o WebDriver precisa de uma webview; o mesmo caminho serve o single-instance (segunda execução abre a paleta). No `wdio.conf.ts`: `'tauri:options': { application, args: ['--open', 'palette'] }`.
2. **Comandos de inspeção só para teste**, atrás da feature cargo `e2e` (`#[cfg(feature = "e2e")]`), **nunca** no binário de release:
   - `e2e_window_count` → número de janelas/webviews vivas.
   - `e2e_resources` → recursos Rust ativos (servidor share, captura em memória).
   Build de teste: `pnpm tauri build --debug --no-bundle -- --features e2e`.
3. Seletores estáveis via `data-testid` na UI. Nada de seletor por texto/CSS de layout.

## O que todo spec de ferramenta deve cobrir
1. Abrir pela paleta (busca pelo nome → Enter) e pelo `--open <tool>`.
2. Ação principal da ferramenta (ex.: ports lista ≥1 porta; share gera URL com token e QR).
3. Fechar (Esc / botão) e **verificar destruição**: `e2e_window_count` volta ao estado base e `e2e_resources` fica vazio. Isso é o teste do princípio "tudo é lazy" — nunca pular.
4. Casos de erro relevantes com mensagem clara (ex.: matar processo sem permissão).

Overlays (pick, ruler, região do pin) têm partes que o WebDriver não cobre bem (captura de tela, DPI, multi-monitor): automatizar o que der (abrir, Esc fecha, destruição) e manter o **checklist manual** em `docs/testing.md`.

## Passo a passo
1. Ler `docs/testing.md` (cobertura atual) e o código da feature a testar.
2. Garantir os requisitos acima; se faltar, implementar o mínimo.
3. Escrever/atualizar `e2e/specs/<tool>.e2e.ts` usando os helpers. Testes independentes entre si (cada um abre e fecha o que usa).
4. Rodar: `pnpm e2e` (ou `pnpm -C e2e test -- --spec specs/<tool>.e2e.ts` para um só). Se falhar, investigar a causa raiz — não aumentar timeout às cegas nem marcar `.skip` sem avisar.
5. Atualizar a tabela de cobertura e o checklist manual em `docs/testing.md`.
6. Reportar: specs criados/alterados, resultado (passou/falhou com a saída), o que ficou manual.
7. Sugerir commit `test(e2e): cobre <tool> ...` via skill `commit`.

## Regras
- Etapa do roadmap com e2e falhando **não** está concluída.
- Nada de `sleep` fixo: usar `waitUntil` / `waitForDisplayed`.
- E2E não substitui teste unitário de Rust (registry, manifest/permissões, settings): esses ficam em `cargo test`.
