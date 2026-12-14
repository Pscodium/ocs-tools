# Testes

## Camadas
| Camada | Ferramenta | O que cobre | Comando |
|---|---|---|---|
| Unit Rust | `cargo test` | registry, manifest/permissões, settings, lógica pura das ferramentas | `cargo test --manifest-path src-tauri/Cargo.toml` |
| Lint | `clippy`, `fmt`, `svelte-check` | estilo e erros estáticos | ver skill `release` |
| E2E | tauri-driver + WebdriverIO | app real: abrir, usar, fechar, **destruição** | `pnpm e2e` |
| Manual guiado | checklist abaixo | overlays, DPI, multi-monitor, drag nativo, firewall | à mão |

Procedimento de e2e: skill `e2e` (`.claude/skills/e2e/SKILL.md`).

## Seletivo (ADR 0018)
| Comando | Faz |
|---|---|
| `pnpm e2e:status` | lista specs pendentes (hash ≠ `e2e/status.json`) e falha se plugin mudou sem bump |
| `pnpm e2e` | build isolada + só as pendentes; ponteiro por último com contagem; grava as verdes |
| `pnpm e2e:all` | todas |
| `node scripts/affected.mjs --pull-ci` | importa as specs que o job `e2e` do CI validou |
| `node scripts/plugin-bump.mjs <id> [patch\|minor\|major]` | bump de plugin oficial + unit dele |

Dono de cada caminho: `e2e/impact.json`. Arquivo em `roots` sem dono = global (todas as specs).

## Setup e2e (Windows)
1. `cargo install tauri-driver --locked`
2. `pnpm -C e2e install`
3. `pnpm e2e` → gera a build isolada de debug (`tauri.isolated.conf.json`: identifier e binário próprios, roda ao lado do app instalado) e roda os specs. O `e2e/scripts/setup-driver.mjs` baixa sozinho o `msedgedriver` da mesma versão do WebView2 para `e2e/.bin/`.

Cuidados aprendidos:
- `pnpm -C e2e setup` roda o comando **embutido** do pnpm (mexe em PNPM_HOME/PATH). O script do driver se chama `driver`: `pnpm -C e2e run driver`.
- O msedgedriver prefixa `--` em args soltos (`palette` vira `--palette`). Por isso o app aceita `--open=palette`.
- Depois do Esc a webview some e a sessão do driver acaba: o teste de destruição é sempre o último do spec. A destruição é conferida contando processos `msedgewebview2.exe` filhos do app (`helpers/app.ts`).
- Unit tests do frontend: `pnpm test:ui` (`node --test`, sem dependências).
- Specs que usam ponteiro (palette, ruler, drop) falham se o mouse real se mexer durante a rodada: não usar o PC enquanto o e2e roda e repetir antes de investigar.

