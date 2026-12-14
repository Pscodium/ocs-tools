# CLAUDE.md — ocs-tools

## O que é
ocs-tools é uma **caixa de ferramentas de desktop que fica em segundo plano**. A inspiração é o Raycast, mas o escopo é bem menor: um launcher (paleta de comandos aberta por atalho global) que dá acesso a ferramentas utilitárias pequenas. O app base vem com um conjunto de ferramentas nativas, e as outras funcionalidades entram como **plugins** instaláveis.

**Fora de escopo:** indexação de arquivos ou apps, busca no sistema, loja aberta a terceiros (a loja do app só tem plugins oficiais, ADR 0015) e clones das funcionalidades do Raycast. Cada ferramenta precisa existir por um motivo concreto e ser decidida em conjunto com o usuário.

Faz parte da família `ocs-` (ocs-screen, ocs-clipboard, ocs-ask). Pode reaproveitar ideias e código desses projetos, mas é um repositório independente.

---

## Princípios inegociáveis (ler antes de qualquer mudança)

1. **Segundo plano tem que ser quase gratuito.** Com tudo fechado e só o ícone na bandeja, as metas são:
   - CPU em idle: **~0%**, sem timers, polling ou loops ativos.
   - RAM em idle: **< 25 MB** (meta ideal < 15 MB).
   - Nenhuma janela ou webview viva enquanto nada estiver aberto.
2. **Tudo é lazy.** Janelas, webviews, servidores, capturas de tela e plugins só existem enquanto estão em uso. Quando a janela fecha, os recursos são **destruídos**, não apenas escondidos. Qualquer exceção precisa ser justificada aqui.
3. **Abrir rápido.** A moldura da paleta deve aparecer em menos de 150 ms depois do atalho; o conteúdo pode levar até ~350 ms enquanto o WebView2 sobe do zero (ADR 0007). O tempo de cold start do binário deve ficar abaixo de 300 ms.
4. **Binário pequeno.** A meta é um instalador com menos de 10 MB.
5. **Toda feature nova precisa responder:** "isso custa alguma coisa quando o usuário não está usando?" Se a resposta for sim, a feature precisa ser redesenhada.
6. **Medir e não supor.** Toda etapa termina com uma medição de RAM e CPU em idle, registrada em `docs/perf.md`.

---

## Stack

- **Rust + Tauri v2.**
  - Motivos: os plugins oficiais cobrem quase toda a infraestrutura necessária (`updater`, `autostart`, `global-shortcut`, `single-instance`, `clipboard-manager`, `dialog`, `fs`, `shell`), a tray é nativa e as janelas podem ser criadas e destruídas sob demanda.
  - Webview: WebView2 no Windows (já vem no sistema), WebKit no macOS/Linux.
- **Frontend:** Svelte 5 ou Solid com Vite. **Nada de React**, por causa do tamanho do bundle e do custo de montagem. CSS puro com variáveis, sem framework de UI pesado.
- **Rust (backend):** sem `tokio` próprio. OCR pelo `Windows.Media.Ocr` com a crate `windows` (a mesma do Tauri, ADR 0016). Outras crates: captura de tela por GDI direto em `platform/` (sem `xcap`, ADR 0009), `netstat2` (portas; processos via Win32, ADR 0008), servidor do share em `std::net` (sem `axum`, ADR 0010), `qrcode` (só SVG), `local-ip-address`, `serde`/`serde_json`.
- **Plataforma prioritária:** Windows 10/11. O código deve ser escrito de forma portável, com o que for específico do sistema isolado em `src-tauri/src/platform/`. Suporte a macOS e Linux vem depois.

> Se em algum momento a meta de RAM ficar inviável por causa da webview, a alternativa estudada é uma UI nativa em `egui`/`wgpu` só para os overlays (ruler, pick). Não migrar sem medir antes.

---

## Arquitetura

