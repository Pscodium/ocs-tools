# 0005 — Updater com TLS do sistema e prompts em diálogo nativo

- **Status:** Aceita
- **Data:** 2026-12-11
- **Etapa do roadmap:** 1

## Contexto
A etapa 1 adiciona updater, autostart e um prompt de atualização com changelog. O `tauri-plugin-updater` por padrão traz `rustls` + `ring` + `zip`/`tar`. Abrir uma webview só para perguntar "atualizar?" custaria ~140 MB privados enquanto aberta (medição da etapa 0).

## Decisão
- `tauri-plugin-updater` com `default-features = false, features = ["native-tls", "system-proxy"]`: no Windows usa o schannel do sistema; `zip` é desnecessário porque o artefato do updater v2 no Windows é o próprio instalador NSIS.
- Prompts do updater (changelog, "já está atualizado", erros) em **diálogo nativo** via `tauri-plugin-dialog`, sem webview.
- Autostart via `tauri-plugin-autostart` (chave `Run` do registro). `settings.autostart` é a fonte da verdade e é reaplicado no start.
- Checagem: uma thread que dorme 30 s após o start, checa uma vez e termina; mais a checagem manual pela tray. Nenhuma checagem periódica.
- `createUpdaterArtifacts` só no CI (`tauri.release.conf.json`), para builds locais não exigirem a chave privada.

## Alternativas consideradas
- **rustls (padrão)** — funciona igual, mas adiciona ring/rustls ao binário sem ganho no Windows.
- **Janela própria (Svelte) para o prompt** — mais bonita, renderiza markdown, mas custa uma webview. Reavaliar na etapa 9 (polimento) se o diálogo nativo ficar pobre demais.

## Consequências
- Positivas: idle sem custo extra; tamanho medido em `docs/perf.md`.
- Negativas: changelog no diálogo aparece como markdown cru e truncado em 1200 caracteres; macOS/Linux vão precisar revisar a escolha de TLS.
- Custo em idle: nenhum (plugins só registram handlers; a thread de 30 s termina após a checagem).
- Como reverter: voltar as features padrão do updater no `Cargo.toml`.
