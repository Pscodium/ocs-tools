# Decisões (ADRs)

Memória de longo prazo das grandes decisões. Template e regras na skill `decision` (`.claude/skills/decision/SKILL.md`).

Antes de propor algo que contradiga uma decisão **Aceita**, ler o ADR e propor substituí-lo.

| # | Decisão | Status | Data |
|---|---|---|---|
| [0001](0001-tauri-v2-e-svelte.md) | Tauri v2 + frontend leve (Svelte/Solid), sem React | Aceita | 2026-12-11 |
| [0002](0002-janelas-lazy-destruidas.md) | Janelas e recursos criados sob demanda e destruídos ao fechar | Aceita | 2026-12-11 |
| [0003](0003-nativas-usam-contrato-de-plugin.md) | Ferramentas nativas usam o mesmo contrato dos plugins | Aceita | 2026-12-11 |
| [0004](0004-trim-working-set-ao-fechar.md) | Trim do working set quando a última janela é destruída | Aceita | 2026-12-11 |
| [0005](0005-updater-tls-nativo-e-dialogos-nativos.md) | Updater com TLS do sistema e prompts em diálogo nativo | Aceita | 2026-12-11 |
| [0006](0006-atalho-ctrl-alt-space-e-registry.md) | Atalho padrão Ctrl+Alt+Space, registry por manifest e comandos restritos à paleta | Aceita | 2026-12-12 |
| [0007](0007-abertura-da-paleta-moldura-imediata.md) | Abertura da paleta: moldura imediata, conteúdo em ~330 ms | Aceita | 2026-12-12 |
| [0008](0008-ports-netstat2-ffi-e-janela-de-ferramenta.md) | ocs-ports: netstat2 + Win32 direto (sem sysinfo), janela de ferramenta, checagem de permissão | Aceita | 2026-12-12 |
| [0009](0009-overlays-captura-gdi-e-frame-por-ipc-binario.md) | Overlays: captura GDI direta (sem xcap), monitor do cursor, frame por IPC binário, atalhos Ctrl+Alt | Aceita | 2026-12-12 |
| [0010](0010-share-servidor-std-sem-axum.md) | ocs-share: servidor HTTP em std::net (sem axum/tokio), token na URL, arquivos só por seletor ou drop nativo | Aceita | 2026-12-12 |
| [0011](0011-atalhos-editaveis-na-paleta.md) | Atalhos editáveis pela paleta (botão direito), globais suspensos durante a captura; paleta sem animação do DWM | Aceita | 2026-12-12 |
| [0012](0012-sistema-de-plugins.md) | Plugins: origem plugin://, capability remota como teto + api::require, no-view em webview oculta, instalação por pasta/zip | Aceita | 2026-12-13 |
| [0013](0013-drop-drag-out-shdodragdrop.md) | ocs-drop: drag-out por SHCreateDataObject + SHDoDragDrop em FFI (sem crate drag), só copiar/atalho, prateleira guarda caminhos | Aceita | 2026-12-13 |
| [0014](0014-tema-e-boas-vindas.md) | Tema Sistema/Claro/Escuro aplicado na janela (prefers-color-scheme), cor da moldura pelo registro, boas-vindas na paleta só em instalação nova | Aceita | 2026-12-13 |
| [0015](0015-loja-de-plugins-oficiais.md) | Loja de plugins oficiais: catálogo e zips assinados (minisign do updater) nas releases, prefixo `ocs.plugin.`, abas Loja/Instalados/Local | Aceita | 2026-12-13 |
| [0016](0016-ocr-receive-e-core-api-arquivos-imagem.md) | ocs-ocr (Windows.Media.Ocr pela crate `windows`) e ocs-receive (PUT em std::net) nativos; Core API: `clipboard.writeImage`, `fs.save`, drop HTML em plugins | Aceita | 2026-12-13 |
| [0017](0017-note-e-calc-nativas.md) | ocs-note e ocs-calc nativas (contra a sugestão de plugin): nota em arquivo único em app_data, calc na busca da paleta com `calc_copy` só para a janela da paleta; `win.setAlwaysOnTop` na Core API | Aceita | 2026-12-14 |
| [0018](0018-testes-e-build-seletivos.md) | E2E seletivo por hash de spec (`e2e/impact.json` + `e2e/status.json`), plugin só reteste com bump de versão, release pula testes com CI verde e só reempacota plugins novos | Aceita | 2026-12-14 |
| [0019](0019-env-nativa-e-qr-na-core-api.md) | ocs-env nativa (registro por FFI, só leitura, restrita ao id); Core API `qr.svg` sem permissão reusando a crate `qrcode`; plugins jwt, diff e textshare | Aceita | 2026-12-14 |
