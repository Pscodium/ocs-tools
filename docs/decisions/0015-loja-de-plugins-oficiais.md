# 0015 — Loja de plugins oficiais: catálogo assinado nas releases do GitHub, prefixo `ocs.plugin.`

- **Status:** Aceita
- **Data:** 2026-12-13
- **Etapa do roadmap:** 10 (pós-v0.9)
- **Relacionada:** [0012](0012-sistema-de-plugins.md), [0005](0005-updater-tls-nativo-e-dialogos-nativos.md), [0003](0003-nativas-usam-contrato-de-plugin.md)

## Contexto
A tela de plugins só instalava de pasta/zip. As próximas ferramentas (`docs/ideias.md`) vão sair, em boa parte, como plugins oficiais, e o usuário quer uma visão de "loja" (gratuita) em vez de procurar zips. O `CLAUDE.md` punha "loja pública" fora de escopo: o que entra aqui é um **catálogo só de plugins oficiais**, sem conta, sem envio de terceiros e sem backend próprio.

## Decisão
**A loja lê `catalog.json` da última release do GitHub, assinado com a mesma chave minisign do updater, e só com a janela de plugins aberta.**
- Fonte: `plugins/<id>/` no próprio repo. A cada tag `v*`, o CI roda `scripts/build-plugins.mjs`: um zip por plugin + `catalog.json` (id, versão, permissões, comandos, URL, tamanho, assinatura do zip) + `catalog.json.sig`, anexados à release. O app busca `releases/latest/download/catalog.json`.
- Verificação: assinatura do catálogo **e** de cada zip (minisign, chave pública do `tauri.conf.json`), tamanho igual ao do catálogo, manifest do zip com o mesmo id/versão da entrada. Depois disso, o mesmo `stage`/`install` do ADR 0012, com o diálogo nativo de permissões.
- Prefixo `ocs.plugin.` = oficial: aceito só com `Origin::Store` (ou já instalado). Pela aba Local, é recusado. O catálogo também recusa entradas sem esse prefixo ou sem `https`.
- A tela tem 3 abas: **Loja** (padrão), **Instalados** (plugins com selo Oficial/Externo + nativas como "Embutida", só leitura) e **Local** (pasta/zip de terceiros, com aviso).
- Sem cache: cada abertura baixa de novo; nada fica em memória quando a janela fecha.
- Dependências: `reqwest`, `minisign-verify` e `base64` declaradas direto, com as mesmas features que o updater já usa. Nenhum código novo compilado além do da loja.
- e2e: com `--features e2e`, `OCS_STORE_DIR` troca o GitHub por uma pasta local sem assinatura e pula o diálogo nativo.

## Alternativas consideradas
- **Plugins embutidos no binário:** funcionam offline, mas aumentam o instalador e atualizar plugin exige release do app (aqui também exige, mas sem custo de tamanho).
- **Repo separado de plugins:** versões independentes, mas são dois repos e dois CIs. Dá para migrar depois só mudando a URL do catálogo.
- **sha256 no catálogo em vez de assinar cada zip:** exigiria a crate `sha2` no runtime. A assinatura minisign por zip já cobre a integridade com código que já está no binário.
- **Instalar por URL de terceiros:** mais prático, mas aumenta a superfície. Fica para depois.

## Consequências
- Positivas: instalar plugin oficial com um clique, com selo Oficial/Externo e atualização visível (`Atualizar (x → y)`).
- Negativas / custos: +50 KB no binário (5,80 → 5,85 MB). Plugins oficiais só atualizam junto com uma release do app. Quem tem acesso de escrita à pasta `plugins/` pode criar um `ocs.plugin.*` falso (e aí já teria acesso a tudo de qualquer forma).
- Custo em idle: **nenhum**. Não há thread, timer nem cache; HTTP só com a janela aberta.
- Como reverter: tirar a aba Loja e os comandos `store_*`; os plugins `ocs.plugin.*` instalados continuam carregando como `Origin::Installed`.
