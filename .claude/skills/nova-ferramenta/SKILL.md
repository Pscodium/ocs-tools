---
name: nova-ferramenta
description: Começa uma ferramenta nova do ocs-tools (vinda de docs/ideias.md ou pedida pelo usuário). SEMPRE pergunta ao usuário, antes de qualquer código, se a ferramenta será NATIVA (embutida no binário, backend Rust) ou PLUGIN (oficial no catálogo, só Core API). Use quando o usuário disser "quero a ferramenta X", "faz o ocs-X", "pega a ideia X do ideias.md", "/nova-ferramenta" ou escolher itens de docs/ideias.md.
---

# Nova ferramenta: nativa ou plugin?

Regra: **nunca decidir sozinho.** A pergunta é obrigatória, mesmo que `docs/ideias.md` sugira um tipo (🔌/🦀) — a sugestão serve só como recomendação.

## Passo a passo
1. Ler a linha da ideia em `docs/ideias.md` (tipo sugerido, dificuldade, reuso).
2. Para **cada** ferramenta escolhida, perguntar com `AskUserQuestion` (uma pergunta por ferramenta, até 4 por chamada):
   - **Plugin oficial** — só Core API (`@ocs/sdk`), distribuído pelo catálogo de plugins, instalável/removível; não pesa no binário.
   - **Nativa** — embutida no binário, pode ter backend Rust próprio (Win32, captura, servidor); aumenta o tamanho do instalador.
   - Marcar como "(Recomendado)" a opção sugerida em `ideias.md` e explicar em uma frase o porquê (ex.: "precisa de OCR do Windows, a Core API não cobre").
   - Se for plugin mas faltar permissão/API na Core API, dizer isso na descrição da opção: plugin exige antes estender a Core API (permissão nova + ADR).
3. Só depois da resposta, seguir:
   - **Plugin:** criar em `plugins/<id>/` (manifest + UI buildada), id `ocs.plugin.<nome>`, entrar no catálogo oficial, permissões mínimas.
   - **Nativa:** backend em `src-tauri/src/tools/<nome>/`, UI em `ui/tools/<nome>/`, registrar no registry com o mesmo contrato de manifest (ADR 0003).
4. Responder a pergunta do CLAUDE.md: "custa algo quando não está em uso?". Se sim, redesenhar antes de codar.
5. Se a escolha fugir da recomendação ou exigir permissão nova, registrar ADR (skill `decision`).
6. Registrar a spec em `e2e/impact.json` (`open`, `paths` só da ferramenta, `pointer` se usar mouse/overlay, `plugin` se for plugin oficial). Caminho compartilhado não entra em `paths` (fica global).
7. Ao terminar: atualizar `docs/ideias.md` (marcar ✅ e o tipo escolhido), `CHANGELOG.md`, `docs/perf.md`, e rodar a skill `e2e`.
