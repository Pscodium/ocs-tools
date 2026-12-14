# Plugins oficiais

Cada pasta aqui é um plugin oficial, publicado na **Loja** do app (ADR 0015).

- Pasta = id do plugin, sempre com o prefixo `ocs.plugin.` (ex.: `plugins/ocs.plugin.json/`).
- Mesmo formato de qualquer plugin: `manifest.json` + `index.html` (+ js/css já prontos). Ver [`docs/plugins.md`](../docs/plugins.md).
- O prefixo `ocs.plugin.` só é aceito quando o plugin vem da loja (catálogo assinado); instalar pela aba Local é recusado.
- Publicação: a cada tag `v*`, o CI roda `scripts/build-plugins.mjs`, que gera um zip por plugin e o `catalog.json`, assina tudo com a chave do updater e anexa à release. O app lê `releases/latest/download/catalog.json`.
- Para atualizar um plugin: subir a `version` no manifest (skill `plugin-versao` / `scripts/plugin-bump.mjs`; o CI falha se o código mudar sem bump) e lançar uma release do app. Plugin com a mesma versão não é reempacotado: o catálogo novo aponta para o zip da release anterior (ADR 0018).
- Ferramenta nova entra aqui ou como nativa: a skill `nova-ferramenta` sempre pergunta.

Teste local: `node scripts/build-plugins.mjs --out dist-plugins` (sem assinatura).
