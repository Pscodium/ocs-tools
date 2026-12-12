# 0004 — Trim do working set quando a última janela é destruída

- **Status:** Aceita
- **Data:** 2026-12-11
- **Etapa do roadmap:** 0

## Contexto
Medição da etapa 0: idle inicial 15,8 MB. Depois de abrir e fechar a paleta, os processos WebView2 morrem (volta a 1 processo), mas o working set do processo principal fica em **26,9 MB** e não cai sozinho (conferido após 1,5 min). A memória privada é só 4,8 MB: o resto são páginas de DLLs e heap já liberado que continuam residentes. A meta de RAM em idle (< 25 MB) é medida pelo working set.

## Decisão
Quando a última janela é destruída (`WindowEvent::Destroyed` sem outras janelas vivas), chamar `SetProcessWorkingSetSize(GetCurrentProcess(), -1, -1)` via `platform::trim_memory()`. Declaração direta da kernel32, sem crate nova. No-op fora do Windows.

## Alternativas consideradas
- **Não fazer nada** — fica acima da meta depois do primeiro uso.
- **Medir só memória privada** — mudaria a meta para caber no número; o working set é o que o usuário vê no Gerenciador de Tarefas.
- **`windows-sys`/`windows` como dependência direta** — desnecessário para duas funções.

## Consequências
- Positivas: idle após fechar caiu de 26,9 MB para **6,7–7,7 MB**, estável em 3 ciclos (privado ~5 MB, sem vazamento).
- Negativas: na próxima abertura, algumas páginas voltam por soft fault (custo de microssegundos; reavaliar quando medirmos os 150 ms da paleta na etapa 2).
- Custo em idle: nenhum (roda uma vez por fechamento, sem timer).
- Como reverter: remover a chamada em `core/windows.rs::on_destroyed`.
- Etapa 1: também aplicado ao fim da checagem do updater, quando não há janela aberta (22,6 MB → 2,5 MB).
- Regra: toda janela nova (ferramentas, settings) deve chamar `on_destroyed` no `Destroyed`.
