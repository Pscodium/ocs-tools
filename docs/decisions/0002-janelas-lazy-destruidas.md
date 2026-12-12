# 0002 — Janelas e recursos criados sob demanda e destruídos ao fechar

- **Status:** Aceita
- **Data:** 2026-12-11
- **Etapa do roadmap:** 0

## Contexto
O WebView2 mantém processos pesados enquanto há qualquer webview viva. Esconder janelas para "abrir mais rápido" quebraria a meta de RAM em idle.

## Decisão
Em idle só existem tray e atalhos globais. Paleta, ferramentas, servidores (share), capturas (pick/pin) e plugins são criados ao abrir e **destruídos** (`close`/drop) ao fechar. Sem timers, polling ou `setInterval` em background.

## Alternativas consideradas
- **Pré-aquecer a paleta escondida** — abertura instantânea, mas custa dezenas de MB o tempo todo. Só reconsiderar se a medição mostrar que a abertura a frio passa de 150 ms, e via novo ADR.

## Consequências
- Positivas: idle próximo de zero.
- Negativas: abertura a frio paga a criação da webview a cada uso.
- Custo em idle: nenhum.
- Verificação: specs e2e checam que a contagem de janelas e recursos volta ao estado base após fechar (skill `e2e`).
- Exceções: devem ser registradas aqui ou em novo ADR, com medição.
