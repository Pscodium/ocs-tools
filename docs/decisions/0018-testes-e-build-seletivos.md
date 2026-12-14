# 0018 — E2E e build de plugins seletivos (hash por spec, status por versão)

- **Status:** Aceita
- **Data:** 2026-12-14
- **Relacionada:** [0015](0015-loja-de-plugins-oficiais.md)

## Contexto
Cada ferramenta nova deixa o `pnpm e2e` mais lento (26 specs, uma sessão de app por spec) e o release repetia tudo: os testes que o CI já tinha rodado e o zip + assinatura de todos os plugins. Além disso, o e2e roda no PC do usuário, e as specs de ponteiro quebram se ele mexer no mouse.

## Decisão
- **Mapa de impacto** em `e2e/impact.json`: cada spec declara os caminhos que são dela (ferramenta, manifest, capability, plugin) e também o `open`/`clipboard` (saiu do `wdio.conf.ts`). Todo arquivo em `roots` sem dono é **global**. Arquivo novo sem dono cai no global, o que erra para o lado seguro.
- **Hash por spec** = hash dos arquivos globais + caminhos dela + `.e2e.ts` + entrada no mapa. `e2e/status.json` (commitado) guarda o hash da última vez que ela passou. `scripts/affected.mjs` roda só as specs com hash diferente; sem nenhuma, nem builda. Docs e testes unitários não contam.
- **Plugins oficiais:** a spec do plugin só depende de `plugins/<id>/`. `status.json` guarda versão + hash do plugin; conteúdo mudado com a mesma versão **falha** (`affected --check`, no CI e no release). Bump por `scripts/plugin-bump.mjs` / skill `plugin-versao`.
- **Mouse:** specs `pointer` rodam por último, depois de um aviso com contagem de 5 s. O Claude pede ok antes de rodar e2e local. O CI ganha um job `e2e` (Windows) que roda as pendentes e publica o `status.json` como artefato; `affected --pull-ci` importa o que bate com o código local.
- **Release:** pula os testes se o `ci.yml` já passou no mesmo commit. `build-plugins.mjs --prev` reaproveita url/tamanho/assinatura do catálogo anterior para plugin de mesma versão: só versão nova é zipada, assinada e enviada.

## Alternativas consideradas
- **Diff contra a última tag:** repetiria as mesmas specs a cada rodada até a release. O hash por spec é incremental e não depende de branch.
- **Rodar tudo só no CI:** captura de tela (pick, pin, ocr, blur, snap) pode sair preta no runner. O CI é complementar; se uma spec não funcionar lá, ela continua local.
- **Detectar dependências pelo grafo de imports:** mais preciso, mas o Rust e o Svelte exigiriam ferramentas novas. O mapa manual é pequeno e cai para global quando falta.

## Consequências
- Positivas: mudança numa ferramenta roda 1–3 specs; plugin só roda o dele; docs não rodam nada. O release não repete os testes e só sobe os plugins novos.
- Negativas: o `impact.json` precisa ser mantido (skill `nova-ferramenta`). Um caminho declarado errado como "dono" esconde impacto; na dúvida, deixar global. Os zips antigos ficam nas releases antigas, que não podem ser apagadas.
