# Performance

Princípio 6: **medir, não supor.** Toda etapa e toda release adicionam linhas aqui.

## Metas
| Métrica | Meta | Ideal |
|---|---|---|
| RAM idle (só tray, working set do processo + filhos) | < 25 MB | < 15 MB |
| CPU idle | ~0% | 0% |
| Atalho → moldura da paleta visível | < 150 ms | — |
| Atalho → conteúdo da paleta (WebView2 a frio) | ≤ ~350 ms (ADR 0007) | — |
| Cold start do binário | < 300 ms | — |
| Instalador | < 10 MB | — |

## Como medir
1. Build de release (`pnpm tauri build`) e rodar o `.exe` de `src-tauri/target/release/`.
2. **Idle:** abrir e fechar a paleta uma vez (para garantir que a destruição funciona), esperar ~10 s e rodar:
   ```powershell
   pwsh scripts/measure-idle.ps1 -Seconds 30
   ```
   O script soma o processo principal e os filhos (WebView2) e imprime uma linha pronta para a tabela. Com tudo fechado, **"Procs" deve ser 1** — mais que isso indica webview viva.
3. **Com ferramenta aberta:** `-Note "ports aberto"` (informativo, não tem meta).
4. **Instalador:** tamanho do arquivo em `src-tauri/target/release/bundle/nsis/`.
5. **Abertura da paleta:** rodar com `OCS_PERF=1` no ambiente. Cada abertura grava em `%LOCALAPPDATA%\<identifier>\logs\perf.log` o tempo desde o pedido de abertura até `window-built` (WebView2 criado), `page-started` e `palette` (página carregada e janela visível). Para medir lado a lado com o app instalado, usar a build isolada: `pnpm tauri build --no-bundle --config src-tauri/tauri.isolated.conf.json` (identifier `dev.ocs.tools.isolated`, binário `ocs-tools-isolated.exe`, `-Name ocs-tools-isolated` no `measure-idle.ps1`).

