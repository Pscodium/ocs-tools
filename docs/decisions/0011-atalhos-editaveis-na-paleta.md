# 0011 — Atalhos editáveis pela paleta; paleta sem animação do DWM

- **Status:** Aceita
- **Data:** 2026-12-12
- **Etapa do roadmap:** 5 (pedido do usuário)
- **Relacionada:** [0006](0006-atalho-ctrl-alt-space-e-registry.md), [0009](0009-overlays-captura-gdi-e-frame-por-ipc-binario.md)

## Contexto
O usuário quer ver e editar os atalhos sem abrir o `settings.json`. Também apareceu um bug: com a paleta aberta, o overlay capturava a paleta "meio apagada" (no meio do fade de saída do DWM; a espera de 150 ms não bastava).

## Decisão
- A paleta mostra o atalho de cada comando. **Botão direito** num comando com janela/overlay abre um editor que captura a combinação (`KeyboardEvent.code`, independente do layout) e salva por `hotkey_set`: troca o registro na hora e grava em `settings.hotkeys` (`null` = padrão do manifest, `""` = nenhum). Conflito com outro comando ou com a paleta é recusado com o nome do comando.
- **Durante a captura, os atalhos globais saem do ar** (`hotkey_capture`): senão o `RegisterHotKey` entrega a combinação ao app (Ctrl+Alt+C abriria o pick) e a webview nunca a vê. Voltam ao fechar o editor ou se a paleta for destruída no meio.
- Sem modificador, só F1–F24 são aceitas: uma letra solta como atalho global roubaria a tecla de todos os apps.
- **Paleta, overlays e pins nascem com `DWMWA_TRANSITIONS_FORCEDISABLED`**. Antes de capturar, `open_overlay` esconde e fecha a paleta e espera 50 ms (um quadro do compositor). Vale também para o atalho global com a paleta aberta.
- O atalho da própria paleta continua só no `settings.json` por enquanto (não é um item da lista).

## Alternativas consideradas
- **Tela de settings** — virá com a etapa 7 (tela de plugins); o botão direito resolve sem janela nova.
- **Esperar mais antes de capturar** — frágil (depende da animação do sistema) e deixa a abertura lenta.

## Consequências
- Positivas: atalhos descobríveis e editáveis sem reiniciar; captura limpa medida (brilho da região da paleta igual com e sem paleta aberta).
- Negativas: enquanto o editor está aberto, nenhum atalho global funciona.
- Custo em idle: nenhum.
- Como reverter: remover o `oncontextmenu` da paleta e os comandos `hotkey_set`/`hotkey_capture`; `settings.hotkeys` continua valendo.
