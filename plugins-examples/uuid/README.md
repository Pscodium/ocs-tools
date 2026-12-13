# Plugin de exemplo: UUID

Gera UUIDs v4 e copia. Mostra os dois modos mais comuns:

- **`generate` (no-view):** roda numa webview invisível, copia um UUID e chama `ocs.done()`.
- **`open` (view):** janela com botão, opção de maiúsculas e histórico das últimas 10 (via `storage`).

Sem build: HTML + JS puro, importando o SDK que o app serve em `/__sdk/ocs.js`.

## Instalar
Abra a paleta → **Gerenciar plugins** → **Instalar de uma pasta…** e escolha esta pasta.
O app mostra as permissões (`clipboard:write`, `storage`) antes de copiar.

Guia completo: [`docs/plugins.md`](../../docs/plugins.md).