## Medições
| Data | Versão | Cenário | Working set (MB) | Private (MB) | CPU (%) | Procs |
|---|---|---|---|---|---|---|
| 2026-12-11 | etapa 0 (sem trim) | idle (só tray) | 15.8 | 2 | 0 | 1 |
| 2026-12-11 | etapa 0 (sem trim) | paleta aberta | 347.2 | 142 | 0.052 | 7 |
| 2026-12-11 | etapa 0 (sem trim) | idle após fechar paleta | 26.9 | 4.8 | 0 | 1 |
| 2026-12-11 | etapa 0 (com trim, ADR 0004) | idle (só tray) | 12.8 | 2 | 0 | 1 |
| 2026-12-11 | etapa 0 (com trim, ADR 0004) | idle após fechar paleta (3 ciclos) | 6.7–7.7 | 4.9–5.1 | 0–0.009 | 1 |
| 2026-12-11 | etapa 1 | idle antes da checagem do updater | 13.6 | 2.2 | 0 | 1 |
| 2026-12-11 | etapa 1 (sem trim pós-check) | idle após checagem do updater (30 s) | 22.6 | 4.2 | 0 | 1 |
| 2026-12-11 | etapa 1 (com trim pós-check) | idle após checagem do updater | 2.5 | 3.7 | 0 | 1 |
| 2026-12-11 | etapa 1 | idle após fechar paleta | 8.7 | 5.8 | 0 | 1 |
| 2026-12-11 | v0.1.0 | idle (após checagem do updater) | 2.4 | 3.7 | 0 | 1 |
| 2026-12-12 | etapa 2 (build isolada) | idle com atalho global registrado, após checagem | 2.8 | 5.2 | 0.007 | 1 |
| 2026-12-12 | etapa 2 (build isolada) | idle após 6 aberturas da paleta | 8.6 | 7.4 | 0 | 1 |
| 2026-12-12 | v0.2.0 (build isolada) | idle (após checagem do updater) | 2.9 | 5 | 0 | 1 |
| 2026-12-12 | etapa 3 (build isolada, release) | ports aberto | 382.9 | 160.7 | 0.026 | 7 |
| 2026-12-12 | etapa 3 (build isolada, release) | idle após 3 aberturas do ports, após checagem | 3.6 | 8.6 | 0 | 1 |
| 2026-12-12 | v0.3.0 (build isolada) | idle (após checagem do updater) | 2.5 | 4.7 | 0 | 1 |
| 2026-12-12 | etapa 4 (build isolada, release) | idle (após checagem do updater) | 2.4 | 5.1 | 0 | 1 |
| 2026-12-12 | etapa 4 (build isolada, release) | pick aberto (overlay 1920×1080) | 379.9 | 194.1 | 0.234 | 7 |
| 2026-12-12 | etapa 4 (build isolada, release) | idle após 3 aberturas do pick | 8.5 | 7.6 | 0 | 1 |
| 2026-12-12 | etapa 4 (build isolada, release) | 1 pin fixado (160×120) | 334.2 | 204.6 | 0 | 7 |
| 2026-12-12 | etapa 4 (build isolada, release) | idle após fechar o pin | 8.7 | 8 | 0 | 1 |
| 2026-12-12 | v0.4.0 (build isolada) | idle (após checagem do updater) | 2.7 | 4.8 | 0 | 1 |
| 2026-12-12 | etapa 5 (build isolada, release) | idle (após checagem do updater) | 1.9 | 5.1 | 0 | 1 |
| 2026-12-12 | etapa 5 (build isolada, release) | share aberto (vazio) | 339 | 171.2 | 0.039 | 7 |
| 2026-12-12 | etapa 5 (build isolada, release) | idle após fechar o share | 7.9 | 6.6 | 0 | 1 |
| 2026-12-12 | v0.5.0 (build isolada) | idle (após checagem do updater) | 2.6 | 4.7 | 0 | 1 |
| 2026-12-12 | etapa 6 (build isolada, release) | idle (após checagem do updater) | 2.3 | 4.8 | 0 | 1 |
| 2026-12-12 | etapa 6 (build isolada, release) | régua aberta (overlay 1920×1080) | 364.2 | 187.3 | 0.039 | 7 |
| 2026-12-12 | etapa 6 (build isolada, release) | idle após 3 aberturas da régua | 8.6 | 7.6 | 0 | 1 |
| 2026-12-12 | v0.6.0 (build isolada, mesmo código da etapa 6) | idle (após checagem do updater) | 2.3 | 4.8 | 0 | 1 |
| 2026-12-13 | etapa 7 (build isolada, release) | idle com 1 plugin instalado | 2.4 | 7.1 | 0 | 1 |
| 2026-12-13 | etapa 7 (build isolada, release) | plugin uuid (view) aberto | 331.1 | 155.8 | 0.026 | 7 |
| 2026-12-13 | etapa 7 (build isolada, release) | idle após 3 no-view + 1 view | 2.9 | 9.5 | 0 | 1 |
| 2026-12-13 | etapa 8 (build isolada, release) | drop aberto (vazio) | 344.3 | 161.9 | 0.026 | 7 |
| 2026-12-13 | etapa 8 (build isolada, release) | idle após fechar drop | 3.5 | 8.7 | 0 | 1 |
| 2026-12-13 | v0.8.0 (build isolada, release) | idle após fechar paleta | 3 | 9.2 | 0.009 | 1 |
| 2026-12-13 | etapa 9 (build isolada, release) | idle após fechar paleta | 3.3 | 9.3 | 0.022 | 1 |
| 2026-12-13 | v0.9.0 (build isolada, release) | idle após fechar paleta | 2.9 | 9.2 | 0.009 | 1 |
| 2026-12-13 | v0.10.0 | idle (só tray, build isolada de release) | 2.5 | 7.5 | 0.017 | 1 |
| 2026-12-13 | v0.11.0 | idle (só tray, build isolada de release) | 2.4 | 7.2 | 0.013 | 1 |
| 2026-12-14 | note/calc | idle (só tray, build isolada de release) | 2.3 | 7.8 | 0.009 | 1 |
| 2026-12-14 | v0.12.0 | idle (só tray, build isolada de release) | 2.4 | 7.8 | 0.013 | 1 |

> v0.1.1: mudança só no frontend da paleta (JS 50,5 → 34,9 KB); caminho de idle inalterado, sem nova medição de idle.

> Working set com a paleta aberta soma páginas compartilhadas dos 6 processos WebView2 (superestima). O que importa é voltar a 1 processo ao fechar.

