# 0014 — Tema Sistema/Claro/Escuro pela janela e boas-vindas na paleta

- **Status:** Aceita
- **Data:** 2026-12-13
- **Etapa do roadmap:** 9
- **Relacionada:** [0002](0002-janelas-lazy-destruidas.md), [0006](0006-atalho-ctrl-alt-space-e-registry.md), [0007](0007-abertura-da-paleta-moldura-imediata.md)

## Contexto
O CSS já seguia o tema do Windows (`prefers-color-scheme`), mas a moldura nativa nascia sempre escura (ADR 0007): no modo claro a paleta piscava escuro. O usuário pediu escolha explícita (Sistema/Claro/Escuro) e uma dica mínima na primeira execução.

## Decisão
- **`settings.theme`** (`"system"` | `"light"` | `"dark"`, padrão `system`), trocado pelo submenu **Tema** da tray.
- O tema é aplicado **na janela** (`WebviewWindowBuilder::theme`; `None` = segue o Windows). O WebView2 herda e expõe o tema por `prefers-color-scheme`: o CSS existente e os plugins não mudaram. Trocar na tray chama `set_theme` nas janelas abertas.
- A cor de fundo da moldura (pintada antes do WebView2 subir) segue o tema efetivo. Para `system`, lê `AppsUseLightTheme` no registro (`RegGetValueW`, advapi32 por FFI) só no momento de abrir uma janela. Sem o valor, escuro.
- **Boas-vindas:** `settings.onboarded`. Instalação nova (arquivo criado agora) começa em `false`; arquivo existente sem o campo lê `true` (`#[serde(default = "yes")]`), então quem atualiza não vê a dica. Na primeira execução **sem `--open`**, a paleta abre uma vez com a dica do atalho (injetado por `initialization_script`) e o flag é gravado antes. `--open=welcome` força a dica (e2e).
- A dica mostra o atalho só se ele foi registrado; se outro app ocupa o atalho, ela aponta para o ícone da bandeja.

## Alternativas consideradas
- **Só seguir o sistema** — mais simples, mas o usuário quis escolher.
- **Classe/atributo de tema no `<html>` via IPC** — exigiria mudar todo CSS e o SDK dos plugins; o tema da janela já chega ao `prefers-color-scheme`.
- **Balão da bandeja no onboarding** — passa despercebido e não ensina o atalho na prática.
- **Janela própria de onboarding** — mais uma entrada no bundle para um texto de duas linhas.

## Consequências
- Positivas: nenhuma dependência nova; plugins ganham o tema sem API; a paleta no modo claro abre sem piscar escuro.
- Negativas: com `system`, trocar o tema do Windows com a janela aberta não muda a cor de fundo já pintada (o conteúdo muda; a moldura acerta na próxima abertura).
- Custo em idle: nenhum. O registro só é lido ao abrir uma janela; nada observa mudança de tema.
- Como reverter: remover `.theme(...)` dos builders em `core/windows.rs` e voltar a uma cor fixa; o campo do settings pode ficar.
