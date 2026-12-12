# Testes

## Camadas
| Camada | Ferramenta | O que cobre | Comando |
|---|---|---|---|
| Unit Rust | `cargo test` | registry, manifest/permissões, settings, lógica pura das ferramentas | `cargo test --manifest-path src-tauri/Cargo.toml` |
| Lint | `clippy`, `fmt`, `svelte-check` | estilo e erros estáticos | ver skill `release` |
| E2E | tauri-driver + WebdriverIO | app real: abrir, usar, fechar, **destruição** | `pnpm e2e` |
| Manual guiado | checklist abaixo | overlays, DPI, multi-monitor, drag nativo, firewall | à mão |

Procedimento de e2e: skill `e2e` (`.claude/skills/e2e/SKILL.md`).

## Setup e2e (Windows)
1. `cargo install tauri-driver --locked`
2. Descobrir a versão do WebView2:
   `reg query "HKLM\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}" /v pv`
3. Baixar o `msedgedriver` da mesma versão e colocar em `e2e/.bin/` ou no PATH.
4. `pnpm -C e2e install`
5. `pnpm e2e`

## Cobertura e2e
| Área | Spec | Abre | Ação principal | Destruição verificada | Status |
|---|---|---|---|---|---|
| smoke (paleta) | `specs/smoke.e2e.ts` | — | — | — | ⏳ etapa 2 |
| ports | `specs/ports.e2e.ts` | — | — | — | ⏳ etapa 3 |
| pick | `specs/pick.e2e.ts` | — | — | — | ⏳ etapa 4 |
| pin | `specs/pin.e2e.ts` | — | — | — | ⏳ etapa 4 |
| share | `specs/share.e2e.ts` | — | — | — | ⏳ etapa 5 |
| ruler | `specs/ruler.e2e.ts` | — | — | — | ⏳ etapa 6 |
| plugins | `specs/plugins.e2e.ts` | — | — | — | ⏳ etapa 7 |
| drop | `specs/drop.e2e.ts` | — | — | — | ⏳ etapa 8 |

## Checklists manuais
Preencher conforme as ferramentas forem criadas. Rodar antes de cada release que mexa na ferramenta.

### Base (todas as releases)
- [ ] Com tudo fechado, `measure-idle.ps1` mostra 1 processo e RAM dentro da meta.
- [ ] Segunda execução do `.exe` abre a paleta da instância existente.
- [ ] Atalho global da paleta funciona após reiniciar o app.

### Updater e autostart — etapa 1
- [x] v0.1.0 instalada detecta v0.1.1 (manual pela tray), mostra changelog, atualiza e reinicia na nova versão — 2026-12-12.
- [x] Download sem 403: `latest.json` usa links públicos `github.com/.../releases/download/...` (bug da v0.1.1, corrigido em `fix-updater-urls.mjs`).
- [ ] Checagem automática ~30 s após iniciar mostra o prompt sem interação.
- [ ] "Iniciar com o Windows": marcar cria `OCS Tools` em `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`; desmarcar remove; estado sobrevive a reinício do app.

### Overlays (pick / ruler / pin) — etapa 4+
- [ ] Monitor com escala 100%, 125% e 150%: coordenadas e lupa corretas.
- [ ] Dois monitores com escalas diferentes; monitor secundário à esquerda (coordenadas negativas).
- [ ] Esc fecha e a captura é liberada (RAM volta ao idle).

### share — etapa 5
- [ ] Prompt do firewall do Windows na primeira execução.
- [ ] Com VPN ativa, escolher a interface certa e baixar no celular.
- [ ] Servidor cai ao fechar e após o timeout.

### drop — etapa 8
- [ ] Arrastar para fora até o Explorer e até o Teams.
