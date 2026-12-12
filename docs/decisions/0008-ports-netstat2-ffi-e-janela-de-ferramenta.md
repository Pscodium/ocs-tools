# 0008 — ocs-ports: netstat2 + Win32 direto, janela de ferramenta e checagem de permissão

- **Status:** Aceita
- **Data:** 2026-12-12
- **Etapa do roadmap:** 3
- **Relacionada:** [0002](0002-janelas-lazy-destruidas.md), [0003](0003-nativas-usam-contrato-de-plugin.md), [0006](0006-atalho-ctrl-alt-space-e-registry.md)

## Contexto
O CLAUDE.md sugeria `netstat2` + `sysinfo` para o ports. O ports também é a primeira ferramenta com janela própria, então define o padrão de abertura/destruição e a primeira checagem real de permissão da Core API.

## Decisão
- **Sockets via `netstat2`** (IPv4/IPv6, TCP/UDP). **Nome de processo e kill via Win32 direto** (`CreateToolhelp32Snapshot`, `OpenProcess`, `TerminateProcess`, `WaitForSingleObject` com 2 s) em `platform/windows.rs`, **sem `sysinfo`**: só precisamos de PID → nome e de encerrar, e o `sysinfo` traz bem mais código. Binário de release: 4,1 → 4,15 MB.
- Kill **nunca pede elevação**: acesso negado vira mensagem clara; PID 0/4 e o próprio app são recusados antes.
- **Janela de ferramenta**: label `tool:<id com . → _>`, URL `tools/<último segmento do id>/index.html`, tamanho do manifest, criada pela paleta (abre antes da paleta fechar) ou por `--open=<tool-id>`, destruída ao fechar (Esc). Atualização só manual (F5/botão) e ao ganhar foco; nada em background.
- **Core API**: `api::require(window, permissão)` resolve label → id → manifest do registry e recusa se a permissão não estiver declarada. Toda capability de ferramenta restringe os comandos à janela dela.
- Comandos que criam janela (`run_command`) ou bloqueiam (`ports_list`, `ports_kill`) são **async**: comando síncrono roda na thread principal, e criar uma webview ali trava no Windows (a paleta congelava no Enter, achado pelo e2e).

## Alternativas consideradas
- **`sysinfo`** — API portável pronta, mas peso extra para duas funções; reavaliar no suporte a macOS/Linux, onde o módulo `platform` precisa de implementação de qualquer jeito.
- **Atualização periódica com a janela aberta** — permitida pelo CLAUDE.md, mas desnecessária: foco + F5 cobrem o uso real sem timer.

## Consequências
- Positivas: binário quase do mesmo tamanho; padrão de janela de ferramenta e checagem de permissão prontos para as próximas ferramentas e para os plugins.
- Negativas: `process_names`/`kill_process` só existem no Windows (stubs nos outros SO).
- Custo em idle: nenhum. Com o ports aberto, 7 processos / ~161 MB private; ao fechar volta a 1 processo, 3,6 MB de working set, 0% CPU.
- Como reverter: trocar `platform::process_names`/`kill_process` por `sysinfo`.
