# 0006 — Atalho padrão Ctrl+Alt+Space, registry por manifest e comandos restritos à paleta

- **Status:** Aceita
- **Data:** 2026-12-12
- **Etapa do roadmap:** 2

## Contexto
A etapa 2 liga a paleta ao registry de ferramentas e registra o atalho global. O CLAUDE.md previa `Alt+Space`, mas no Windows esse atalho abre o menu de sistema da janela ativa (restaurar, mover, minimizar), em todos os apps. A v0.1.x já gravava `"paletteHotkey": "Alt+Space"` no `settings.json` dos usuários, mesmo sem registrar o atalho.

## Decisão
- **Atalho padrão `Ctrl+Alt+Space`** (escolha do usuário), configurável em `settings.json`. Mudança vale no próximo start.
- **Migração de settings:** campo `schema` (ausente = 0). Schema 0 → 1 troca `Alt+Space` pelo novo padrão e preserva atalhos personalizados.
- **Falha ao registrar o atalho** (formato inválido ou já usado por outro app) não impede o app de subir: aparece no menu da tray ("atalho indisponível").
- **Registry montado a partir de manifests** no formato de plugin (ADR 0003). O core é a primeira "ferramenta" (`manifests/core.json`: procurar atualizações, abrir configurações, sair), validada pelo mesmo `Manifest::validate` que os plugins vão usar.
- **Comandos `registry_list` e `run_command`** declarados no app manifest do `tauri-build`: só funcionam com `allow-*` na capability da paleta, e o handler confere de novo o label da janela.
- **Busca fuzzy no frontend** (`ui/palette/fuzzy.ts`): registry pequeno, sem IPC por tecla. Testada com `node --test`, sem dependência nova.
- **`tauri-plugin-global-shortcut`** (RegisterHotKey no Windows): o SO avisa quando o atalho é pressionado, sem polling.

## Alternativas consideradas
- **Manter `Alt+Space`** — conflita com o menu de janela do Windows.
- **Busca no Rust** — IPC a cada tecla sem ganho para dezenas de itens.

## Consequências
- Positivas: o contrato de manifest já está exercitado e testado antes dos plugins; o idle continua em ~2,8 MB com o atalho registrado.
- Negativas: trocar o atalho exige reiniciar o app até existir uma tela de settings.
- Custo em idle: nenhum medível (CPU 0–0,007%, ver `docs/perf.md`).
