# 0001 — Tauri v2 + frontend leve (Svelte/Solid), sem React

- **Status:** Aceita
- **Data:** 2026-12-11
- **Etapa do roadmap:** 0

## Contexto
App de bandeja que precisa custar quase nada em idle (< 25 MB RAM, ~0% CPU), abrir a paleta em < 150 ms e ter instalador < 10 MB. Windows é a plataforma prioritária.

## Decisão
Rust + Tauri v2, com WebView2 do sistema. Frontend em Svelte 5 ou Solid com Vite e CSS puro. React proibido.

## Alternativas consideradas
- **Electron** — Chromium embutido: instalador e RAM muito acima das metas.
- **React** — bundle e custo de montagem maiores, sem ganho para UIs pequenas.
- **UI nativa total (egui/wgpu)** — mais leve, mas sem o ecossistema de plugins web. Fica como plano B só para overlays, se a webview estourar a meta de RAM (medir antes).

## Consequências
- Positivas: plugins oficiais cobrem updater, autostart, atalhos, single-instance, clipboard, dialog, fs, shell. Plugins de terceiros podem ser HTML/JS.
- Negativas: cada janela aberta cria processos WebView2 (dezenas de MB enquanto aberta).
- Custo em idle: nenhum, desde que nenhuma webview fique viva (ver [0002](0002-janelas-lazy-destruidas.md)).
- Como reverter: overlays podem migrar para egui sem mexer no resto.
