# 0010 — ocs-share: servidor HTTP em std::net, sem axum

- **Status:** Aceita
- **Data:** 2026-12-12
- **Etapa do roadmap:** 5
- **Relacionada:** [0002](0002-janelas-lazy-destruidas.md), [0009](0009-overlays-captura-gdi-e-frame-por-ipc-binario.md)

## Contexto
O CLAUDE.md previa `axum` + `tokio` para o share. O servidor só precisa atender `GET` de uma página de listagem e de arquivos, para poucos clientes na LAN, por alguns minutos.

## Decisão
- **Servidor em `std::net`**: uma thread de `accept` e uma por conexão, parser mínimo (linha de requisição + descarte dos headers, limites de tamanho e timeouts de leitura/escrita). Sem `axum`, `hyper` servidor nem `tokio` próprio.
- **Ciclo de vida**: sobe no primeiro arquivo adicionado; cai ao remover o último, ao clicar em parar, ao fechar a janela (`Destroyed`) ou no timeout (`shareTimeoutMinutes`, padrão 10). O timer é uma thread em `park_timeout` até o prazo (sem polling); "renovar" e o desligamento a acordam. O `Drop` do servidor marca `stop` e conecta em loopback para destravar o `accept`.
- **Segurança**: token de 128 bits (`BCryptGenRandom`) no caminho; sem ele, sempre 404. Arquivos entram **só** pelo seletor nativo (`share_pick_files`, permissão `fs:read`) ou pelo drag-drop nativo da janela (caminhos vêm do SO): o JS nunca passa caminhos. O build de e2e tem `share_add_paths` atrás da feature cargo `e2e`; no release o comando responde erro.
- **IP da LAN**: `local-ip-address` lista as interfaces; IPv4 privado de adaptador comum vem primeiro, VPN/virtuais (por nome) depois; o usuário escolhe.
- **QR code**: `qrcode` sem features padrão, só o renderizador SVG (sem `image`).
- Atualização da janela por evento (`share-changed`: drop, download concluído, timeout), não por polling. A contagem regressiva é um `setInterval` só com a janela aberta e o servidor no ar.

## Alternativas consideradas
- **`axum` + `tokio`** — robusto, mas traz hyper servidor, tower e um runtime para um caso que threads resolvem.
- **`tiny_http`** — menor que axum, ainda uma dependência para ~150 linhas.
- **IP pela rota padrão (socket UDP "conectado")** — com VPN da empresa devolve o IP da VPN, justamente o caso errado.

## Consequências
- Positivas: binário 4,24 → 4,50 MB com `qrcode` + `local-ip-address`; nenhum custo em idle (sem servidor nem threads); fechar a janela derruba tudo.
- Negativas: sem `Range`/retomada de download e sem HTTPS (LAN, link temporário com token).
- Custo em idle: nenhum. Janela aberta: 7 processos / ~171 MB private; ao fechar volta a 1 processo, ~8 MB, 0% CPU.
- Como reverter: trocar `start`/`serve` em `tools/share.rs` por um router `axum`; o resto (estado, token, interfaces) não muda.
