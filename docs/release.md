# Release

Checklist executável: skill `release` (`.claude/skills/release/SKILL.md`). Aqui ficam o pipeline e as configurações.

## Convenções
- Nome da release: **OCS Tools vX.Y.Z**. Tag: `vX.Y.Z` (anotada).
- Semver guiado pelos commits (`tipo(modulo): resumo`, skill `commit`). Enquanto `0.x`, breaking change sobe o minor.
- `CHANGELOG.md` no formato Keep a Changelog, em português, escrito para o usuário final.
- Versão sincronizada em `package.json`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json` via `node .claude/skills/release/scripts/bump-version.mjs X.Y.Z`.

## Pipeline (etapa 1 do roadmap)
Push de tag `v*` → GitHub Actions → `tauri-action` gera instalador NSIS/MSI assinado, `.sig` e `latest.json`, e cria a release como **draft**. A publicação final é manual, depois de conferir.

Esboço de `.github/workflows/release.yml`:
```yaml
name: release
on:
  push:
    tags: ['v*']
permissions:
  contents: write
jobs:
  build-windows:
    runs-on: windows-latest
    steps:
      - uses: actions/checkout@v4
      - uses: pnpm/action-setup@v4
      - uses: actions/setup-node@v4
        with: { node-version: lts/*, cache: pnpm }
      - uses: dtolnay/rust-toolchain@stable
      - uses: swatinem/rust-cache@v2
        with: { workspaces: src-tauri }
      - run: pnpm install --frozen-lockfile
      - run: cargo test --manifest-path src-tauri/Cargo.toml
      - uses: tauri-apps/tauri-action@v0
        env:
          GITHUB_TOKEN: ${{ secrets.GITHUB_TOKEN }}
          TAURI_SIGNING_PRIVATE_KEY: ${{ secrets.TAURI_SIGNING_PRIVATE_KEY }}
          TAURI_SIGNING_PRIVATE_KEY_PASSWORD: ${{ secrets.TAURI_SIGNING_PRIVATE_KEY_PASSWORD }}
        with:
          tagName: v__VERSION__
          releaseName: OCS Tools v__VERSION__
          releaseBody: 'Veja o CHANGELOG.md para detalhes.'
          releaseDraft: true
          prerelease: false
          includeUpdaterJson: true
```
O corpo da release é substituído pela seção do CHANGELOG pela skill `release` (`gh release edit --notes-file`). Fixar versões das actions ao criar o workflow de verdade.

## Updater
- Chave gerada com `pnpm tauri signer generate -w ~/.tauri/ocs-tools.key`.
- **Chave privada e senha só em GitHub Secrets** (`TAURI_SIGNING_PRIVATE_KEY`, `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`). Nunca no repo; `*.key` no `.gitignore`.
- Chave pública em `tauri.conf.json` → `plugins.updater.pubkey`.
- Endpoint: `https://github.com/<owner>/ocs-tools/releases/latest/download/latest.json`.
- App checa ~30 s após iniciar e pelo menu da tray; prompt com changelog → baixa → instala → reinicia.

## Teste de ponta a ponta do updater (etapa 1)
1. Lançar v0.1.0 e instalar.
2. Lançar v0.1.1.
3. Abrir a v0.1.0 → prompt aparece → atualiza → app reinicia na v0.1.1.
