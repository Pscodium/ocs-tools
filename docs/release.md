# Release

Checklist executável: skill `release` (`.claude/skills/release/SKILL.md`). Aqui ficam o pipeline e as configurações.

## Convenções
- Nome da release: **OCS Tools vX.Y.Z**. Tag: `vX.Y.Z` (anotada).
- Semver guiado pelos commits (`tipo(modulo): resumo`, skill `commit`). Enquanto `0.x`, breaking change sobe o minor.
- `CHANGELOG.md` no formato Keep a Changelog, em português, escrito para o usuário final. **A seção da versão vira o corpo da release e as notas do prompt de atualização dentro do app.**
- Versão sincronizada em `package.json`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json` via `node .claude/skills/release/scripts/bump-version.mjs X.Y.Z`.

## Workflows
| Arquivo | Gatilho | O que faz |
|---|---|---|
| `.github/workflows/ci.yml` | push em `master`, PR | `pnpm check`, `pnpm build`, fmt, clippy, `cargo test` |
| `.github/workflows/release.yml` | push de tag `v*` | valida tag = versões dos manifests, extrai notas do CHANGELOG, roda testes, `tauri-action` gera instalador NSIS assinado + `.sig` + `latest.json` e cria a release **draft** |

Detalhes do `release.yml`:
- Notas: `node scripts/changelog-section.mjs vX.Y.Z` (falha se a seção não existir ou estiver vazia).
- `createUpdaterArtifacts` vem de `src-tauri/tauri.release.conf.json` (passado com `--config`), então o `pnpm tauri build` local não precisa da chave privada.
- Release draft sai do `tauri-action` com URLs da API (`api.github.com/.../assets/<id>`) no `latest.json`. Elas caem no rate limit de 60 req/h por IP sem autenticação e o updater recebe **403** (aconteceu na v0.1.1). O passo `scripts/fix-updater-urls.mjs` troca pelas URLs públicas `github.com/.../releases/download/...`, que valem depois de publicar. Para corrigir uma release manualmente: `node scripts/fix-updater-urls.mjs vX.Y.Z`.
- A release sai como draft. O endpoint `releases/latest/download/latest.json` só enxerga releases **publicadas**, então os usuários só recebem a atualização depois de publicar (`gh release edit vX.Y.Z --draft=false`).

## Updater
- Endpoint: `https://github.com/Pscodium/ocs-tools/releases/latest/download/latest.json`.
- Chave pública em `src-tauri/tauri.conf.json` → `plugins.updater.pubkey`.
- **Chave privada e senha só em GitHub Secrets** (`TAURI_SIGNING_PRIVATE_KEY`, `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`). Nunca no repo; `*.key` está no `.gitignore`. Guardar backup da chave fora da máquina: perdê-la impede atualizar quem já instalou.
- App checa uma vez ~30 s após iniciar e pelo menu da tray ("Procurar atualizações"). Prompt em diálogo nativo com changelog → baixa → instalador NSIS em modo passivo → app reinicia (ADR 0005).

### Gerar e cadastrar a chave (uma vez, feito pelo dono do repo)
```powershell
pnpm tauri signer generate -w "$env:USERPROFILE\.tauri\ocs-tools.key"
Get-Content -Raw "$env:USERPROFILE\.tauri\ocs-tools.key" | gh secret set TAURI_SIGNING_PRIVATE_KEY
gh secret set TAURI_SIGNING_PRIVATE_KEY_PASSWORD   # pede a senha interativamente
```
Depois colar o conteúdo de `ocs-tools.key.pub` em `plugins.updater.pubkey`.

## Teste de ponta a ponta do updater (etapa 1)
1. Lançar v0.1.0, publicar e instalar pelo instalador.
2. Lançar v0.1.1 e publicar.
3. Abrir a v0.1.0 → "Procurar atualizações" (ou esperar 30 s) → prompt → atualiza → app reinicia na v0.1.1 (conferir no item de versão da tray).
