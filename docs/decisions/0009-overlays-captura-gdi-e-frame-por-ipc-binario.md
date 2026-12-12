# 0009 — Overlays: captura GDI direta, monitor do cursor, frame por IPC binário

- **Status:** Aceita
- **Data:** 2026-12-12
- **Etapa do roadmap:** 4
- **Relacionada:** [0002](0002-janelas-lazy-destruidas.md), [0003](0003-nativas-usam-contrato-de-plugin.md), [0008](0008-ports-netstat2-ffi-e-janela-de-ferramenta.md)

## Contexto
Pick e pin (e depois o ruler) precisam de um overlay de tela cheia sobre um frame congelado. O CLAUDE.md sugeria `xcap` e o atalho `Ctrl+Shift+C` para o pick. Também é a primeira vez que muitos bytes (8 MB por frame 1080p) passam do Rust para o JS.

## Decisão
- **Captura por GDI direto** (`GetDC` + `BitBlt` com `CAPTUREBLT` + `GetDIBits`) em `platform/windows.rs`, **sem `xcap`**: uma captura por abertura não precisa de mais. Clipboard de texto também por Win32 (`CF_UNICODETEXT`). Binário: 4,15 → 4,24 MB.
- **Um overlay por vez, no monitor do cursor**, cobrindo esse monitor em pixels físicos. Evita a janela única atravessando monitores com escalas diferentes (fonte nº 1 de bugs de DPI).
- **Fluxo:** captura antes da janela existir → frame guardado em `api::screen::Captures` pelo label → janela nasce invisível, o JS busca o frame (`screen_frame`), desenha e só então se mostra. `Destroyed` remove o frame. Pela paleta, ela fecha e espera 150 ms (animação do DWM) antes de capturar.
- **Frame por IPC binário:** `tauri::ipc::Response` com `u32 largura, u32 altura, RGBA` → `ArrayBuffer` no JS → `putImageData`. Exigiu `connect-src ipc: http://ipc.localhost` na CSP: sem isso **todo** IPC do app caía no fallback `postMessage`, que serializa bytes como array JSON (frame em 4,6 s em vez de 74 ms).
- **Pin:** o recorte é feito no Rust a partir do frame do overlay e entregue uma vez à janela do pin (`pin_image`); depois só o JS o guarda. Várias janelas por ferramenta com label `tool:<id>:<n>` (`tool_id_from_label` ignora o sufixo; capability com glob `tool:dev_ocs_pin:*`).
- **Core API nova** (com `api::require`): `screen_frame` (`screen:capture`), `clipboard_write_text` (`clipboard:write`), `storage_get`/`storage_set` (`storage`, um JSON por ferramenta em `<app_data>/storage/`). O pick guarda histórico e formato por ela, sem comando próprio.
- **Atalhos de ferramenta** vêm de `hotkeys[].default` no manifest e podem ser trocados/desligados em `settings.hotkeys`. Padrões: **pick `Ctrl+Alt+C`, pin `Ctrl+Alt+P`**, não `Ctrl+Shift+C`: um atalho global rouba a tecla de todos os apps, e `Ctrl+Shift+C` é o inspecionar elemento do DevTools e o copiar de terminais.
- Seleção de área em um componente só: `ui/shared/region-select/` (`RegionSelect.svelte` + `rect.ts`).

## Alternativas consideradas
- **`xcap`** — portável, mas puxa `image` e `windows` por uma chamada; reavaliar no suporte a macOS/Linux.
- **Um overlay cobrindo todos os monitores** — uma webview só, mas com escala única para monitores diferentes.
- **Um overlay por monitor** — correto com DPI misto, mas N webviews (~150 MB cada) por abertura.
- **Frame em PNG/base64** — encoder extra ou +33% de bytes; o binário puro já resolve com o IPC certo.
- **`navigator.clipboard`** — funciona, mas fura a checagem de permissão que os plugins vão usar.

## Consequências
- Positivas: zero crate nova; Core API com captura, clipboard e storage pronta para os plugins; IPC de todas as janelas ficou no caminho rápido.
- Negativas: captura e clipboard só no Windows (stubs nos outros SO); overlay limitado ao monitor do cursor.
- Custo em idle: nenhum. Com o overlay aberto, 7 processos / ~194 MB private; ao fechar volta a 1 processo, ~8,5 MB de working set, 0% CPU.
- Como reverter: trocar `platform::capture_screen` por `xcap`; o resto não depende de como o frame foi obtido.
