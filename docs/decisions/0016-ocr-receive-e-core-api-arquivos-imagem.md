# 0016 — ocs-ocr e ocs-receive nativos; Core API ganha imagem no clipboard, `fs.save` e drop de arquivos

- **Status:** Aceita
- **Data:** 2026-12-13
- **Etapa do roadmap:** 11 (ferramentas de `docs/ideias.md`)
- **Relacionada:** [0009](0009-overlays-captura-gdi-e-frame-por-ipc-binario.md), [0010](0010-share-servidor-std-sem-axum.md), [0012](0012-sistema-de-plugins.md), [0015](0015-loja-de-plugins-oficiais.md)

## Contexto
O usuário escolheu quatro ideias e decidiu o tipo de cada uma (skill `nova-ferramenta`): OCR e receive como nativas, Imagens e Print com desfoque como plugins oficiais. Os plugins precisavam de três coisas que a Core API não tinha: copiar imagem, salvar arquivo e receber arquivo arrastado.

## Decisão
**OCR pelo `Windows.Media.Ocr` via a crate `windows` (já no binário pelo Tauri, só com features WinRT a mais); receive como servidor `std::net` irmão do share; Core API estendida sem permissão nova.**
- **ocs-ocr** (`dev.ocs.ocr`, overlay, `Ctrl+Alt+O`): mesma captura congelada do pin; o Rust recorta, amplia 2× se a área for pequena (texto de interface) e roda o OCR com os idiomas do perfil do Windows em `spawn_blocking`. Copia e mostra um cartão editável. Sem modelo embutido.
- **ocs-receive** (`dev.ocs.receive`): ao abrir, sobe o servidor (token de 128 bits, timeout do share, renovado a cada envio). `GET /<token>/` serve uma página de envio; `PUT /<token>/upload?name=` grava em `.<nome>.part` e renomeia. O nome passa pelo mesmo `safe_name` (só o último segmento, sem caracteres proibidos), sem sobrescrever (`nome (1).ext`), com limite de 8 GB por arquivo. A pasta é Downloads ou a escolhida por seletor nativo (`settings.receiveDir`). Cai ao fechar a janela.
- **Core API:**
  - `clipboard.writeImage` (`clipboard:write`): RGBA no mesmo formato binário do `screen.frame`, gravado como `CF_DIB` 32 bpp.
  - `fs.save(nome, dados)` (`fs:write`): "Salvar como" nativo; o plugin não escolhe nem vê o caminho; corpo binário do IPC, até 512 MB.
  - **Ler arquivos sem permissão:** janelas de plugin desligam o drag-drop nativo do Tauri, então o JS recebe `File` de drag-drop HTML ou de `<input type="file">`. É sempre um gesto do usuário e só entrega o conteúdo. `fs:read` continua reservada.
- **Plugins oficiais** `ocs.plugin.img` e `ocs.plugin.blur` em `plugins/`, só com Canvas e Core API, `minAppVersion` 0.10.0.

## Alternativas consideradas
- **OCR com Tesseract/ONNX embutido:** dezenas de MB e RAM alta. O OCR do Windows é grátis em tamanho.
- **WinRT por FFI escrito à mão:** é muito código de vtable; a crate `windows` já está no grafo do Tauri.
- **Receive como plugin:** exigiria estender `net:local-server` para upload e gravação em disco, com mais superfície para terceiros. Fica nativo.
- **Upload multipart:** o parser seria maior e mais frágil. O `PUT` com corpo cru, um arquivo por requisição, é suficiente para a página que nós mesmos servimos.
- **Imagens nativo com a crate `image`:** +1–2 MB. O Canvas resolve PNG, JPEG e WebP, e reencodar já remove o EXIF.

## Consequências
- Positivas: OCR offline e multilíngue sem custo de tamanho; dá para mandar arquivos do celular para o PC; plugins conseguem gerar imagens e arquivos.
- Negativas / custos: +100 KB no binário (5,85 → 5,96 MB). O OCR depende de um idioma com OCR instalado no Windows (o erro explica). O receive abre uma porta na LAN enquanto a janela está aberta, com o mesmo aviso de firewall do share. Plugins com `fs:write` podem gravar onde o usuário confirmar.
- Custo em idle: **nenhum**. Nenhuma thread, servidor ou frame sem janela aberta; o OCR só existe durante o reconhecimento.
- Como reverter: remover os manifests `ocr.json` e `receive.json` e os módulos; a Core API nova é aditiva (sem quebra de `apiVersion`).
