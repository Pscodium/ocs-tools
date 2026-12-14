---
name: release
description: Lança uma release do ocs-tools com nome "OCS Tools vX.Y.Z" — calcula a versão semver pelos commits, sincroniza versões, atualiza CHANGELOG.md, roda todos os testes (unit, lint, e2e), faz a build completa, mede perf, cria commit e tag v* que dispara o CI de release. Use quando o usuário pedir "release", "lança versão", "publica", "/release".
---

# Release "OCS Tools vX.Y.Z"

Processo detalhado, CI e segredos em `docs/release.md`. Esta skill é o checklist executável. **Parar e reportar no primeiro passo que falhar.**

## 0. Pré-condições
- Branch `master`, árvore limpa (`git status`), sincronizada com `origin` (`git fetch && git status -sb`).
- Existe `.github/workflows/release.yml`. Se não existir, a etapa 1 do roadmap não foi feita: avisar e oferecer criá-la com base em `docs/release.md` antes de continuar.

## 1. Calcular a versão
1. Última tag: `git describe --tags --abbrev=0` (sem tag → primeira release, partir de `0.0.0`).
2. Commits desde ela: `git log <tag>..HEAD --format='%s%n%b'`.
3. Regra semver (Conventional Commits):
   - `BREAKING CHANGE` ou `tipo!:` → **major** (enquanto `0.x`: vira **minor**).
   - algum `feat` → **minor**.
   - só `fix` / `perf` → **patch**.
   - só `docs/test/ci/chore/refactor/build` → perguntar se vale release (normalmente não).
4. Mostrar ao usuário: versão atual → nova, e o porquê. Se ele pediu uma versão explícita, usar a dele.

## 2. Sincronizar versão
```bash
node .claude/skills/release/scripts/bump-version.mjs X.Y.Z
```
Atualiza `package.json`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json` (e `ui/sdk/package.json` se existir) e roda `cargo update -p ocs-tools --offline` para o `Cargo.lock`. Conferir o diff.

## 3. CHANGELOG.md
Formato Keep a Changelog, em português. Mover o conteúdo de `## [Não lançado]` para `## [X.Y.Z] — AAAA-MM-DD` e completar a partir dos commits:
| commit | seção |
|---|---|
| `feat` | ### Adicionado |
| `fix` | ### Corrigido |
| `perf` | ### Desempenho |
| `refactor`/`build` visível ao usuário | ### Alterado |
| remoções | ### Removido |
| breaking | ### ⚠️ Quebra de compatibilidade (no topo) |
Escrever para o **usuário final** (o que muda para ele), não copiar mensagens de commit cruas. Ignorar `docs/test/ci/chore` internos. Atualizar os links de comparação no rodapé. Deixar um `## [Não lançado]` vazio no topo.

## 4. Testes (todos obrigatórios)
```bash
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml
pnpm check            # svelte-check / tsc
pnpm build            # frontend
node scripts/affected.mjs --check   # plugin mudou sem bump?
node scripts/affected.mjs --pull-ci # importa o que o CI já validou
pnpm e2e              # só specs pendentes (ADR 0018); avisar o usuário antes
```
Specs que o e2e marcou verdes vão para `e2e/status.json` e entram no commit da release.
Qualquer falha → parar, mostrar a saída, não seguir.

## 5. Build completa local
```bash
pnpm tauri build
```
- Conferir artefatos em `src-tauri/target/release/bundle/` (NSIS `.exe` e/ou `.msi`).
- **Tamanho do instalador < 10 MB** (princípio 4). Acima disso: avisar antes de seguir.
- O build local não gera artefatos do updater (isso vem de `tauri.release.conf.json`, só no CI), então não precisa da chave privada. Qualquer erro bloqueia.
- Conferir também `node scripts/changelog-section.mjs X.Y.Z` (o CI falha se a seção estiver vazia).

## 6. Medição de perf
Rodar o binário de release, fechar tudo, esperar ~10 s e:
```powershell
pwsh scripts/measure-idle.ps1 -Seconds 30
```
Adicionar a linha impressa na tabela de `docs/perf.md`. RAM idle > 25 MB ou CPU idle > ~0% → avisar o usuário antes de lançar (regressão de princípio inegociável).

## 7. Commit e tag
- Marcar a etapa no roadmap do `CLAUDE.md` com ✅ se a release fecha uma etapa.
- Commit (skill `commit`, **sem co-author**): `chore(release): vX.Y.Z` com `package.json`, `Cargo.toml`, `Cargo.lock`, `tauri.conf.json`, `CHANGELOG.md`, `docs/perf.md`, `CLAUDE.md`, `e2e/status.json`.
- Tag anotada: `git tag -a vX.Y.Z -m "OCS Tools vX.Y.Z"`.

## 8. Publicar (ação externa — confirmar antes)
Perguntar explicitamente: **"Fazer push do commit e da tag vX.Y.Z para o origin? Isso dispara o CI e publica a release."**
Com o ok:
```bash
git push origin master && git push origin vX.Y.Z
gh run watch $(gh run list --workflow release.yml --limit 1 --json databaseId -q '.[0].databaseId')
```
Depois do CI verde:
- Conferir que as URLs do `latest.json` são `https://github.com/.../releases/download/...` e **não** `api.github.com` (rate limit → 403 no updater). Se não forem: `node scripts/fix-updater-urls.mjs vX.Y.Z`.
- `gh release view vX.Y.Z` → título deve ser **OCS Tools vX.Y.Z**, corpo = seção do CHANGELOG (o CI extrai com `scripts/changelog-section.mjs`), assets: instalador, `.sig` e `latest.json`.
- A release sai como **draft** pelo CI; publicar (`gh release edit vX.Y.Z --draft=false`) só após confirmação do usuário. Só depois de publicada o updater dos usuários enxerga a versão.

## 9. Relatório final
Versão, link da release, tamanho do instalador, RAM/CPU idle medidos, resultado dos testes.

## Nunca
- Commitar chaves do updater (`*.key`) ou colocar a senha em arquivo.
- Pular testes ou e2e "porque é só um patch". (Pular spec **sem pendência** pelo hash não é pular: é o ADR 0018.)
- Reescrever/forçar tag já publicada; corrigir com nova versão patch.
