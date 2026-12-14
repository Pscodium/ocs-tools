# Changelog

Todas as mudanças relevantes do OCS Tools. Formato baseado em [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/) e versionamento [SemVer](https://semver.org/lang/pt-BR/).

## [Não lançado]

## [0.14.0] — 2026-12-14

### Adicionado
- **Variáveis de ambiente**: lista e busca as variáveis do usuário e do sistema, copia nome ou valor e abre o PATH (e outras listas) em linhas, destacando entradas repetidas.
- Plugin oficial **JWT**: decodifica header e payload, mostra expiração e datas legíveis e avisa se o token expirou. Tudo local.
- Plugin oficial **Comparar textos**: diff lado a lado com destaque das palavras trocadas; ignora maiúsculas ou espaços e copia o diff.
- Plugin oficial **Texto para o celular**: mostra texto, link ou dados de Wi-Fi como QR code para abrir pela câmera, sem rede.
- Plugins podem gerar QR code (`ocs.qr.svg`), sem permissão.

## [0.13.1] — 2026-12-14

### Corrigido
- O aviso de atualização mostra as novidades como texto limpo, sem os símbolos de formatação (`###`, `-`, `**`).

## [0.13.0] — 2026-12-14

### Alterado
- Releases mais leves: a loja só baixa de novo os plugins oficiais que mudaram de versão.

## [0.12.0] — 2026-12-14

### Adicionado
- **Calculadora** direto na paleta: digite uma conta na busca (`2*(3+4)`, `200 + 10%`, `24px em rem`, `1.5 GB em MB`, `255 em hex`) e Enter copia o resultado. Também abre numa janela com histórico.
- **Nota rápida** (`Ctrl+Alt+N`): um post-it que fica por cima das outras janelas e salva sozinho enquanto você digita.
- Plugin oficial **Contar texto**: caracteres, palavras, linhas, frases, bytes e tempo de leitura e de fala do texto copiado.
- Plugin oficial **Maiúsculas e formatos**: converte para camelCase, PascalCase, snake_case, kebab-case, CONSTANTE, Título, frase, slug e outros; clique copia.
- Plugins podem fixar a própria janela por cima das outras (`win.setAlwaysOnTop`).

## [0.11.0] — 2026-12-13

### Adicionado
- Plugin oficial **Captura com anotação** (`Ctrl+Alt+S`): captura uma área ou a tela inteira (Enter), anota com seta, retângulo, caneta, marca-texto, texto e desfoque, e copia ou salva em PNG.
- Plugin oficial **Gerador de ids**: UUID v4 e v7, ULID e nanoid, um ou em lote. Tem um comando que gera e copia direto, com atalho opcional.
- Plugin oficial **Codificar / decodificar**: Base64, Base64 URL, URL, HTML, hex e `\u` escape, nos dois sentidos, com palpite do formato ao colar.
- Plugin oficial **JSON**: formata, minifica, ordena chaves, aponta o erro por linha e coluna e consulta por caminho (`users[*].name`). Tem um comando que formata o JSON do clipboard no lugar.
- Plugin oficial **Data e hora**: timestamp Unix ⇄ data, vários fusos, contas como `agora + 3h` e um comando que copia o timestamp atual.

## [0.10.0] — 2026-12-13

### Adicionado
- **Loja de plugins**: a janela de plugins abre na aba **Loja**, com os plugins oficiais gratuitos, busca e instalação com um clique (as permissões continuam sendo mostradas antes). Pacotes assinados e conferidos antes de instalar. A loja só é consultada com a janela aberta.
- Aba **Instalados**: plugins com o selo Oficial ou Externo, e as ferramentas embutidas.
- Aba **Local**: instalação por pasta ou .zip de plugins de terceiros, como antes.
- **Copiar texto da tela (ocs-ocr)**, `Ctrl+Alt+O`: selecione uma área e o texto é reconhecido pelo OCR do próprio Windows e copiado, com um cartão para conferir e editar.
- **Receber do celular (ocs-receive)**: QR code que abre uma página no celular para enviar arquivos ao PC pela rede local. Salva em Downloads (ou na pasta escolhida), nunca sobrescreve, e o servidor cai ao fechar a janela ou no tempo limite.
- Plugins oficiais **Imagens** (redimensionar, converter para PNG/JPEG/WebP, comprimir e remover EXIF/GPS) e **Print com desfoque** (esconder dados com desfoque ou pixelização antes de copiar um print).
- Plugins: copiar imagem (`clipboard.writeImage`), salvar arquivo pelo "Salvar como" nativo (`fs.save`) e receber arquivos arrastados para a janela.

## [0.9.0] — 2026-12-13

### Adicionado
- **Tema**: menu da bandeja → Tema → Seguir o Windows, Claro ou Escuro. Vale para todas as janelas, inclusive as de plugins, e troca na hora.
- **Boas-vindas**: na primeira execução depois de instalar, a paleta abre sozinha uma vez mostrando o atalho e onde o app fica.
- README com instalação, atalhos, ferramentas e configurações.

### Corrigido
- Com o Windows no modo claro, as janelas não piscam mais escuras ao abrir.

## [0.8.0] — 2026-12-13

### Adicionado
- **Prateleira (ocs-drop)**: janela flutuante para onde se arrastam arquivos e pastas e de onde eles são arrastados depois para o Explorer, o Teams, o navegador etc. Seleção com Ctrl/Shift, arrastar todos de uma vez, Delete remove. Arrastar para fora copia (ou cria atalho), nunca move. Fechar a janela esvazia a prateleira.

## [0.7.0] — 2026-12-13

### Adicionado
- **Plugins**: ferramentas instaláveis sem atualizar o app (HTML/JS com manifest). Comandos com janela, sem janela (rodam e somem) ou overlay; cada acesso à área de transferência, armazenamento, tela, links e janela é checado contra as permissões declaradas. Plugins não acessam a rede. Guia em `docs/plugins.md`.
- **Gerenciar plugins** na paleta: instalar de uma pasta ou `.zip` (mostra as permissões pedidas antes), remover e abrir a pasta de plugins.
- Plugin de exemplo **UUID** em `plugins-examples/uuid`.
- `ocs-tools.exe --open=<ferramenta>/<comando>` roda um comando específico.

## [0.6.0] — 2026-12-12

### Adicionado
- **Régua** ("Medir na tela" na paleta ou `Ctrl+Alt+R`): congela a tela e mede em pixels reais. Arraste para medir uma distância (mostra o comprimento e a largura × altura); Tab alterna para caixa (largura × altura); Shift trava na horizontal ou vertical; setas ajustam a ponta 1 px (Shift: 10); Enter copia a medida; Esc sai.

## [0.5.0] — 2026-12-12

### Adicionado
- **Compartilhar na rede** ("Compartilhar arquivo na rede" na paleta): arraste arquivos para a janela (ou escolha pelo seletor) e baixe no celular lendo o QR code, pela rede local. O link tem um código aleatório, o servidor só fica no ar enquanto houver arquivo na lista e cai ao fechar a janela ou depois de 10 minutos (configurável em `shareTimeoutMinutes`; dá para renovar). Escolha da rede quando houver VPN ou vários adaptadores, contador de downloads e botão para copiar o link.
- Atalhos visíveis na paleta, ao lado de cada comando. **Botão direito** num comando abre o editor: pressione a nova combinação e Enter; também dá para remover ou restaurar o padrão. Vale na hora, sem reiniciar.

### Corrigido
- Com a paleta aberta, o conta-gotas e o fixar na tela mostravam a paleta meio apagada no fundo da captura. Agora ela some na hora antes da captura, inclusive quando o atalho global é usado com ela aberta.

## [0.4.1] — 2026-12-12

### Corrigido
- Build de publicação da 0.4.0, que falhou no CI. Esta é a primeira versão publicada com o Conta-gotas e o Fixar na tela (novidades listadas na 0.4.0).

## [0.4.0] — 2026-12-12

### Adicionado
- **Conta-gotas** ("Pegar cor da tela" na paleta ou `Ctrl+Alt+C`): congela o monitor do cursor e mostra uma lupa com a cor do pixel. Clique ou Enter copia em HEX, RGB ou HSL (Tab troca o formato, que fica salvo); setas ajustam 1 px (Shift: 10). Histórico das 10 últimas cores no canto da tela, clicável.
- **Fixar na tela** ("Fixar área da tela" na paleta ou `Ctrl+Alt+P`): arraste para escolher uma área (Shift deixa quadrada) e ela vira uma janela flutuante sempre por cima. Arrastar move, roda do mouse dá zoom, Ctrl+roda muda a opacidade, `0` volta a 100% e Esc fecha. Vários pins ao mesmo tempo.
- Atalhos das ferramentas configuráveis em `settings.json` (`"hotkeys": { "dev.ocs.pick/pick": "Ctrl+Shift+X" }`; `""` desliga).

### Corrigido
- A comunicação entre as janelas e o app usava um caminho lento de reserva por causa da política de segurança do conteúdo; agora usa o canal direto (o frame da tela chega em ~70 ms em vez de ~4,6 s).

## [0.3.0] — 2026-12-12

### Adicionado
- Ferramenta **Portas** ("Portas em uso" na paleta): lista portas TCP/UDP com processo e PID, filtro por porta, PID, processo ou endereço, opção de mostrar só portas em escuta e botão para encerrar o processo (com confirmação). Atualiza com F5 ou ao voltar para a janela; Esc fecha.
- Encerrar processo do sistema ou de outro usuário mostra uma mensagem clara em vez de pedir permissão de administrador.

## [0.2.0] — 2026-12-12

### Adicionado
- Atalho global `Ctrl+Alt+Space` para abrir e fechar a paleta, configurável em `settings.json` (o menu da bandeja mostra o atalho ativo).
- Paleta com busca: digite parte do nome (sem precisar de acentos), navegue com as setas e execute com Enter ou clique.
- Comandos na paleta: "Procurar atualizações", "Abrir arquivo de configurações" e "Sair do OCS Tools".

### Alterado
- O atalho padrão deixou de ser `Alt+Space`, que conflita com o menu de janela do Windows. Configurações antigas são migradas automaticamente.
- A paleta aparece imediatamente ao apertar o atalho, já com o fundo escuro, sem piscar em branco.

### Corrigido
- A atualização automática podia falhar com "403 Forbidden" ao baixar a nova versão em redes com muitos acessos ao GitHub.

## [0.1.1] — 2026-12-12

### Desempenho
- A paleta carrega cerca de 30% menos JavaScript ao abrir (35 KB em vez de 50 KB).

## [0.1.0] — 2026-12-11

Primeira versão: a base do app em segundo plano, com atualização automática.

### Adicionado
- Ícone na bandeja com menu "Abrir paleta" e "Sair"; o app roda em segundo plano sem nenhuma janela aberta.
- Instância única: abrir o app de novo abre a paleta da instância que já está rodando.
- Paleta inicial (ainda sem ferramentas), que fecha com Esc ou ao perder o foco.
- Configurações salvas em `settings.json` na pasta de configuração do usuário.
- Argumento `--open palette` para abrir a paleta pela linha de comando.
- Atualização automática: o app procura nova versão ~30 s após iniciar e pelo menu "Procurar atualizações" da bandeja, mostra o changelog e atualiza com um clique.
- Opção "Iniciar com o Windows" no menu da bandeja (desligada por padrão).
- Versão atual exibida no menu da bandeja.

[Não lançado]: https://github.com/Pscodium/ocs-tools/compare/v0.14.0...HEAD
[0.14.0]: https://github.com/Pscodium/ocs-tools/compare/v0.13.1...v0.14.0
[0.13.1]: https://github.com/Pscodium/ocs-tools/compare/v0.13.0...v0.13.1
[0.13.0]: https://github.com/Pscodium/ocs-tools/compare/v0.12.0...v0.13.0
[0.12.0]: https://github.com/Pscodium/ocs-tools/compare/v0.11.0...v0.12.0
[0.11.0]: https://github.com/Pscodium/ocs-tools/compare/v0.10.0...v0.11.0
[0.10.0]: https://github.com/Pscodium/ocs-tools/compare/v0.9.0...v0.10.0
[0.9.0]: https://github.com/Pscodium/ocs-tools/compare/v0.8.0...v0.9.0
[0.8.0]: https://github.com/Pscodium/ocs-tools/compare/v0.7.0...v0.8.0
[0.7.0]: https://github.com/Pscodium/ocs-tools/compare/v0.6.0...v0.7.0
[0.6.0]: https://github.com/Pscodium/ocs-tools/compare/v0.5.0...v0.6.0
[0.5.0]: https://github.com/Pscodium/ocs-tools/compare/v0.4.1...v0.5.0
[0.4.1]: https://github.com/Pscodium/ocs-tools/compare/v0.4.0...v0.4.1
[0.4.0]: https://github.com/Pscodium/ocs-tools/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/Pscodium/ocs-tools/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/Pscodium/ocs-tools/compare/v0.1.1...v0.2.0
[0.1.1]: https://github.com/Pscodium/ocs-tools/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/Pscodium/ocs-tools/releases/tag/v0.1.0
