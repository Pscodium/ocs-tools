---
name: plugin-versao
description: Sobe a versão de um plugin oficial do ocs-tools (plugins/<id>/manifest.json) quando o código dele muda, roda o unit test dele e deixa o e2e do plugin pendente. Use SEMPRE que alterar qualquer arquivo em plugins/ocs.plugin.*/ (exceto *.test.mjs), quando o `pnpm e2e:status`/CI acusar "código mudou e a versão continua", ou quando o usuário pedir "bump do plugin", "/plugin-versao".
---

# Versão de plugin oficial (ADR 0018)

A versão do manifest é o gatilho de tudo: o e2e do plugin só roda quando o conteúdo dele muda, e a release só reempacota/assina o zip dele quando a versão muda. Plugin alterado sem bump **falha no CI** (`node scripts/affected.mjs --check`).

## Passos
1. Escolher o nível pelo que mudou no plugin:
   - `patch`: correção, ajuste visual, texto.
   - `minor`: funcionalidade nova, comando novo, permissão nova.
   - `major`: remove comando, muda comportamento esperado, sobe `minAppVersion` por quebra.
2. `node scripts/plugin-bump.mjs <id> <nível>` (aceita nome curto: `case`). Já roda os `*.test.mjs` do plugin.
3. Permissão nova ou `minAppVersion` novo → conferir o manifest (o usuário vê as permissões ao instalar).
4. `pnpm e2e:status` deve listar só `plugin-<nome>` pendente. Rodar com `pnpm e2e` (avisar o usuário antes, skill e2e) ou deixar para o CI.
5. Uma bump por plugin por release: se a versão já subiu desde a última tag (`git diff <tag> -- plugins/<id>/manifest.json`), não subir de novo.
6. CHANGELOG: linha em `## [Não lançado]` → "Plugin <nome> <versão>: o que mudou".

## Nunca
- Mudar código de plugin sem bump (a loja serviria o zip antigo com a mesma versão).
- Editar `e2e/status.json` à mão para "pular" teste.