```
ocs-tools/
├─ src-tauri/
│  ├─ src/
│  │  ├─ main.rs            # bootstrap mínimo: tray + atalhos + single-instance
│  │  ├─ core/
│  │  │  ├─ tray.rs
│  │  │  ├─ hotkeys.rs      # registro de atalhos globais (vindos de settings)
│  │  │  ├─ windows.rs      # criação/destruição lazy de janelas
│  │  │  ├─ settings.rs     # settings.json em app_config_dir
│  │  │  ├─ updater.rs      # checagem no start + manual, com prompt
│  │  │  └─ registry.rs     # registro de ferramentas (nativas + plugins)
│  │  ├─ api/               # "Core API" exposta aos plugins (com permissões)
│  │  ├─ tools/             # ferramentas nativas (backend Rust de cada uma)
│  │  │  ├─ pick/ ruler/ pin/ ports/ drop/ share/
│  │  ├─ plugins/           # loader, manifest, validação de permissões
│  │  └─ platform/          # código específico de SO
│  └─ tauri.conf.json
├─ ui/
│  ├─ palette/              # launcher
│  ├─ settings/
│  ├─ tools/<tool>/         # UI de cada ferramenta nativa
│  └─ sdk/                  # @ocs/sdk: wrapper TS da Core API (usado por plugins)
├─ plugins-examples/
└─ docs/ (perf.md, plugins.md, release.md)
```

### Fluxo
1. O app sobe e cria **apenas** a tray e os atalhos globais. Nenhuma janela.
2. O atalho da paleta (padrão `Ctrl+Alt+Space`, configurável em `settings.json`; ver ADR 0006) cria a janela da paleta, que lista as ferramentas do `registry`.
3. Quando o usuário escolhe uma ferramenta, a janela ou overlay dela é criado. A paleta é destruída.
4. Quando a ferramenta fecha, a janela é destruída e os recursos Rust associados (servidor, captura) são liberados (drop).
5. Ferramentas também podem ter **atalho global próprio** (`hotkeys[].default` no manifest, sobrescrito por `settings.hotkeys`; ex.: `Ctrl+Alt+C` para o pick, ADR 0009) e ser acionadas pela tray.

---

## Sistema de plugins (ênfase)

O objetivo é que o usuário crie as próprias ferramentas e as instale sem recompilar o app.

### Regra de ouro
**As ferramentas nativas usam o mesmo contrato dos plugins** (manifest, registry, Core API). A diferença é que elas vêm embutidas no binário e podem ter backend Rust próprio. Isso garante que a API de plugins seja de fato suficiente e evita duas arquiteturas paralelas.

### Formato de um plugin
Um plugin é uma pasta (ou `.zip`/`.ocsplugin`) em `<app_data>/plugins/<id>/`:
```
meu-plugin/
├─ manifest.json
├─ index.html  (+ js/css já buildados)
└─ icon.png
```

`manifest.json`:
```json
{
  "id": "dev.ocs.uuid",
  "name": "UUID Generator",
  "version": "1.0.0",
  "minAppVersion": "0.3.0",
  "description": "Gera UUIDs e copia",
  "icon": "icon.png",
  "commands": [
    { "id": "generate", "title": "Gerar UUID", "mode": "no-view" },
    { "id": "open", "title": "UUID Generator", "mode": "view", "window": { "width": 420, "height": 300 } }
  ],
  "hotkeys": [{ "command": "generate", "default": null }],
  "permissions": ["clipboard:write", "notification"]
}
```

- `mode: "view"`: abre uma janela com a UI do plugin.
- `mode: "no-view"`: executa e fecha. O JS roda numa webview oculta criada para a execução e destruída logo depois. Se o custo disso pesar, avaliar QuickJS embutido.
- `mode: "overlay"` (fase futura): janela fullscreen transparente.

### Core API (`@ocs/sdk`)
É exposta por comandos Tauri e **cada chamada é validada contra as `permissions` do manifest**. Permissões iniciais:
`clipboard:read|write`, `notification`, `screen:capture`, `fs:read|write` (escopo limitado à pasta do plugin e a arquivos escolhidos pelo usuário), `shell:open` (URLs), `process:list|kill`, `net:local-server`, `storage` (KV por plugin), `window` (redimensionar, fechar, always-on-top).