## Abertura da paleta (meta < 150 ms)
| Data | Versão | moldura visível (ms) | window-built (ms) | page-started (ms) | conteúdo (ms) | Observação |
|---|---|---|---|---|---|---|
| 2026-12-12 | etapa 2, janela nasce invisível | 323–374 | 284–341 | 294–352 | 319–380 | ~300 ms são o WebView2 subindo do zero dentro do `build()`; a página leva ~25–35 ms. Fora da meta. |
| 2026-12-12 | etapa 2, janela nasce visível (ADR 0007) | **5–12** | 293–320 | 305–330 | 325–349 | Moldura escura imediata, sem flash branco (amostragem de pixel). Conteúdo igual. |

"Moldura visível" foi medido com uma thread temporária consultando `IsWindowVisible` (experimento, fora do código); o resto vem do `perf.log`.

## Tamanho do instalador
| Data | Versão | NSIS (MB) | MSI (MB) |
|---|---|---|---|
| 2026-12-11 | etapa 0 (0.0.0) | 1.16 | — |
| 2026-12-11 | etapa 1 (updater + autostart + dialog) | 1.43 | — |
| 2026-12-11 | v0.1.0 | 1.43 | — |
| 2026-12-12 | v0.1.1 | 1.43 | — |
| 2026-12-12 | v0.2.0 | 1.46 | — |
| 2026-12-12 | v0.3.0 | 1.48 | — |
| 2026-12-12 | v0.4.1 | 1.51 | — |
| 2026-12-12 | v0.5.0 | 1.54 | — |
| 2026-12-12 | v0.6.0 | 1.54 | — |
| 2026-12-13 | v0.7.0 | 1.88 | — |
| 2026-12-13 | v0.8.0 | 1.89 | — |
| 2026-12-13 | v0.9.0 | 1.89 | — |
| 2026-12-13 | v0.10.0 | 1.94 | — |
| 2026-12-13 | v0.11.0 | 1.94 | — |
| 2026-12-14 | v0.12.0 | 1.95 | — |
| 2026-12-14 | v0.13.0 | 1.95 | — |
| 2026-12-14 | v0.13.1 | 1.95 | — |
| 2026-12-14 | v0.14.0 | 1.96 | — |

> Etapa 4: o frame de 1920×1080 chega ao JS em **74 ms** (build debug) como `ArrayBuffer`. Antes de liberar `connect-src ipc:` na CSP, todo IPC caía no fallback `postMessage` e o mesmo frame levava **4,6 s** (bytes viravam array JSON). Ver ADR 0009.

Binário `ocs-tools.exe` de release: 3.2 MB na etapa 0, 4.0 MB na etapa 1, 4.15 MB na etapa 3 com `netstat2`, 4.24 MB na etapa 4 (captura e clipboard por FFI, sem crate nova), 4.50 MB na etapa 5 (`qrcode` só SVG + `local-ip-address`; servidor em `std::net`), 4.50 MB na etapa 6 (régua sem backend próprio: só manifest + Core API), 5.80 MB na etapa 7 (~1,1 MB da capability com `remote.urls` dos plugins + ~160 KB do `zip`; ADR 0012), 5.57 MB na etapa 8 medido na build isolada (drag-out por FFI na shell32, sem crate nova; ADR 0013), 5.58 MB na etapa 9 (tema e boas-vindas; ADR 0014), 5.85 MB na etapa 10 (loja de plugins: +50 KB; `reqwest`/`minisign-verify`/`base64` já vinham pelo updater; ADR 0015), 5.96 MB com ocs-ocr e ocs-receive (+100 KB; OCR pelas features WinRT da crate `windows` que o Tauri já traz; ADR 0016); os plugins oficiais snap, ids, encode, json e time não mudam o binário (vêm pela Loja); 5.77 MB na build isolada com ocs-note e ocs-calc (só manifests, um arquivo por comando e UI; a conta roda no JS; ADR 0017), count e case pela Loja; ocs-env (registro por FFI na advapi32, sem crate nova) e `qr.svg` na Core API (crate `qrcode` já vinha pelo share), jwt, diff e textshare pela Loja (profile release com `lto`, `opt-level = "s"`, `strip`, `panic = "abort"`).
