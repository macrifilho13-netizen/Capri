# Capri — UI Design System (M0006)

**Status:** baseline visual inicial implementada na branch M0006; validação visual Windows pendente.  
**Código de referência:** `apps/capri-desktop/src/lib.rs`.

## 1. Princípios

- GPUI é Presentation/Desktop Shell; Domain e Application não dependem de GPUI.
- Interface comunica estado com texto e estrutura, não apenas cor.
- Foco teclado é visível; controles interativos têm role e nome acessível.
- Views não realizam I/O nem executam policy.
- Áreas futuras são placeholders explicitamente identificados.

## 2. Layout

| Token | Valor | Uso |
|---|---:|---|
| `SIDEBAR_WIDTH` | 232 px | Navegação primária |
| `CONTEXT_WIDTH` | 256 px | Região contextual |
| `CONTENT_MAX_WIDTH` | 960 px | Limite de leitura |
| `WINDOW_MIN_WIDTH` | 760 px | Referência; não é enforcement nativo |
| `WINDOW_MIN_HEIGHT` | 520 px | Referência; não é enforcement nativo |
| `CONTENT_GUTTER` | 24 px | Espaço do conteúdo |

As constantes mínimas são referências de layout; não representam tamanho mínimo aplicado à janela GPUI. Resize e DPI reais ainda precisam ser validados.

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
| `FONT_TITLE` | 24 px | Título |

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
| `FOCUS_RING` | #4EA1FF | Foco |
| `ERROR` | #FFB4AB | Erro |
| `LOADING` | #A9C7FF | Carregamento |
| `SUCCESS` | #A6D6B2 | Reserva sem uso |

## 6. Estados e acessibilidade

- Empty: informa ausência de conteúdo.
- Loading: informa operação em andamento.
- Error: informa falha.
- Selected: rota atual identificada visualmente e por nome acessível.
- Focused: contorno distinto da seleção.

Regiões da aplicação, navegação, conteúdo principal e contexto recebem roles e labels. Os destinos são tab stops com FocusHandle. O teste GPUI dedicado a Tab/Shift+Tab está no código; ainda depende de CI para ser executado. A ativação Enter/Space continua pendente de validação.

## 7. Contraste WCAG 2.x

Cálculo independente por luminância relativa. Requisitos usados: 4,5:1 para texto normal; 3:1 para indicadores/componentes gráficos.

| Par | Contraste calculado | Mínimo | Resultado |
|---|---:|---:|---|
| Texto primário #F5F7FA / APP_BACKGROUND #10141B | 17,20:1 | 4,5:1 | PASS matemático |
| Texto secundário #C3CCDA / SIDEBAR_BACKGROUND #171D27 | 10,45:1 | 4,5:1 | PASS matemático |
| Texto primário #F5F7FA / NAV_ACTIVE #243D5B | 10,33:1 | 4,5:1 | PASS matemático |
| FOCUS_RING #4EA1FF / SIDEBAR_BACKGROUND #171D27 | 6,34:1 | 3,0:1 | PASS matemático |
| ERROR #FFB4AB / PANEL_BACKGROUND #1D2633 | 8,98:1 | 4,5:1 | PASS matemático |
| LOADING #A9C7FF / PANEL_BACKGROUND #1D2633 | 8,93:1 | 4,5:1 | PASS matemático |
| Texto primário #F5F7FA / PANEL_BACKGROUND #1D2633 | 14,21:1 | 4,5:1 | PASS matemático |

Os valores comprovam apenas o contraste matemático dos pares hexadecimais informados. Não provam que o layout final os aplique corretamente, nem substituem inspeção visual, resize, escala ou DPI no Windows.

## 8. Densidade e comportamento

A densidade inicial privilegia leitura e regiões persistentes. Testar janela compacta, padrão e ampla; verificar clipping, overflow, foco, área acessível e legibilidade sob diferentes DPI.

## 9. Evidência

- Implementação: `apps/capri-desktop/src/lib.rs`.
- Critério de documentação: `07_STATE/EVIDENCE/M0006/AC-M0006-06.md`.
- Contraste matemático anexado a `AC-M0006-05.md`.
- Resize/DPI e inspeção visual Windows continuam NOT_VERIFIED.
