# Plugins

Um plugin é uma ferramenta instalável sem recompilar o app. Usa o mesmo contrato das nativas (manifest + registry + Core API, ADR 0003); a diferença é que não tem backend Rust: só HTML/JS/CSS já buildados. Decisões em [ADR 0012](decisions/0012-sistema-de-plugins.md).

Exemplo completo e funcional: [`plugins-examples/uuid/`](../plugins-examples/uuid/).

## Estrutura
```
<app_data>/plugins/<id>/     # %APPDATA%\dev.ocs.tools\plugins\<id>
├─ manifest.json
├─ index.html                # obrigatório
└─ ... (js, css, imagens)
```
O nome da pasta precisa ser igual ao `id`. Plugin inválido não derruba o app: aparece com o erro na tela "Gerenciar plugins".

## manifest.json
```json
{
  "id": "dev.exemplo.uuid",
  "name": "UUID",
  "version": "1.0.0",
  "minAppVersion": "0.7.0",
  "description": "Gera UUIDs v4 e copia.",
  "commands": [
    { "id": "generate", "title": "Gerar UUID e copiar", "mode": "no-view" },
    { "id": "open", "title": "Gerador de UUID", "mode": "view", "window": { "width": 440, "height": 380 } }
  ],
  "hotkeys": [{ "command": "generate", "default": null }],
  "permissions": ["clipboard:write", "storage"]
}
```
- `id`: domínio invertido. O prefixo `dev.ocs.` é reservado às nativas.
- `minAppVersion`: o app recusa o plugin se for mais antigo.
- `hotkeys[].default`: atalho padrão (ex.: `"Ctrl+Alt+U"`) ou `null`. O usuário pode trocar pela paleta (botão direito).

### Modos
| modo | o que acontece |
|---|---|
| `view` | Abre uma janela com `index.html?command=<id>`. Fecha com `win.close()` ou Esc (se o plugin tratar). |
| `no-view` | Cria uma webview oculta, roda o JS e destrói quando o plugin chama `done()`. Limite de segurança: 30 s. |
| `overlay` | Janela fullscreen transparente no monitor do cursor, nasce invisível: o plugin desenha e chama `win.show()`. Exige `screen:capture`. |

O comando atual chega em `command` do SDK (vem da query string).

## SDK (`@ocs/sdk`)
O app serve o SDK em `/__sdk/ocs.js`; não precisa empacotar nada:
```js
import { command, clipboard, storage, done } from "/__sdk/ocs.js";

if (command === "generate") {
  await clipboard.writeText(crypto.randomUUID());
  await done();
}
```
Tipos em `ui/sdk/ocs.d.ts`. `apiVersion` = 1; quebras só em versão major.

| API | permissão |
|---|---|
| `clipboard.writeText(text)` | `clipboard:write` |
| `clipboard.writeImage({width, height, data})` RGBA (ou `ImageData`) | `clipboard:write` |
| `clipboard.readText()` | `clipboard:read` |
| `fs.save(nome, Blob/ArrayBuffer/Uint8Array/string)` → nome salvo ou `null` | `fs:write` ("Salvar como" nativo; o plugin não vê o caminho) |
| `storage.get/set/remove(key)` | `storage` (JSON por plugin, apagado ao desinstalar) |
| `screen.frame()` → `{width, height, data}` RGBA | `screen:capture` (só overlay) |
| `shell.open(url)` | `shell:open` (http, https, mailto) |
| `qr.svg(text)` | — (sem permissão; SVG até 2953 bytes, desde a v0.14.0) |
| `win.setSize(w, h)`, `win.startDragging()`, `win.setAlwaysOnTop(bool)` | `window` |
| `win.close()`, `win.show()`, `done()` | nenhuma |

Toda chamada é validada no Rust contra o `permissions` do manifest. Permissões ainda **reservadas** (aceitas no manifest, sem API): `notification`, `fs:read`, `process:list`, `process:kill`, `net:local-server`.

**Ler arquivos** não precisa de permissão: janelas de plugin recebem o `File` de um drag-drop HTML (`ondrop` → `e.dataTransfer.files`) ou de um `<input type="file">`. Os dois exigem um gesto do usuário e só entregam o conteúdo, nunca o caminho (ADR 0016).

## Sandbox
- Origem própria: `http://plugin.localhost/<id>/`. Arquivos fora da pasta do plugin são recusados.
- CSP fixa: só scripts da própria origem (sem inline, sem `eval`), estilos inline permitidos, imagens `data:`/`blob:`, **sem rede** (só o IPC do app) e sem iframes.
- Comandos das nativas (ports, share, plugins...) não existem para plugins.
- Nada roda em background: o plugin só vive enquanto um comando está ativo.

## Tema
As janelas de plugin herdam o tema escolhido na tray (Seguir o Windows/Claro/Escuro) pelo `prefers-color-scheme` do WebView2. Use `@media (prefers-color-scheme: light)` no CSS; não leia o tema por API.

## Instalar
"Gerenciar plugins" na paleta abre três abas:
- **Loja**: plugins oficiais (`ocs.plugin.*`), baixados da última release do GitHub com a assinatura conferida (ADR 0015). Mostra **Instalar**, **Atualizar (x → y)** ou **Instalado**.
- **Instalados**: plugins com o selo Oficial ou Externo e as ferramentas nativas ("Embutida", só leitura).
- **Local**: plugins de terceiros ou seus. O prefixo `ocs.plugin.` é recusado aqui.

Na aba Local: **Instalar pasta** ou **Instalar .zip** (raiz do zip ou uma única pasta dentro). O app mostra as permissões pedidas e pede confirmação. Reinstalar o mesmo `id` substitui. **Abrir pasta** abre `plugins/` no Explorer.

Por linha de comando: `ocs-tools.exe --open=<id>/<comando>` roda um comando (útil para testar).

## Publicar um plugin oficial
Criar `plugins/ocs.plugin.<nome>/` no repo (pasta = id). Na próxima tag `v*`, o CI roda `scripts/build-plugins.mjs`, assina e anexa o zip e o `catalog.json` à release. Detalhes em [`plugins/README.md`](../plugins/README.md).

## Desenvolver
1. Copie `plugins-examples/uuid` para `%APPDATA%\dev.ocs.tools\plugins\<seu-id>` (ou instale pela tela).
2. Edite e reabra o comando: a janela é recriada a cada abertura, sem cache.
3. Mudou o manifest? Reinstale (ou reinicie o app) para o registry reler.
