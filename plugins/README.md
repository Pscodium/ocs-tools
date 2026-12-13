# Plugins oficiais

Cada pasta aqui é um plugin oficial, publicado na **Loja** do app (ADR 0015).

- Pasta = id do plugin, sempre com o prefixo `ocs.plugin.` (ex.: `plugins/ocs.plugin.json/`).
- Mesmo formato de qualquer plugin: `manifest.json` + `index.html` (+ js/css já prontos). Ver [`docs/plugins.md`](../docs/plugins.md).
- O prefixo `ocs.plugin.` só é aceito quando o plugin vem da loja (catálogo assinado); instalar pela aba Local é recusado.
- Publicação: a cada tag `v*`, o CI roda `scripts/build-plugins.mjs`, que gera um zip por plugin e o `catalog.json`, assina tudo com a chave do updater e anexa à release. O app lê `releases/latest/download/catalog.json`.
- Para atualizar um plugin: subir a `version` no manifest e lançar uma release do app.
- Ferramenta nova entra aqui ou como nativa: a skill `nova-ferramenta` sempre pergunta.

Teste local: `node scripts/build-plugins.mjs --out dist-plugins` (sem assinatura).
