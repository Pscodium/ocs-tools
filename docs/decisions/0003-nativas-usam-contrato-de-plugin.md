# 0003 — Ferramentas nativas usam o mesmo contrato dos plugins

- **Status:** Aceita
- **Data:** 2026-12-11
- **Etapa do roadmap:** 2 (registry) e 7 (plugins)

## Contexto
O app terá ferramentas embutidas e plugins instaláveis. Duas arquiteturas paralelas tendem a deixar a API de plugins incompleta e cheia de casos especiais.

## Decisão
Nativas e plugins passam pelo mesmo manifest, registry e Core API (com checagem de permissão em todo comando Tauri). Diferença: nativas vêm no binário e podem ter backend Rust próprio.

## Alternativas consideradas
- **Nativas com acesso direto, plugins via API** — mais rápido no começo, mas a API de plugins nunca é exercitada de verdade.

## Consequências
- Positivas: a API de plugins é validada pelas próprias nativas; um só caminho de abertura/fechamento.
- Negativas: até mesmo nativas pagam o custo de declarar permissões e manifest.
- Custo em idle: nenhum (registry é dado estático).
