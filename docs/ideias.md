# Ideias de ferramentas

Banco de ideias para próximas ferramentas (nativas ou plugins). Nada aqui está aprovado: cada item precisa ser decidido em conjunto antes de entrar no roadmap.

Todas as ideias seguem os princípios do `CLAUDE.md`: **custo zero em idle**, tudo lazy e nada de polling. Cada item responde à pergunta "custa algo quando não está em uso?".

Feitas: **ocs-ocr**, **ocs-receive**, **ocs-note** e **ocs-calc** (nativas); **ocs-img**, **ocs-blur**, **ocs-snap**, **ocs-encode**, **ocs-uuid**, **ocs-json**, **ocs-time**, **ocs-count** e **ocs-case** (plugins oficiais, na Loja).

Legenda:
- **Tipo (sugestão):** 🔌 cabe como plugin oficial (só Core API, vai para a Loja) · 🦀 precisa de backend Rust nativo. A decisão final é sempre do usuário (skill `nova-ferramenta`).
- **Dificuldade:** 🟢 fácil · 🟡 médio · 🟠 médio–difícil · 🔴 difícil
- **Reuso:** componente que já existe e pode ser aproveitado

---

## 1. Tela e imagem (reaproveitam o overlay de seleção)

| Ferramenta | O que faz | Tipo | Dif. | Reuso |
|---|---|---|---|---|
| **ocs-ocr** ✅ nativa | Seleciona área → extrai texto e copia. Usa `Windows.Media.Ocr` (já vem no Windows, sem modelo embutido) | 🦀 | 🟡 | region-select, captura GDI |
| **ocs-snap** ✅ plugin oficial | Captura área/janela/tela → copia, salva ou abre anotação rápida (seta, retângulo, blur, texto) | 🦀 | 🟡 | region-select, pin |
| **ocs-qr-read** | Seleciona área com QR code na tela → decodifica e copia o texto/URL | 🦀 | 🟡 | region-select |
| **ocs-contrast** | Pega duas cores (texto/fundo) e mostra razão de contraste WCAG (AA/AAA) | 🔌 | 🟢 | pick |
| **ocs-palette** | Seleciona área → extrai as N cores dominantes (k-means simples) | 🦀 | 🟡 | region-select |
| **ocs-grid** | Overlay com grade/colunas configuráveis (8px, 12 colunas) para checar alinhamento de layout | 🦀 | 🟢 | overlay do ruler |
| **ocs-compare** | Pin semitransparente com modo "diferença" sobre a tela (pixel-perfect contra um mockup) | 🦀 | 🟡 | pin |
| **ocs-blur** ✅ plugin oficial | Seleciona área → copia imagem com blur/pixelização (esconder dados sensíveis antes de mandar print) | 🦀 | 🟢 | region-select |
| **ocs-img** ✅ plugin oficial | Arrasta imagem → redimensiona, converte (PNG/JPG/WebP), comprime, remove EXIF | 🦀 | 🟡 | drop (drag-in/out) |

## 2. Desenvolvimento

| Ferramenta | O que faz | Tipo | Dif. | Reuso |
|---|---|---|---|---|
| **ocs-json** ✅ plugin oficial | Cola JSON → formata, valida, minifica, consulta por caminho (`a.b[0]`) | 🔌 | 🟢 | — |
| **ocs-jwt** ✅ plugin oficial | Decodifica JWT (header/payload/expiração legível). Nunca envia nada pra fora | 🔌 | 🟢 | — |
| **ocs-encode** ✅ plugin oficial | Base64, URL encode, HTML entities, hex, ida e volta | 🔌 | 🟢 | — |
| **ocs-hash** | Hash de texto ou arquivo arrastado (MD5, SHA-1, SHA-256); compara com hash esperado | 🦀 | 🟢 | drop |
| **ocs-uuid** ✅ plugin oficial | Gera UUID v4/v7, ULID, nanoid; copia direto (comando no-view) | 🔌 | 🟢 | plugin de exemplo |
| **ocs-time** ✅ plugin oficial | Timestamp Unix ⇄ data, fusos horários, "daqui a 3h em UTC" | 🔌 | 🟢 | — |
| **ocs-regex** | Testa regex com destaque dos matches e grupos | 🔌 | 🟢 | — |
| **ocs-diff** ✅ plugin oficial | Cola dois textos → diff lado a lado | 🔌 | 🟡 | — |
| **ocs-cron** | Explica expressão cron em português e mostra próximas execuções | 🔌 | 🟢 | — |
| **ocs-case** ✅ plugin oficial | Converte texto: camelCase, snake_case, kebab, UPPER, Title, slug | 🔌 | 🟢 | — |
| **ocs-lorem** | Gera lorem ipsum, nomes, CPF/CNPJ válidos de teste, e-mails fake | 🔌 | 🟢 | — |
| **ocs-env** ✅ nativa | Lista/busca variáveis de ambiente do usuário e do sistema; copia valor; mostra PATH quebrado em linhas | 🦀 | 🟢 | — |
| **ocs-hosts** | Edita o arquivo `hosts` com toggle por linha (pede elevação só na hora de salvar) | 🦀 | 🟡 | — |
| **ocs-http** | Cliente HTTP mínimo (método, headers, body) para testar endpoint rápido | 🔌 | 🟡 | — |

