# 0007 — Abertura da paleta: moldura imediata, conteúdo em ~330 ms

- **Status:** Aceita
- **Data:** 2026-12-12
- **Etapa do roadmap:** 2
- **Relacionada:** [0002](0002-janelas-lazy-destruidas.md) (que pedia novo ADR se a abertura passasse de 150 ms)

## Contexto
Meta do CLAUDE.md: paleta visível < 150 ms após o atalho. Medição da etapa 2 (release, 5 aberturas): **319–376 ms** do pedido até a página carregada. Quebra: ~290–340 ms dentro do `build()` da janela (WebView2 sobe do zero, porque o processo do navegador morre quando a paleta fecha, ADR 0002) e só ~25–35 ms de página. Otimizar o frontend não resolve.

## Decisão
- **Aceitar ~330 ms para o conteúdo** e manter custo zero em idle.
- **A janela nasce visível** com o fundo escuro do tema (`background_color`), em vez de nascer invisível e aparecer no fim do carregamento. Medido: a moldura fica visível em **~6 ms** (antes ~325 ms) e, amostrando pixels da tela, ela passa direto do fundo da área de trabalho para escuro, sem flash branco.
- Fecha ao perder o foco só depois do primeiro `Focused(true)` (ignora eventos da criação).
- Princípio 3 do CLAUDE.md revisado: moldura < 150 ms, conteúdo ≤ ~350 ms enquanto o WebView2 for a UI.

## Alternativas consideradas
- **Paleta nativa (Win32), sem WebView2** — < 50 ms provável, mas a paleta passa a ter outra tecnologia de UI, a manter e refazer para macOS/Linux. Reavaliar numa etapa futura se os ~330 ms incomodarem no uso diário.
- **WebView2 sempre aquecido em segundo plano** — quase instantâneo, mas ~100 MB+ de RAM em idle: viola o princípio 1.
- **Nascer invisível e aparecer no fim do carregamento** (versão anterior desta etapa) — sem flash, mas o usuário espera ~330 ms sem nenhum retorno visual.

## Consequências
- Positivas: retorno visual imediato no atalho; idle segue em ~2,8 MB.
- Negativas: teclas digitadas nos ~300 ms antes da página carregar se perdem; a paleta mostra um retângulo escuro vazio por esse tempo.
- Custo em idle: nenhum.
- Como reverter: `.visible(false)` + `show()` no `PageLoadEvent::Finished` em `core/windows.rs`.
