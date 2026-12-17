# M0006 — Shell, navegação e sistema visual

**Status:** DONE — 6/6 critérios de aceitação PASS; PR #11 integrada à `main`.  
**Código de referência:** `apps/capri-desktop/src/lib.rs`.  
**Merge commit:** `f1e99da59acdb3cb46e9afe0501bc54f61968aa8`.

## Estrutura do shell

Janela GPUI com sidebar de navegação, barra contextual e área principal flexível. A sidebar mede 252 px; a janela inicial configurada é 1200×800 px e o mínimo nativo 760×520 px. Navegação e conteúdo têm rolagens independentes. Rotas de missões futuras são apresentadas como planejadas e sem serviço funcional.

## Catálogo

| Grupo | Área | Missão responsável | Estado na M0006 |
|---|---|---|---|
| Workspace | Visão geral | M0006 | Disponível |
| Workspace | Conversas | M0008 | Planejada |
| Integrações | Provedores | M0007 | Planejada |
| Capacidades | Ferramentas | M0009 | Planejada |
| Capacidades | Skills | M0010 | Planejada |
| Capacidades | Agentes | M0011 | Planejada |
| Capacidades | Computer Use | M0013/M0014 | Planejada |
| Sistema | Painel operacional | M0015 | Planejada |

A M0006 não implementa serviços dessas rotas. Não há operações fictícias nem chamadas de rede/arquivo no render path.

## Layout, semântica e teclado

- Sidebar de 252 px com navegação rolável; área principal com rolagem independente.
- Cartões da Visão geral refluem conforme o espaço disponível.
- Raiz: Role Application e nome Capri.
- Navegação: Role Navigation; conteúdo: Role Main; contexto: Role Complementary.
- Itens: Role Button, FocusHandle, tab stop, IDs estáveis, rótulos acessíveis.
- Tab/Shift+Tab move foco sem ativar rota; Enter/Espaço e clique ativam a rota focada.
- Atalhos de ativação estão limitados ao contexto CapriNavigation.

## Estados

- **Empty:** informa ausência de conteúdo e contexto da rota.
- **Loading:** comunica operação em andamento quando um serviço real existir.
- **Error:** comunica falha e próximo passo seguro, sem retry fictício.
- Nesta missão, os três estados são padrões de apresentação; nenhum backend é simulado.

## Design system

Tokens, aliases, tipografia, densidade, espaçamento, layout, estados, landmarks, foco e pares de contraste estão documentados em `docs/UI_DESIGN_SYSTEM.md`. O teste de consistência compara os valores do Markdown com constantes Rust reais, inclusive aliases. Testes de contraste usam limiar WCAG AA 4,5:1.

## Evidência gráfica Windows

Run #169: https://github.com/macrifilho13-netizen/Capri/actions/runs/50055526644 — pull_request SUCCESS, ambos os jobs. Artefato `capri-windows11-desktop-50055526644` contém cinco PNGs e métricas, todos inspecionados.

Bounds: 1040×759 inicial, 811×592 menor e 1019×744 maior. DPI inicial/final: 96/96. Foco em Painel operacional e rota selecionada após Enter.

## CI pós-merge

Run #170: https://github.com/macrifilho13-netizen/Capri/actions/runs/50061108977 — push SUCCESS no merge commit. O job Windows x64 MSVC executou os testes, Clippy, build e lifecycle nativo. O job GUI foi SKIPPED pela condição de evento do workflow; o smoke gráfico completo foi realizado no run #169 antes do merge, sobre o mesmo tree de código.

## Limitações

Windows 11 Enterprise ARM64 com binário x64 emulado não comprova hardware x64 nativo. Windows 10 22H2 não foi testado. DPI físico medido foi 96; escala 1,5× foi simulada em testes. O smoke usa mensagens Win32 direcionadas ao HWND; `ForegroundActivationGranted=False`; não equivale a teclado físico ou validação assistiva completa com leitor de tela.

Relatório de fechamento: `07_STATE/EVIDENCE/M0006/CLOSEOUT.md`.