### Regras
- Plugins **não** rodam em background. Nada de processos residentes; eles só existem enquanto um comando está ativo.
- Plugins não executam binários arbitrários na v1.
- A tela "Plugins" tem três abas (ADR 0015): **Loja**, com os plugins oficiais (`plugins/<id>/` no repo, prefixo `ocs.plugin.`, catálogo e zips assinados nas releases); **Instalados**, com os plugins mais as nativas marcadas como "Embutida"; e **Local**, para pasta ou zip de terceiros. Na instalação, o app mostra ao usuário as permissões pedidas.
- Toda ferramenta nova começa pela skill `nova-ferramenta`, que pergunta se ela será nativa ou plugin oficial.
- Versão da API: `apiVersion` no SDK. Quebras de compatibilidade só acontecem em versão major.
- Documentar tudo em `docs/plugins.md`, com um plugin de exemplo funcional em `plugins-examples/`.

---

## Ferramentas nativas iniciais (escopo v1)

| Ferramenta | O que faz | Dificuldade |
|---|---|---|
| **ocs-ports** | Lista portas TCP/UDP em uso com processo/PID; filtro; matar processo | 🟢 Fácil–médio |
| **ocs-pick** | Conta-gotas global com lupa; copia HEX/RGB/HSL; histórico de 10 cores | 🟡 Médio |
| **ocs-pin** | Seleciona área → vira janela flutuante always-on-top; zoom, opacidade, arrastar, fechar com Esc | 🟡 Médio |
| **ocs-share** | Arrasta arquivo → servidor HTTP local temporário + QR code; baixar no celular pela LAN | 🟡 Médio |
| **ocs-ruler** | Overlay pra medir distâncias em px entre dois pontos / caixa | 🟡 Médio (🔴 com auto-detecção de bordas) |
| **ocs-drop** | Prateleira flutuante: arrasta arquivos pra dentro, depois arrasta pra fora em outro lugar | 🟠 Médio–difícil |

Notas por ferramenta:
- **ports:** `netstat2` para os sockets; nome do processo e kill via Win32 em `platform/` (sem `sysinfo`, ADR 0008). Matar um processo de outro usuário pode exigir elevação; nesse caso, mostrar o erro com clareza em vez de pedir admin. Atualização só manual ou enquanto a janela está aberta, **nunca** em background.
- **pick:** capturar o monitor uma única vez (GDI `BitBlt`, ADR 0009) e desenhar a lupa a partir desse frame congelado, o que é mais simples e barato que capturar ao vivo. Cuidar de DPI scaling e de múltiplos monitores (principal fonte de bugs).
- **pin:** compartilha o **overlay de seleção de área** com o pick e o ruler. Fazer esse componente uma vez só (`ui/shared/region-select`). A imagem fica em memória enquanto o pin está aberto e é liberada ao fechar.
- **share:** o servidor (`std::net`, ADR 0010) sobe só quando há um arquivo compartilhado e cai ao fechar ou após um timeout configurável (padrão de 10 min). Usar um token aleatório na URL. O firewall do Windows vai pedir permissão na primeira execução; documentar isso. Detectar o IP da LAN certo quando houver várias interfaces (VPN da empresa!) e permitir escolher.
- **ruler:** a v1 é manual (clique e arraste, mostrando largura e altura, com shift para travar o eixo). Auto-detecção de bordas fica para depois.
- **drop:** arrastar para dentro é simples. **Arrastar para fora** de uma webview até o Explorer/Teams exige drag nativo (crate `drag` / `tauri-plugin-drag`) e é a parte arriscada. Fazer uma prova de conceito antes de construir a UI.

---

## Infra de distribuição

