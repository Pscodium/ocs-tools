---
name: decision
description: Registra grandes decisões do ocs-tools como ADRs em docs/decisions/ (memória de longo prazo do projeto). Use quando o usuário disser "registra essa decisão", "anota isso", "/decision", ou quando uma escolha relevante for fechada na conversa — stack, dependência nova, exceção ao princípio lazy, trade-off de perf, formato de plugin/permissão, mudança de roadmap ou ferramenta descartada.
---

# Memória de grandes decisões (ADR)

As decisões ficam em `docs/decisions/NNNN-slug.md`, com índice em `docs/decisions/README.md`. Elas são a memória do projeto: antes de propor algo que contradiga uma decisão aceita, **ler o ADR** e, se for o caso, propor substituí-lo em vez de ignorá-lo.

## Quando registrar
Registrar se a resposta for "sim" para qualquer uma:
- Muda stack, arquitetura, contrato de plugin, Core API ou permissões?
- Adiciona dependência com impacto em tamanho/RAM (CLAUDE.md exige justificativa)?
- Abre exceção a um princípio inegociável (algo vivo em idle, janela escondida em vez de destruída etc.)?
- Escolhe entre alternativas com trade-off real que alguém vai questionar depois?
- Descarta ou adia uma ferramenta/feature?

**Não** registrar: detalhes de implementação reversíveis, nomes de variáveis, bugs corrigidos (isso é git/CHANGELOG).

Na dúvida, perguntar ao usuário em uma linha: "Registro isso como ADR?"

## Passo a passo
1. Ler `docs/decisions/README.md` para pegar o próximo número e checar se já existe ADR sobre o tema.
2. Criar `docs/decisions/NNNN-slug-curto.md` com o template abaixo. Texto curto e direto; números medidos quando houver.
3. Adicionar a linha no índice (`| NNNN | título | status | data |`).
4. Se substituir um ADR antigo: mudar o status do antigo para `Substituída por NNNN` e linkar nos dois sentidos.
5. Se a decisão alterar algo escrito no `CLAUDE.md` (princípios, stack, roadmap, regras de plugin), atualizar o `CLAUDE.md` com um edit pontual e referenciar o ADR.
6. Se a decisão for uma preferência do usuário que vale para outros projetos, salvar também na memória pessoal do Claude.
7. Sugerir commit: `docs(decisions): registra ADR NNNN <tema>` (usar a skill `commit`).

## Template
```markdown
# NNNN — Título da decisão

- **Status:** Proposta | Aceita | Substituída por [NNNN](NNNN-x.md) | Descartada
- **Data:** AAAA-MM-DD
- **Etapa do roadmap:** N

## Contexto
O problema e as restrições (perf, tamanho, plataforma). 3–6 linhas.

## Decisão
O que foi decidido, em uma frase forte, seguida dos detalhes essenciais.

## Alternativas consideradas
- **Opção A** — por que não.
- **Opção B** — por que não.

## Consequências
- Positivas:
- Negativas / custos:
- Custo em idle: (obrigatório — "nenhum" ou o número medido)
- Como reverter:
```