## 3. Rede e sistema (família do ocs-ports)

| Ferramenta | O que faz | Tipo | Dif. | Reuso |
|---|---|---|---|---|
| **ocs-ip** | Mostra IPs locais por interface, IP público (sob demanda), gateway, DNS; copia | 🦀 | 🟢 | `local-ip-address` do share |
| **ocs-ping** | Ping/traceroute/DNS lookup enquanto a janela está aberta | 🦀 | 🟡 | — |
| **ocs-proc** | Lista processos por RAM/CPU (snapshot manual, sem auto-refresh em background) e mata | 🦀 | 🟡 | Win32 do ports |
| **ocs-lock** | "Quem está travando este arquivo?" Arrasta arquivo → mostra processo que segura o handle (Restart Manager API) | 🦀 | 🟡 | kill do ports |
| **ocs-wifi** | Mostra senha da rede Wi-Fi atual/salvas + QR code para conectar o celular | 🦀 | 🟢 | `qrcode` do share |
| **ocs-awake** | Impede o PC de dormir por X min ou até desligar (`SetThreadExecutionState`, sem timer ativo) | 🦀 | 🟢 | tray |
| **ocs-space** | Arrasta pasta → mostra o que ocupa espaço (árvore/treemap), escaneando só sob demanda | 🦀 | 🟠 | — |

## 4. Arquivos e transferência

| Ferramenta | O que faz | Tipo | Dif. | Reuso |
|---|---|---|---|---|
| **ocs-receive** ✅ nativa | Inverso do share: celular envia arquivo para o PC pela LAN via QR code | 🦀 | 🟡 | servidor `std::net` do share |
| **ocs-text-share** ✅ plugin oficial (`ocs.plugin.textshare`, QR pela Core API `qr.svg`) | Compartilha texto/link (não arquivo) com o celular via QR, sem servidor se couber no QR | 🔌 | 🟢 | share |
| **ocs-rename** | Renomeação em lote com preview (find/replace, regex, numeração) | 🦀 | 🟡 | drop |
| **ocs-path** | Arrasta arquivo → copia caminho em vários formatos (Windows, `/`, WSL, `file://`, escapado) | 🔌 | 🟢 | drop |

## 5. Texto e clipboard

| Ferramenta | O que faz | Tipo | Dif. | Reuso |
|---|---|---|---|---|
| **ocs-snippets** | Trechos de texto salvos, busca na paleta e cola. Sem expansão automática (exigiria hook de teclado) | 🔌 | 🟢 | storage KV |
| **ocs-clean** | Limpa o clipboard: remove formatação, espaços extras, quebras, aspas tortas | 🔌 | 🟢 | comando no-view |
| **ocs-count** ✅ plugin oficial | Conta caracteres, palavras, linhas e tempo de leitura do texto copiado | 🔌 | 🟢 | — |
| **ocs-calc** ✅ nativa | Calculadora direto na paleta (expressões, unidades, conversão px↔rem, bytes) | 🔌 | 🟡 | paleta |

## 6. Produtividade leve

| Ferramenta | O que faz | Tipo | Dif. | Reuso |
|---|---|---|---|---|
| **ocs-timer** | Timer/pomodoro. **Atenção:** o agendamento precisa ser one-shot no Rust (thread dormindo até o alvo), nunca tick por segundo. Janela só quando aberta | 🦀 | 🟡 | notification |
| **ocs-note** ✅ nativa | Nota rápida flutuante always-on-top (tipo post-it), salva em arquivo ao fechar | 🔌 | 🟢 | pin (janela flutuante) |
| **ocs-window** | Ações na janela ativa: sempre no topo, opacidade, centralizar, tamanho fixo (1280×720 para gravar) | 🦀 | 🟡 | — |
| **ocs-type** | Digita o texto do clipboard como teclas (para campos que bloqueiam colar, VMs, RDP) | 🦀 | 🟢 | — |

---

## Sugestões de prioridade

Mais valor com menos risco, reaproveitando o que já existe:

1. ~~**ocs-ocr**~~ ✅ alto uso diário, reusa region-select, OCR nativo do Windows sem dependência pesada.
2. ~~**ocs-json / ocs-encode / ocs-uuid / ocs-jwt**~~ ✅: bons candidatos a **plugins** de exemplo, provando que a Core API basta.
3. ~~**ocs-receive**~~ ✅ fecha o ciclo do share com pouco código novo.
4. **ocs-lock**: problema real no Windows, mesma família do ports.
5. ~~**ocs-snap**~~ ✅ completa o trio pick/pin/ruler.

## Ideias descartadas de cara (ferem os princípios)

- **Histórico de clipboard**: exige listener permanente; já existe o ocs-clipboard.
- **Expansor de texto automático**: exige hook global de teclado sempre ativo.
- **Monitor de CPU/RAM na tray**: exige polling contínuo.
- **Launcher de apps/busca de arquivos**: fora de escopo (indexação).
- **Lembretes recorrentes**: exigiriam processo agendado; melhor deixar para o Agendador do Windows.
