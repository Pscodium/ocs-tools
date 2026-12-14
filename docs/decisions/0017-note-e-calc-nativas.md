# 0017 — ocs-note e ocs-calc nativas; calculadora na busca da paleta

- **Status:** Aceita
- **Data:** 2026-12-14
- **Etapa do roadmap:** 12 (ferramentas de `docs/ideias.md`)
- **Relacionada:** [0003](0003-nativas-usam-contrato-de-plugin.md), [0012](0012-sistema-de-plugins.md), [0015](0015-loja-de-plugins-oficiais.md)

## Contexto
O usuário escolheu quatro ideias (skill `nova-ferramenta`). `docs/ideias.md` sugeria plugin para todas. Ele escolheu **nativa** para a nota rápida e para a calculadora, e **plugin oficial** para contar texto e para converter caixa.

## Decisão
- **ocs-note** (`dev.ocs.note`, view 340×360, `Ctrl+Alt+N`): uma nota só, em `app_data/notes/nota.md`. Comandos `note_load`, `note_save` e `note_open_folder` restritos à ferramenta (`fs:write` + id). O JS nunca passa caminho. A gravação é atômica (`.tmp` + rename) e o limite é 1 MB. O JS grava 400 ms depois de parar de digitar, ao perder o foco e no Esc; não tem timer parado. A janela nasce sempre por cima, e o 📌 solta.
- **ocs-calc** (`dev.ocs.calc`):
  - O motor fica em `ui/shared/calc.ts`, em TS puro e sem dependência. Faz expressões, `%`, funções, px/rem/pt, bytes (base 1024) e bases (`em hex`).
  - **Na paleta:** quando a busca parece uma conta, o resultado vira a primeira linha, e Enter copia. A paleta não é uma ferramenta, então o `api::require` não serve para ela. O comando `calc_copy` aceita só a janela `palette` e textos de até 256 bytes.
  - **Janela:** tem histórico só em memória.
- **Core API:** `win.setAlwaysOnTop(bool)` (permissão `window`, que já previa always-on-top).
- **Plugins oficiais** `ocs.plugin.count` e `ocs.plugin.case`, só com clipboard.

## Alternativas consideradas
- **Note como plugin com `storage`:** daria certo, mas o usuário quis a nota como arquivo `.md` que dá para abrir fora do app, e como ferramenta embutida.
- **Calc como plugin:** não conseguiria responder dentro da busca da paleta sem criar um contrato de "provedor de resultados" para plugins. Esse contrato rodaria código de terceiro a cada tecla, o que é caro e tem mais superfície de ataque.
- **Avaliar com `eval`/`Function`:** a CSP proíbe, e seria inseguro.

## Consequências
- Positivas: dá para fazer contas sem abrir nada além da paleta, e a nota é um arquivo comum. O custo em idle é zero, porque não existe processo nem timer sem janela aberta.
- Negativas / custos: o binário cresce só com manifests e UI (5,77 MB na build isolada). A detecção de "parece conta" pode deixar passar alguma busca que começa com número e tem operador; nesses casos, a lista de ferramentas continua abaixo.
