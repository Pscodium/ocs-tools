# Performance

Princípio 6: **medir, não supor.** Toda etapa e toda release adicionam linhas aqui.

## Metas
| Métrica | Meta | Ideal |
|---|---|---|
| RAM idle (só tray, working set do processo + filhos) | < 25 MB | < 15 MB |
| CPU idle | ~0% | 0% |
| Atalho → paleta visível | < 150 ms | — |
| Cold start do binário | < 300 ms | — |
| Instalador | < 10 MB | — |

## Como medir
1. Build de release (`pnpm tauri build`) e rodar o `.exe` de `src-tauri/target/release/`.
2. **Idle:** abrir e fechar a paleta uma vez (para garantir que a destruição funciona), esperar ~10 s e rodar:
   ```powershell
   pwsh scripts/measure-idle.ps1 -Seconds 30
   ```
   O script soma o processo principal e os filhos (WebView2) e imprime uma linha pronta para a tabela. Com tudo fechado, **"Procs" deve ser 1** — mais que isso indica webview viva.
3. **Com ferramenta aberta:** `-Note "ports aberto"` (informativo, não tem meta).
4. **Instalador:** tamanho do arquivo em `src-tauri/target/release/bundle/nsis/`.
5. **Abertura da paleta / cold start:** (método a definir na etapa 2 — provavelmente timestamp no atalho vs. evento `DOMContentLoaded` logado).

## Medições
| Data | Versão | Cenário | Working set (MB) | Private (MB) | CPU (%) | Procs |
|---|---|---|---|---|---|---|

## Tamanho do instalador
| Data | Versão | NSIS (MB) | MSI (MB) |
|---|---|---|---|
