# 0019 — ocs-env nativa; QR code na Core API (`qr.svg`) para o plugin de texto

- **Status:** Aceita
- **Data:** 2026-12-14
- **Etapa do roadmap:** 13 (ferramentas de `docs/ideias.md`)
- **Relacionada:** [0003](0003-nativas-usam-contrato-de-plugin.md), [0012](0012-sistema-de-plugins.md), [0015](0015-loja-de-plugins-oficiais.md)

## Contexto
O usuário escolheu quatro ideias (skill `nova-ferramenta`), todas no tipo sugerido: **ocs-env** nativa; **jwt**, **diff** e **text-share** como plugins oficiais. O text-share precisa gerar QR, e a Core API não tinha isso.

## Decisão
- **ocs-env** (`dev.ocs.env`): lê `HKCU\Environment` e `HKLM\...\Session Manager\Environment` por FFI na advapi32 (`platform/env.rs`), e não o ambiente do processo (cópia antiga, sem separar usuário/sistema). `REG_EXPAND_SZ` mostra o valor expandido e o gravado. Só leitura. `env_list` é restrito ao id da ferramenta, porque variáveis podem ter segredos. Lê a cada chamada; nada fica em memória.
- **Core API `qr.svg(text)`** (`api/qr.rs`): SVG pela crate `qrcode`, que o share já traz (custo zero no binário). **Sem permissão**: é só cálculo, não toca no sistema; exige apenas que a janela seja de uma ferramenta. Nível M quando cabe, senão L; até 2953 bytes. O share passou a usar a mesma função.
- **Plugins** `ocs.plugin.jwt`, `ocs.plugin.diff` (Myers em JS, diff de palavras nas linhas trocadas) e `ocs.plugin.textshare` (texto, link ou Wi-Fi; `minAppVersion` 0.14.0 por causa do `qr.svg`).

## Alternativas consideradas
- **Gerador de QR em JS dentro do plugin:** ~50 KB de código de terceiro em cada instalação, duplicando o que já está no binário.
- **Permissão nova para o QR:** não há o que proteger; seria só mais um item na tela de permissões.
- **ocs-env como plugin com `env:read`:** abriria as variáveis (tokens, senhas) para qualquer plugin que pedisse.

## Consequências
- Positivas: custo zero em idle (nada residente); o binário só ganha a leitura do registro e a UI. Plugins de terceiros ganham QR de graça.
- Negativas: o text-share só funciona a partir da v0.14.0 (a loja esconde em versões antigas pelo `minAppVersion`). QR acima de ~800 bytes fica denso para a câmera; o plugin avisa.
