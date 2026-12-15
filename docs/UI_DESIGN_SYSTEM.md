# Capri — UI Design System (M0006)

**Status:** baseline visual inicial implementada na branch M0006; validação visual Windows pendente.  
**Código de referência:** `apps/capri-desktop/src/lib.rs`.

## 1. Princípios

- GPUI é Presentation/Desktop Shell; Domain e Application não dependem de GPUI.
- Interface comunica estado com texto e estrutura, não apenas cor.
- Foco teclado é visível; controles interativos têm role e nome acessível.
- Views não realizam I/O nem executam policy.
- Áreas futuras são apresentadas como placeholders explicitamente identificados, não como funcionalidades prontas.

## 2. Layout

| Token | Valor | Uso |
|---|---:|---|
| `SIDEBAR_WIDTH` | 232 px | Navegação primária |
| `CONTEXT_WIDTH` | 256 px | Região contextual |
| `CONTENT_MAX_WIDTH` | 960 px | Limite de leitura do conteúdo |
| `WINDOW_MIN_WIDTH` | 760 px | Referência de layout a validar |
| `WINDOW_MIN_HEIGHT` | 520 px | Referência de layout a validar |
| `CONTENT_GUTTER` | 24 px | Espaço do conteúdo |

A janela deve ser exercitada em dimensões reduzidas e ampliadas. As constantes mínimas são referências do layout; não alegar enforcement nativo de tamanho mínimo até configurar e testar a API de janela específica da revisão GPUI.

## 3. Espaçamento

| Token | Valor |
|---|---:|
| `SPACE_1` | 4 px |
| `SPACE_2` | 8 px |
| `SPACE_3` | 12 px |
| `SPACE_4` | 16 px |
| `SPACE_5` | 24 px |
| `SPACE_6` | 32 px |

## 4. Tipografia

| Token | Valor | Uso |
|---|---:|---|
| `FONT_CAPTION` | 12 px | Contexto secundário |
| `FONT_BODY` | 14 px | Corpo |
| `FONT_SECTION` | 18 px | Seções |
| `FONT_TITLE` | 24 px | Título de tela |

## 5. Cores semânticas

| Token | HEX | Uso |
|---|---|---|
| `APP_BACKGROUND` | #10141B | Fundo do shell |
| `SIDEBAR_BACKGROUND` | #171D27 | Sidebar/contexto |
| `PANEL_BACKGROUND` | #1D2633 | Painéis |
| `BORDER` | #425268 | Delimitação |
| `TEXT_PRIMARY` | #F5F7FA | Texto primário |
| `TEXT_SECONDARY` | #C3CCDA | Texto secundário |
| `NAV_ACTIVE` | #243D5B | Rota selecionada |
| `FOCUS_RING` | #4EA1FF | Indicador de foco |
| `ERROR` | #FFB4AB | Estado de erro |
| `LOADING` | #A9C7FF | Estado de carregamento |
| `SUCCESS` | #A6D6B2 | Reserva sem uso até agora |

## 6. Estados

- **Empty:** informa que não há conteúdo e o que acontecerá quando estiver disponível.
- **Loading:** comunica que a operação está em andamento.
- **Error:** comunica falha e orienta tentar novamente.
- **Selected:** rota atual identificada visualmente e por nome acessível.
- **Focused:** contorno distinto da seleção para navegação por teclado.

O shell inicial usa Empty nas áreas sem backend nesta missão. Loading/Error são modelos de apresentação reutilizáveis e devem ser exercitados por teste de renderização antes de alegar cobertura completa em runtime.

## 7. Acessibilidade

- Região de aplicação, navegação, conteúdo principal e contexto têm identificadores/roles/labels.
- Destinos são tab stops, recebem foco previsível e têm indicador de foco.
- Tab e Shift+Tab movem foco; o teste GPUI dedicado deve validar o ciclo real.
- A ativação por teclado dos botões deve ser verificada no fluxo de UI; não assumir que role sozinho implementa Enter/Space.

## 8. Contraste

Os contrastes são calculados pela fórmula de luminância relativa WCAG 2.x; valores mínimos esperados: 4,5:1 para texto normal e 3:1 para componentes/elementos gráficos.

- Primário sobre fundo: #F5F7FA / #10141B.
- Secundário sobre sidebar: #C3CCDA / #171D27.
- Primário sobre selecionado: #F5F7FA / #243D5B.
- Foco sobre sidebar: #4EA1FF / #171D27.

A matriz numérica final será anexada em `AC-M0006-05.md` após cálculo independente e inspeção visual no Windows. Não usar esta lista como prova de layout, escala ou DPI.

## 9. Densidade e comportamento

A densidade inicial privilegia leitura e regiões persistentes. Testar resize em janela compacta, padrão e ampla; verificar texto quebrado, overflow, foco, área acessível e legibilidade sob diferentes DPI. Qualquer adaptação responsiva adicional deve permanecer na missão M0006 e não introduzir funcionalidades de backend.

## 10. Evidência

- Implementação: `apps/capri-desktop/src/lib.rs`.
- Critério: `07_STATE/EVIDENCE/M0006/AC-M0006-06.md`.
- Status: documentação criada; AC permanece NOT_VERIFIED até revisão/CI e consistência com a implementação final.