## Cobertura e2e
| Área | Spec | Abre | Ação principal | Destruição verificada | Status |
|---|---|---|---|---|---|
| paleta | `specs/palette.e2e.ts` | ✅ `--open=palette` | ✅ lista, busca fuzzy, setas, vazio | ✅ 0 processos WebView2 após Esc | ✅ 5/5 (2026-12-12) |
| paleta → ferramenta | `specs/palette-tool.e2e.ts` | ✅ `--open=palette` | ✅ "portas" + Enter abre a janela "Portas" | ✅ paleta fecha (título do processo) | ✅ 1/1 (2026-12-12) |
| ports | `specs/ports.e2e.ts` | ✅ `--open=dev.ocs.ports` | ✅ lista, acha listener de teste com PID, kill com confirmação, PID 4 recusado | ✅ 0 processos WebView2 após Esc | ✅ 5/5 (2026-12-12) |
| pick | `specs/pick.e2e.ts` | ✅ `--open=dev.ocs.pick` | ✅ frame desenhado, lupa com a cor sob o cursor, Tab cicla HEX/RGB/HSL, clique copia (confere o clipboard) | ✅ | ✅ |
| pin | `specs/pin.e2e.ts` | ✅ `--open=dev.ocs.pin` | ✅ arrastar cria o pin e fecha o overlay | ✅ | ✅ |
| share | `specs/share.e2e.ts` | ✅ `--open=dev.ocs.share` | ✅ adiciona (comando só do build `e2e`), URL/QR, baixa pela LAN com nome UTF-8, 404 com token errado, parar derruba | ✅ (e servidor cai) | ✅ |
| ruler | `specs/ruler.e2e.ts` | ✅ `--open=dev.ocs.ruler` | ✅ mede linha, setas ajustam, Tab caixa, Shift trava o eixo, Enter copia (confere o clipboard) | ✅ | ✅ |
| plugins | `specs/plugins.e2e.ts` | ✅ `--open=dev.ocs.plugins` | ✅ remove, instala pasta (comando só do build `e2e`) com permissões traduzidas, recusa caminho inválido | ✅ | ✅ |
| plugin uuid | `specs/plugin-uuid.e2e.ts` | ✅ `--open=dev.exemplo.uuid` (instalado no `beforeSession`) | ✅ origem `plugin.localhost`, gera e copia, `shell_open` sem permissão recusado, `ports_list` bloqueado, no-view por `--open=id/generate` | ✅ | ✅ |
| drop | `specs/drop.e2e.ts` | ✅ `--open=dev.ocs.drop` | ✅ adiciona (comando só do build `e2e`) sem repetir nem aceitar inexistente, drag-out sem botão é cancelado sem travar, remove, limpa | ✅ | ✅ |
| boas-vindas + tema | `specs/welcome.e2e.ts` | ✅ `--open=welcome` (settings com `theme: "light"`, `onboarded: false` no `beforeSession`, restaurado depois) | ✅ dica com o atalho (ou com a tray, se o app instalado ocupa o atalho), grava `onboarded`, `prefers-color-scheme` e `--bg` claros com o Windows escuro | — | ✅ |
| env | `specs/env.e2e.ts` | ✅ `--open=dev.ocs.env` | ✅ lista usuário e sistema (windir expandido), busca, filtro por escopo, PATH em linhas, copia item | ✅ | CI |
| plugin jwt | `specs/plugin-jwt.e2e.ts` | ✅ `--open=ocs.plugin.jwt/open` (Bearer no clipboard) | ✅ decodifica, válido/expirado, erro claro, copia payload | ✅ | CI |
| plugin diff | `specs/plugin-diff.e2e.ts` | ✅ `--open=ocs.plugin.diff/open` | ✅ lado a lado, palavras marcadas, ignorar caixa, copia diff unificado | ✅ | CI |
| plugin textshare | `specs/plugin-textshare.e2e.ts` | ✅ `--open=ocs.plugin.textshare/open` (link no clipboard) | ✅ QR pela Core API `qr.svg`, recusa > 2953 bytes, QR de Wi-Fi | ✅ | CI |

## Checklists manuais
Preencher conforme as ferramentas forem criadas. Rodar antes de cada release que mexa na ferramenta.

### Base (todas as releases)
- [ ] Com tudo fechado, `measure-idle.ps1` mostra 1 processo e RAM dentro da meta.
- [ ] Segunda execução do `.exe` abre a paleta da instância existente.
- [ ] Atalho global da paleta funciona após reiniciar o app.

### Updater e autostart — etapa 1
- [x] v0.1.0 instalada detecta v0.1.1 (manual pela tray), mostra changelog, atualiza e reinicia na nova versão — 2026-12-12.
- [x] Download sem 403: `latest.json` usa links públicos `github.com/.../releases/download/...` (bug da v0.1.1, corrigido em `fix-updater-urls.mjs`).
- [x] Checagem automática ~30 s após iniciar mostra o prompt sem interação (v0.1.1 → v0.2.0, 2026-12-12).
- [ ] "Iniciar com o Windows": marcar cria `OCS Tools` em `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`; desmarcar remove; estado sobrevive a reinício do app.

### Paleta — etapa 2
- [x] `Ctrl+Alt+Space` abre a paleta; apertar de novo fecha.
- [x] Clicar fora fecha a paleta (perde o foco).
- [x] Menu da tray mostra "Abrir paleta  Ctrl+Alt+Space".
- [x] Enter em "Abrir arquivo de configurações" abre o Explorer com o `settings.json` selecionado.
- [x] Atualizar da v0.1.x migra `"paletteHotkey": "Alt+Space"` para `Ctrl+Alt+Space` (`schema: 1`) — v0.2.0, 2026-12-12.