- **Updater:** `tauri-plugin-updater` com releases do GitHub (`latest.json` gerado no CI). Checa ao iniciar (com atraso de ~30 s, para não pesar no boot) e pelo menu da tray. Mostra um prompt com o changelog, baixa, instala e reinicia. **As chaves de assinatura do updater nunca vão para o repo**: ficam em GitHub Secrets.
- **CI:** GitHub Actions com `tauri-action`, disparado por tag `v*`, para build Windows (NSIS/MSI). macOS e Linux depois.
- **Autostart:** `tauri-plugin-autostart`, desligado por padrão, com toggle nas settings e na tray.
- **Single instance:** se uma segunda execução acontecer, ela apenas abre a paleta da instância que já está rodando.
- **Versionamento:** semver e `CHANGELOG.md`.

---

## Roadmap por etapas

Cada etapa termina com medição em `docs/perf.md` e um commit/tag.

0. ✅ **Esqueleto:** Tauri v2, tray, single-instance, settings.json, medição de baseline em idle.
1. ✅ **Distribuição primeiro:** CI com release no GitHub, updater funcionando de ponta a ponta (v0.1.0 → v0.1.1) e autostart.
2. ✅ **Paleta + registry:** launcher com busca fuzzy simples nas ferramentas, atalhos globais configuráveis.
3. ✅ **ocs-ports** (primeira ferramenta, valida o fluxo janela lazy → destruição).
4. ✅ **Overlay de seleção compartilhado**, seguido de **ocs-pick** e **ocs-pin**.
5. ✅ **ocs-share.**
6. ✅ **ocs-ruler** (manual).
7. ✅ **Sistema de plugins:** manifest, loader, permissões, `@ocs/sdk`, tela de plugins e um plugin de exemplo. Migrar as nativas para o mesmo registry, se ainda não estiverem.
8. ✅ **ocs-drop** (depois da prova de conceito do drag-out).
9. ✅ Polimento: tema claro/escuro, onboarding mínimo, docs.
10. ✅ **Loja de plugins oficiais** (ADR 0015). As próximas ferramentas saem de `docs/ideias.md`.
11. ✅ **ocs-ocr** e **ocs-receive** (nativas), **Imagens** e **Print com desfoque** (plugins oficiais) (ADR 0016).
12. ✅ **ocs-note** e **ocs-calc** (nativas; calc na busca da paleta), **Contar texto** e **Maiúsculas e formatos** (plugins oficiais) (ADR 0017).
13. ✅ **ocs-env** (nativa), **JWT**, **Comparar textos** e **Texto para o celular** (plugins oficiais); `qr.svg` na Core API (ADR 0019).

---

## Convenções para o Claude Code

- Responder e comentar em **português**. Código e identificadores em inglês.
- **Economizar tokens:** ler só os arquivos necessários e não reescrever arquivos inteiros quando um edit resolve. RTK é opcional.
- Antes de adicionar uma dependência, justificar o impacto em tamanho e RAM.
- Proibido: polling em background, `setInterval` em janelas escondidas e janelas mantidas vivas "para abrir mais rápido" sem medir antes.
- Todo comando Tauri exposto ao frontend precisa ter checagem de permissão (pensando nos plugins).
- Testes: unitários no Rust para registry, manifest/permissões e settings. Verificação manual guiada para os overlays.
- Ao terminar uma etapa: atualizar o roadmap acima (marcar ✅), `docs/perf.md` e o `CHANGELOG.md`.
- **Commits:** formato `tipo(modulo): resumo` em português, **sem `Co-Authored-By` nem qualquer atribuição ao Claude** (skill `commit`).
- **Memória do projeto:** grandes decisões viram ADR em `docs/decisions/` (skill `decision`). Ler os ADRs antes de contradizê-los. Mapa da pasta em `docs/README.md`.
- **Skills do projeto** (`.claude/skills/`): `commit`, `decision`, `e2e`, `release`, `nova-ferramenta` (sempre pergunta nativa × plugin), `plugin-versao` (bump obrigatório ao mexer em plugin oficial).
- **E2E seletivo (ADR 0018):** `pnpm e2e` roda só as specs pendentes por hash (`e2e/impact.json`, `e2e/status.json`). Avisar o usuário antes de rodar e2e local (mouse quebra specs de ponteiro).
