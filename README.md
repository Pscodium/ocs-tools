# OCS Tools

Caixa de ferramentas pequena para o Windows que fica na bandeja do sistema. Um atalho abre uma paleta de comandos e dela saem ferramentas do dia a dia: conta-gotas, régua, fixar recorte na tela, portas em uso, compartilhar arquivo com o celular e uma prateleira de arquivos.

Enquanto nada está aberto, o app não gasta quase nada: só o ícone na bandeja, sem janelas escondidas e sem nada rodando em segundo plano (cerca de 3 MB de RAM e 0% de CPU).

## Instalar
1. Baixe o `OCS Tools_x.y.z_x64-setup.exe` da [última release](https://github.com/Pscodium/ocs-tools/releases/latest).
2. Rode o instalador. Não precisa de administrador.
3. Na primeira vez, a paleta abre sozinha com uma dica do atalho.

Requisitos: Windows 10 ou 11 (o WebView2 já vem no sistema).

O app se atualiza sozinho: ele procura versão nova cerca de 30 segundos depois de abrir e pergunta antes de instalar. Também dá para procurar pelo menu da bandeja.

## Usar
- **`Ctrl+Alt+Space`** abre a paleta de qualquer lugar. Digite para buscar, Enter para abrir, Esc para fechar.
- Clicar no ícone da bandeja também abre a paleta.
- **Botão direito num item da paleta** muda o atalho global dele (ou remove).

### Ferramentas
| Na paleta | Atalho | O que faz |
|---|---|---|
| Pegar cor da tela | `Ctrl+Alt+C` | Conta-gotas com lupa. Clique copia a cor; Tab alterna HEX/RGB/HSL; guarda as 10 últimas. |
| Medir na tela | `Ctrl+Alt+R` | Régua: arraste para medir em pixels; Tab mede caixa; Shift trava o eixo; Enter copia. |
| Fixar área da tela | `Ctrl+Alt+P` | Recorta uma área e deixa flutuando por cima de tudo. Roda = zoom, Ctrl+roda = opacidade, Esc fecha. |
| Copiar texto da tela (OCR) | `Ctrl+Alt+O` | Selecione uma área: o texto é reconhecido pelo OCR do Windows e copiado. Dá para conferir e editar antes de fechar. |
| Portas em uso | — | Lista portas TCP/UDP com o programa e o PID; filtra e encerra o processo. |
| Compartilhar arquivo na rede | — | Arraste arquivos e baixe no celular pelo QR code, na mesma rede Wi-Fi. O link expira em 10 minutos. |
| Receber do celular | — | Mostra um QR code; no celular, escolha os arquivos e eles caem na pasta Downloads (ou na que você escolher). |
| Prateleira de arquivos | — | Janela flutuante: arraste arquivos para dentro e, depois, de dentro para outra pasta, o Teams ou o navegador. |
| Nota rápida | `Ctrl+Alt+N` | Post-it que fica por cima das janelas e salva sozinho (o 📌 solta). |
| Calculadora | — | Digite a conta direto na busca da paleta (`2*(3+4)`, `24px em rem`, `1.5 GB em MB`, `255 em hex`) e Enter copia; ou abra a janela com histórico. |
| Gerenciar plugins | — | Loja de plugins oficiais, instalados e instalação local. |

Plugins oficiais na Loja:

| Plugin | O que faz |
|---|---|
| Captura com anotação (`Ctrl+Alt+S`) | Área ou tela inteira; seta, retângulo, caneta, marca-texto, texto e desfoque; copia ou salva PNG. |
| Print com desfoque | Seleciona uma área, esconde dados com desfoque ou pixelização e copia a imagem. |
| Imagens | Redimensiona, converte para PNG/JPEG/WebP, comprime e remove EXIF. |
| Gerador de ids | UUID v4/v7, ULID, nanoid; atalho opcional que gera e copia. |
| Codificar / decodificar | Base64, URL, HTML, hex, `\u` escape. |
| JSON | Formata, valida (linha e coluna do erro), minifica e consulta por caminho. |
| Data e hora | Timestamp ⇄ data, fusos, contas como `agora + 3h`. |
| Contar texto | Caracteres, palavras, linhas, frases, bytes, tempo de leitura e de fala. |
| Maiúsculas e formatos | camelCase, PascalCase, snake_case, kebab-case, CONSTANTE, Título, slug… |

Fechar uma ferramenta libera tudo o que ela usava (memória, servidor, capturas).

### Compartilhar e receber na rede: firewall
Na primeira vez que você compartilha um arquivo, o Windows pergunta se o OCS Tools pode receber conexões. Permita em **redes privadas**: é assim que o celular consegue baixar. Com VPN ligada, confira na janela se a rede escolhida é a da sua casa ou do escritório, não a da VPN.

## Menu da bandeja
- **Abrir paleta**
- **Iniciar com o Windows** (desligado por padrão)
- **Tema**: Seguir o Windows, Claro ou Escuro
- **Procurar atualizações**
- **Sair**

## Configurações
Ficam em `%APPDATA%\dev.ocs.tools\settings.json`. Na paleta, "Abrir arquivo de configurações" mostra o arquivo no Explorer. Campos:

| Campo | Padrão | Para quê |
|---|---|---|
| `paletteHotkey` | `"Ctrl+Alt+Space"` | Atalho da paleta |
| `hotkeys` | `{}` | Atalhos das ferramentas (`"dev.ocs.pick/pick": "Ctrl+Alt+C"`; `""` desliga). Mais fácil mudar pela paleta. |
| `autostart` | `false` | Iniciar com o Windows |
| `theme` | `"system"` | `"system"`, `"light"` ou `"dark"` |
| `shareTimeoutMinutes` | `10` | Minutos até o compartilhamento expirar |

Mudanças feitas direto no arquivo valem na próxima vez que o app abrir.

## Plugins
A janela **Plugins** (paleta → "Gerenciar plugins") tem uma **Loja** com plugins oficiais gratuitos, que se instalam com um clique. Plugins de terceiros entram pela aba **Local**.

Dá para criar suas próprias ferramentas em HTML/JS e instalar sem recompilar o app. Cada plugin declara as permissões que usa e o app mostra essas permissões antes de instalar. Guia: [docs/plugins.md](docs/plugins.md). Exemplo: [plugins-examples/uuid](plugins-examples/uuid).

## Desenvolvimento
Rust + Tauri v2 com Svelte 5. Princípios, arquitetura e roteiro em [CLAUDE.md](CLAUDE.md); decisões, medições e testes em [docs/](docs/README.md).

```bash
pnpm install
pnpm tauri dev        # app em modo dev
pnpm e2e              # testes ponta a ponta (ver docs/testing.md)
```

## Licença
MIT.
