# docs/ — memória e guias do ocs-tools

O `CLAUDE.md` na raiz é a fonte da verdade sobre **o que** o projeto é e seus princípios. Esta pasta guarda o **como** e o **porquê** acumulados ao longo do desenvolvimento.

| Arquivo | Para quê | Quando atualizar |
|---|---|---|
| [decisions/](decisions/README.md) | ADRs: grandes decisões e seus trade-offs | Ao fechar uma decisão relevante (skill `decision`) |
| [perf.md](perf.md) | Medições de RAM/CPU idle, tempo de abertura, tamanho | Fim de toda etapa e toda release |
| [testing.md](testing.md) | Estratégia de testes, cobertura e2e, checklists manuais | Ao criar/alterar testes (skill `e2e`) |
| [release.md](release.md) | Processo de release, CI, updater, segredos | Ao mudar pipeline (skill `release`) |
| [plugins.md](plugins.md) | Guia de criação de plugins + Core API (`@ocs/sdk`) | Ao mudar manifest, SDK ou permissões |

## Skills do projeto (`.claude/skills/`)

| Skill | Uso |
|---|---|
| `commit` | Commit semântico `tipo(modulo): resumo`, sem co-author |
| `decision` | Registra ADR em `docs/decisions/` |
| `e2e` | Escreve e roda testes e2e (tauri-driver + WebdriverIO) |
| `release` | Release "OCS Tools vX.Y.Z": versão, changelog, testes, build, tag |

## Scripts
- `scripts/measure-idle.ps1` — mede RAM/CPU do processo + filhos WebView2 e imprime a linha para `perf.md`.
