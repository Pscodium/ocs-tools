# 0013 — ocs-drop: drag-out por SHDoDragDrop em FFI direto, sem crate `drag`

- **Status:** Aceita (verificado à mão: Explorer, Teams, navegador, arrastar todos, soltar na própria prateleira)
- **Data:** 2026-12-13
- **Etapa do roadmap:** 8
- **Relacionada:** [0002](0002-janelas-lazy-destruidas.md), [0010](0010-share-servidor-std-sem-axum.md)

## Contexto
Arrastar arquivos **para fora** de uma webview até o Explorer ou o Teams precisa do drag nativo do SO (OLE `DoDragDrop`), com um `IDataObject` que esses apps aceitem e um `IDropSource`. O CLAUDE.md sugeria a crate `drag`/`tauri-plugin-drag`, que puxa a crate `windows` e implementa os objetos COM à mão.

## Decisão
- **`platform::drag_files`** usa só shell32 por FFI: `SHParseDisplayName` → PIDLs; `SHCreateDataObject` → `IDataObject` do próprio shell (o mesmo formato que o Explorer produz: `CF_HDROP`, shell IDList etc.); `SHDoDragDrop` com `pdsrc` nulo → drop source padrão do shell. Nenhum objeto COM implementado no app.
- Efeitos permitidos: **copiar e atalho**. Mover fica de fora: arrastar da prateleira não deve tirar o arquivo do lugar de origem.
- Roda na **thread principal** (STA, OLE iniciado pelo tao) via `run_on_main_thread`; o comando `drop_drag_out` volta na hora e o loop modal do drag segue sozinho.
- O JS chama `drop_drag_out` no `pointermove` depois de 4 px com o botão pressionado. Se o botão já foi solto (`GetAsyncKeyState`, respeitando botões trocados), o drag nem começa: sem isso o loop modal esperava a próxima mensagem de mouse e travava a thread principal (visto no e2e).
- A prateleira guarda **caminhos**, nunca cópias. Entram só pelo drag-drop nativo da janela (caminhos vêm do SO); o JS manda índices. Duplicados e inexistentes são ignorados (soltar na própria prateleira devolve os mesmos caminhos). Limite de 200 itens.
- Janela always-on-top, 300×420; fechar esvazia a lista (ADR 0002). `drop_add_paths` só na feature `e2e`.

## Alternativas consideradas
- **`tauri-plugin-drag` / crate `drag`** — pronto, mas traz a crate `windows` e mais um plugin para ~150 linhas de FFI.
- **Implementar `IDataObject`/`IDropSource` à mão** — controle total, muito mais código unsafe e risco de formatos que o Teams não aceita.
- **HTML5 drag com `DownloadURL`** — só funciona no Chrome e não chega ao Explorer pela WebView2.

## Consequências
- Positivas: zero dependência nova; o formato dos dados é o do shell, então quem aceita arquivo do Explorer aceita da prateleira.
- Negativas: só Windows por enquanto (macOS/Linux devolvem `Unsupported`); sem "mover"; o drag não é automatizável no e2e (só o caminho de cancelamento é testado).
- Custo em idle: nenhum. Sem janela, a lista está vazia e nada roda.
- Como reverter: trocar o corpo de `platform::windows::drag_files` por `drag::start_drag`; comando e UI não mudam.
