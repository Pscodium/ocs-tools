# 0012 — Sistema de plugins: origem plugin://, permissões no Rust, no-view em webview oculta

- **Status:** Aceita
- **Data:** 2026-12-13
- **Etapa do roadmap:** 7
- **Relacionada:** [0003](0003-nativas-usam-contrato-de-plugin.md), [0009](0009-overlays-captura-gdi-e-frame-por-ipc-binario.md), [0011](0011-atalhos-editaveis-na-paleta.md)

## Contexto
Plugins precisam rodar HTML/JS de terceiros com acesso controlado à Core API, sem custo em idle e sem recompilar o app.

## Decisão
- **Servidos por protocolo próprio** `plugin://` (`http://plugin.localhost/<id>/...`): o handler resolve só arquivos dentro da pasta do plugin (canonicaliza, recusa `..`), põe CSP fixa sem rede e sem script inline, e serve o SDK em `/__sdk/ocs.js` (embutido no binário, sempre na versão do app).
- **Duas camadas de permissão:** a capability `plugin-runtime` (`remote.urls` da origem de plugins, janelas `tool:*`) é o teto: só comandos da Core API. Dentro dela, cada comando chama `api::require`, que resolve a janela → manifest e confere `permissions`. Comandos das nativas nunca entram nessa capability.
- **no-view** = webview oculta `tool:<id>:run`, fechada por `done()` ou após 30 s. QuickJS fica para quando medir que pesa.
- **overlay** reutiliza `open_overlay` das nativas; exige `screen:capture`.
- Registry vira `RwLock<Vec<Tool>>` com `Source::Builtin | Plugin(dir)`: instalar/remover atualiza em tempo real (atalhos inclusos). Plugin nunca substitui nativa; prefixo `dev.ocs.` reservado.
- **Instalação** de pasta ou `.zip` (crate `zip` só com deflate em Rust puro, +~160 KB; limite de 50 MB por entrada, `enclosed_name` contra zip slip), copiando para `.new-<id>` e renomeando. Confirmação nativa lista as permissões em português.
- `--open=<tool>/<command>` roda qualquer comando (testes e scripts).

## Consequências
- **+1,3 MB no binário** (4,50 → 5,80 MB). ~1,1 MB vem só de ter uma capability com `remote.urls` (o Tauri passa a compilar o matcher de URL pattern/regex); medido removendo o arquivo. Aceito: instalador continua muito abaixo de 10 MB e sem custo em idle.
- Idle continua 1 processo, ~2,5 MB; tudo de plugin é destruído ao fechar.
- Plugins não têm rede. Quando precisar, vira permissão nova (ex.: `net:fetch` via comando Rust), nunca relaxar a CSP.

## Alternativas consideradas
- **Servir via `tauri://localhost` (assets do app)** — plugins ganhariam as capabilities locais das nativas; misturaria origens.
- **QuickJS para no-view** — mais leve, mas outra runtime e sem DOM; webview oculta reaproveita tudo. Reavaliar com medição.
- **Sem capability remota** (checar só no Rust) — o Tauri bloqueia IPC de origem remota sem capability; não há como evitar o custo de tamanho mantendo origem separada.