### ports — etapa 3
- [ ] Paleta → "Portas em uso" abre a janela; Esc fecha.
- [ ] Matar processo de outro usuário / serviço (ex.: porta de um serviço do Windows) mostra a mensagem de acesso negado, sem pedir admin.
- [ ] Alternar para outra janela e voltar atualiza a lista.

### Overlays (pick / ruler / pin) — etapa 4+
- [ ] Monitor com escala 100%, 125% e 150%: coordenadas e lupa corretas.
- [ ] Dois monitores com escalas diferentes; monitor secundário à esquerda (coordenadas negativas). O overlay abre no monitor do cursor (ADR 0009).
- [ ] Esc fecha e a captura é liberada (RAM volta ao idle).
- [ ] Abrir pela paleta: a paleta **não** aparece congelada no frame.
- [ ] Atalhos globais `Ctrl+Alt+C` (pick) e `Ctrl+Alt+P` (pin) abrem o overlay; `settings.hotkeys` troca ou desliga (`""`).

### pick — etapa 4
- [ ] Cor copiada bate com a do pixel (comparar com um app de referência), inclusive em 125%/150%.
- [ ] Setas movem 1 px (Shift: 10); Enter copia; botão direito cancela.
- [ ] Histórico: as 10 últimas cores aparecem no canto e clicar numa copia no formato atual. Persiste entre aberturas.

### pin — etapa 4
- [ ] O pin nasce exatamente sobre a área escolhida, nítido (1:1 em pixels físicos).
- [ ] Arrastar move; roda = zoom; Ctrl+roda = opacidade; `0` volta a 100%; Esc fecha.
- [ ] Vários pins ao mesmo tempo; fechar um não afeta os outros. Fechar o último volta ao idle.

### ruler — etapa 6
- [ ] Medida bate com a real em 100%, 125% e 150% (ex.: medir um botão de tamanho conhecido no DevTools).
- [ ] Shift durante o arraste trava horizontal/vertical; botão direito sai.
- [ ] `Ctrl+Alt+R` abre a régua; com a paleta aberta ela não aparece no frame.

### share — etapa 5
- [ ] Prompt do firewall do Windows na primeira execução (permitir em redes privadas).
- [ ] Arrastar arquivos do Explorer para a janela; "Escolher arquivos" abre o seletor nativo.
- [ ] Ler o QR com o celular na mesma rede e baixar (nome com acento preservado).
- [ ] Com VPN ativa, a interface da LAN vem primeiro; trocar no seletor muda URL e QR.
- [ ] Servidor cai ao fechar, ao remover o último arquivo e após o timeout (`shareTimeoutMinutes` em settings; "renovar" reinicia a contagem).

### Atalhos na paleta
- [ ] Botão direito num comando com janela/overlay abre o editor; a combinação pressionada aparece (inclusive uma já usada, como Ctrl+Alt+C: os globais ficam suspensos durante a edição).
- [ ] Salvar funciona na hora, sem reiniciar; conflito com outro comando ou com a paleta mostra erro.

### plugins — etapa 7
- [ ] Instalar `.zip` (raiz e pasta única); diálogo nativo lista as permissões; Cancelar não instala.
- [ ] Reinstalar o mesmo id substitui; remover some da paleta e apaga o storage.
- [ ] Atalho de comando no-view de plugin funciona e é editável na paleta.
- [ ] Plugin overlay (com `screen:capture`) abre no monitor do cursor e fecha sem sobrar processo.

### drop — etapa 8
- [x] Arrastar do Explorer para dentro (arquivos e pasta) — 2026-12-13.
- [x] Arrastar para fora até o Explorer (copia), Teams e navegador; vários selecionados; "arrastar todos" — 2026-12-13.
- [x] Soltar na própria prateleira não duplica — 2026-12-13.

### Tema e boas-vindas — etapa 9
- [x] Tray → Tema → Claro/Escuro troca na hora as janelas abertas (moldura e conteúdo); "Seguir o Windows" volta a acompanhar o sistema — 2026-12-13.
- [x] Com o Windows no modo claro, a paleta abre sem piscar escuro — 2026-12-13.
- [ ] Instalação nova (sem `settings.json`): a paleta abre sozinha uma vez com a dica; na segunda execução, não.
- [ ] Atualizar de uma versão anterior **não** mostra a dica.
