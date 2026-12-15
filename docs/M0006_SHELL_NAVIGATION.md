# M0006 — Shell, navegação e sistema visual

**Estado:** baseline inicial para implementação; os tokens e o layout exigem revisão após compilação, captura visual e testes nos alvos Windows.

## Estrutura do shell

- Janela GPUI com navegação lateral, barra de contexto e área de conteúdo flexível.
- Navegação agrupada por Workspace, Integrações, Capacidades e Sistema.
- Rotas de missões futuras aparecem explicitamente como planejadas/indisponíveis, com identificação da missão responsável.
- Esta entrega não cria providers, conversas, ferramentas, Skills, agentes, Computer Use ou painel operacional.
- A view mantém estado de rota e projeção de apresentação; não realiza I/O nem chama Infrastructure.

## Catálogo de rotas

| Grupo | Área | Missão responsável | Estado visual nesta etapa |
|---|---|---:|---|
| Workspace | Visão geral | M0006 | Página inicial disponível |
| Workspace | Conversas | M0008 | Planejada; sem serviço |
| Integrações | Provedores | M0007 | Planejada; sem serviço |
| Capacidades | Ferramentas | M0009 | Planejada; sem serviço |
| Capacidades | Skills | M0010 | Planejada; sem serviço |
| Capacidades | Agentes | M0011 | Planejada; sem serviço |
| Capacidades | Computer Use | M0013/M0014 | Planejada; sem serviço |
| Sistema | Painel operacional | M0015 | Planejada; sem serviço |

## Design tokens iniciais

| Token | Valor | Aplicação |
|---|---|---|
| Canvas | #0C1118 | Fundo geral |
| Sidebar | #121A24 | Navegação lateral |
| Surface | #182330 | Cartões e superfícies |
| Surface active | #25394A | Rota selecionada |
| Accent | #55C4B0 | Marca, ênfase e seleção |
| Text primary | #EDF2F7 | Títulos/texto principal |
| Text secondary | #9BA8B8 | Descrições/metadados |
| Border | #263342 | Divisores |
| Success | #55B88A | Estado positivo |
| Warning | #D9A85E | Atenção |
| Error | #D97777 | Erro |

### Tipografia

- 9–12 px: metadados, rótulos de grupo e estados.
- 13–14 px: texto de interface e descrições.
- 15–18 px: títulos de cartões e marca.
- 29 px: título principal da página.
- Fonte padrão da GPUI; nenhuma dependência tipográfica adicionada.

### Espaçamento/densidade

- Unidade base: 4 px.
- Escala: 4, 8, 12, 16, 24 e 32 px.
- Sidebar inicial: 252 px; conteúdo ocupa o espaço restante.
- Layout em flex; adequação a janelas estreitas, DPI/escala e contraste aguarda validação visual real.

## Foco, teclado e semântica

- Itens de navegação recebem IDs estáveis, FocusHandles e tab stop habilitado.
- Tab/Shift+Tab são vinculados a foco seguinte/anterior; Enter/Espaço usam a ativação de click de elementos focáveis com ID.
- `focus_visible` aplica um estado visual próprio ao foco de teclado, diferente da seleção persistente da rota.
- Rótulos acessíveis e estado selecionado são informados na navegação; teste nativo de leitor de tela ainda não executado.
- Teste GPUI simulado não substitui teste nativo de teclado/leitor de tela.

## Estados de conteúdo

- Empty: informa que não há conteúdo e identifica a missão responsável; usado nas rotas futuras.
- Loading: padrão textual diferenciado preparado para uso quando houver uma consulta real.
- Error: padrão textual diferenciado com próximo passo seguro; sem retry fictício.
- Não são simuladas chamadas de serviço. Os três estados têm cópia distinta e teste unitário.

## Limites e validação pendente

- GPUI permanece restrita a `apps/capri-desktop`; Domain/Application não importam GPUI.
- Sem I/O de disco/rede ou chamadas Windows no render path.
- Resize, contraste, escala/DPI, tabulação e ativação por teclado precisam de evidência em Windows identificado.
- Não declarar Windows 10 22H2 nem hardware x64 nativo compatível sem teste real.


## Implementação M0006 no HEAD 12b1ade

O shell atual contém oito rotas, sidebar em quatro grupos, barra contextual, página Visão geral e placeholders claramente identificados para futuras missões. Nenhum provider, conversa, tool, Skill, agente ou serviço é simulado.

Os tokens estão centralizados no módulo design_tokens de apps/capri-desktop/src/lib.rs. FocusHandles, tab order, Tab/Shift+Tab e Enter/Espaço estão implementados. Um teste GPUI simula Tab+Enter para Conversas e Shift+Tab+Espaço para Visão geral. Um teste unitário de contraste valida dez pares documentados com limiar WCAG AA 4,5:1.

O script scripts/dev/test-window-lifecycle.ps1 foi ampliado para registrar DPI, redimensionar a janela para 980×680, enviar Tab e Enter ao HWND Capri identificado, capturar por PrintWindow e fechar por WM_CLOSE. Isso ainda não é evidência até o job completar e a captura ser inspecionada.

**Contraste preliminar calculado:** texto primário/canvas 16,81:1; secundário/canvas 7,83:1; navegação/sidebar 8,41:1; muted/sidebar 5,41:1; rótulo/sidebar 4,52:1; metadado/surface 4,92:1; warning/surface 7,35:1; error/error-surface 4,85:1; accent/canvas 8,94:1; texto selecionado/active surface 10,58:1. O teste automatizado foi adicionado, mas a aprovação depende da CI.

**Limitações:** o runner gráfico é Windows 11 Enterprise ARM64 com executável x64 emulado. Não comprova Windows 11 em host x64 nem Windows 10 22H2. Nenhuma captura M0006 foi concluída/inspecionada até este registro.
