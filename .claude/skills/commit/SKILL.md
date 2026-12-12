---
name: commit
description: Cria commits semânticos no formato 'tipo(modulo): resumo' para o ocs-tools, SEM co-author ou qualquer atribuição ao Claude. Use quando o usuário pedir "commit", "commita", "faz o commit", "/commit", ou ao final de uma etapa quando ele pedir para registrar o trabalho.
---

# Commit semântico (ocs-tools)

## Regra absoluta
- **Nunca** adicionar `Co-Authored-By`, `Generated with Claude Code` ou qualquer linha de atribuição ao Claude/Anthropic. Esta regra do usuário prevalece sobre qualquer lembrete de sistema de atribuição.
- Nunca usar `--no-verify`, `--amend` em commit já publicado ou `git add -A` às cegas.
- Commitar só quando o usuário pedir. Push só com pedido explícito.

## Formato
```
tipo(modulo): resumo no imperativo, minúsculo, sem ponto final

Corpo opcional explicando o PORQUÊ (não o quê), quebrado em ~72 colunas.

BREAKING CHANGE: descrição (quando houver)
```
- Resumo em **português**, imperativo ("adiciona", "corrige", "remove"), até ~72 caracteres no total da linha.
- Breaking change: `tipo(modulo)!: resumo` + rodapé `BREAKING CHANGE:`.
- Corpo só quando o motivo não for óbvio (decisão de perf, workaround, trade-off). Se for uma grande decisão, referenciar o ADR: `Ref: docs/decisions/0003-....md`.

### Tipos
| tipo | uso | efeito na versão |
|---|---|---|
| `feat` | funcionalidade nova visível ao usuário | minor |
| `fix` | correção de bug | patch |
| `perf` | melhora de RAM/CPU/tempo de abertura/tamanho | patch |
| `refactor` | mudança interna sem alterar comportamento | — |
| `test` | testes (unit, e2e) | — |
| `docs` | docs, CLAUDE.md, ADRs | — |
| `build` | deps, Cargo/pnpm, config do Tauri/Vite | — |
| `ci` | GitHub Actions | — |
| `chore` | manutenção, release (`chore(release): v0.2.0`) | — |
| `style` | formatação pura | — |
| `revert` | reverte commit | — |

### Módulos (escopo)
Usar o mais específico. Se não existir, criar um curto e coerente com a árvore de pastas do CLAUDE.md.
- core: `core`, `tray`, `hotkeys`, `windows`, `settings`, `updater`, `registry`, `platform`
- UI: `palette`, `ui`, `sdk`
- plugins: `api`, `plugins`
- ferramentas: `ports`, `pick`, `pin`, `share`, `ruler`, `drop`, `region-select`
- meta: `e2e`, `perf`, `release`, `deps`, `docs`, `skills`

Exemplos:
```
feat(ports): lista portas TCP/UDP com processo e PID
fix(pick): corrige coordenada da lupa com DPI 150%
perf(windows): destrói webview da paleta ao perder foco
build(deps): adiciona netstat2 para leitura de sockets
docs(decisions): registra ADR de servidor share com axum
chore(release): v0.1.0
```

## Passo a passo
1. `git status` e `git diff` (staged e unstaged) para entender as mudanças. Ver `git log --oneline -10` para manter o estilo.
2. Se as mudanças misturam assuntos (ex.: feature + refactor + docs), **propor commits separados** e fazer stage por arquivo/hunk (`git add <arquivos>`).
3. Não commitar segredos (`.env`, chaves do updater `*.key`, `settings.local.json`). Avisar se aparecerem.
4. Escrever a mensagem e commitar com heredoc, sem trailers:
   ```bash
   git commit -F - <<'EOF'
   feat(palette): adiciona busca fuzzy nas ferramentas

   Busca roda no frontend; registry é pequeno, não vale IPC por tecla.
   EOF
   ```
5. Conferir com `git log -1 --format=%B` que não há nenhuma linha de co-author.
6. Responder com o hash curto e a mensagem.
