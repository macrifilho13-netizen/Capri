# Índice de decisões vigentes e pendentes

A fonte canônica de decisões aprovadas é 01_GOVERNANCE/DECISION_LOG.md. Propostas abertas de produto ficam em 02_PRODUCT/OPEN_PRODUCT_DECISIONS.md e não devem ser tratadas como decisões aprovadas.

## Decisões aprovadas

| ID | Tema | Decisão | Estado | Fonte |
|---|---|---|---|---|
| ADR-CAPRI-001 | Produto desktop e foco | Capri é aplicação desktop assistiva | APPROVED | DECISION_LOG / DEC-001 |
| ADR-CAPRI-002 | Stack UI | Rust + GPUI | APPROVED | DECISION_LOG / DEC-002 |
| ADR-CAPRI-003 | IA de desenvolvimento | ChatGPT no navegador | APPROVED | DECISION_LOG / DEC-003 |
| ADR-CAPRI-004 | Repositório | Privado no GitHub | APPROVED | DECISION_LOG / DEC-004 |
| ADR-CAPRI-005 | Git | Branch por missão, PR e merge humano | APPROVED | DECISION_LOG / DEC-005 |
| ADR-CAPRI-006 | Plataforma | Win10 22H2 base de compatibilidade; Win11 secundário | APPROVED WITH RISK | DECISION_LOG / DEC-006 |
| ADR-CAPRI-007 | Painel | Painel próprio integrado | APPROVED | DECISION_LOG / DEC-007 |
| ADR-CAPRI-008 | Natureza do playbook | Somente Markdown, sem gerenciador executável | APPROVED | DECISION_LOG / DEC-008 |
| ADR-CAPRI-009 | GitHub | Integração direta quando conectada/autorizada | APPROVED WITH ACCESS CHECK | DECISION_LOG / DEC-010 |
| DEC-011 | Escopo AC-M0001-02 | Preservação do estado remoto; local permanece NOT_VERIFIED | APPROVED | DECISION_LOG / DEC-011 |
| DEC-012 | Baseline de requisitos Capri 1.0 | Aprovar CAPRI-1.0-RB-0.1; decisões de implementação específicas permanecem rastreadas separadamente | APPROVED | DECISION_LOG / DEC-012 |
| DEC-013 | Provider/model inicial e seleção substituível | Ollama local + Qwen3.5:2b como primeiro par; catálogo e troca posterior de modelos são requisitos, sem fixar Qwen no adapter | APPROVED | DECISION_LOG / DEC-013 |
| DEC-014 | Persistência das credenciais Windows | CRED_PERSIST_LOCAL_MACHINE explicitamente em todas as gravações; sem fallback silencioso | APPROVED | DECISION_LOG / DEC-014; ADR-CAPRI-013 |
| ADR-CAPRI-010 | Modular monolith | Workspace de quatro crates no mesmo processo; Domain sem dependência interna; ports em Application | APPROVED | 03_ARCHITECTURE/ADRS/ADR-CAPRI-010-MODULAR-MONOLITH.md |
| ADR-CAPRI-011 | Policy e efeitos externos | Policy central no Application Core e único Effect Dispatcher, com revalidação backend | APPROVED | 03_ARCHITECTURE/ADRS/ADR-CAPRI-011-CENTRAL-POLICY-DISPATCHER.md |
| ADR-CAPRI-012 | Persistência | SQLite local; versão mínima 3.51.3; M0004 selecionou rusqlite 0.44.0 bundled / SQLite 3.55.0; lockfile app em M0005/M0008 | APPROVED | 03_ARCHITECTURE/ADRS/ADR-CAPRI-012-SQLITE-LOCAL.md |
| ADR-CAPRI-013 | Segredos Windows | Credential Manager Generic Credentials; DB guarda apenas referência opaca; CRED_PERSIST_LOCAL_MACHINE selecionado; testes de persistência ainda pendentes | APPROVED (decisão) / NOT_VERIFIED (implementação) | 03_ARCHITECTURE/ADRS/ADR-CAPRI-013-WINDOWS-CREDENTIAL-MANAGER.md |
| ADR-CAPRI-014 | GPUI boundary | GPUI somente Presentation/Desktop; gpui + gpui_platform pareados em 0.3.0; Rust 1.100.1/MSVC x64 definidos em M0004; build real em M0005 | APPROVED | 03_ARCHITECTURE/ADRS/ADR-CAPRI-014-GPUI-PRESENTATION-BOUNDARY.md |
| ADR-CAPRI-015 | UI Automation | Worker COM MTA dedicado; snapshots serializados; revalidar alvos antes de ação | APPROVED | 03_ARCHITECTURE/ADRS/ADR-CAPRI-015-UIAUTOMATION-MTA-WORKER.md |
| ADR-CAPRI-016 | Criptografia/retention/backup | Escolhas de política do histórico continuam aguardando responsável de produto | PROPOSED | 03_ARCHITECTURE/ADRS/ADR-CAPRI-016-DATA-ENCRYPTION-AND-RETENTION.md |

## Propostas pendentes M0002

| ID | Tema | Estado | Responsável/next step |
|---|---|---|---|
| PD-M0002-01 | Provider/model da 1.0 | Par inicial Ollama + Qwen3.5:2b selecionado por DEC-013; implementação, catálogo de modelos e capabilities ainda precisam de verificação | M0007 |
| PD-M0002-02..13 | Storage, tools, Skills, MCP/browser, Computer Use, voz/avatar, instalação/atualização, Windows, ARM64, export e telemetria | OPEN/PROPOSED | Ver OPEN_PRODUCT_DECISIONS.md |

DEC-012 ratifica a baseline e seus limites. DEC-013 seleciona o par provider/model inicial e exige troca posterior de modelos, sem aprovar providers remotos nem download automático. DEC-014 seleciona CRED_PERSIST_LOCAL_MACHINE. As implementações e respectivas validações ainda precisam de evidência.


## Divergência observada — visibilidade do repositório

DEC-004 permanece aprovada com intenção de repositório privado, mas a API do GitHub retornou `private: false` em 2027-01-01. Tratar como divergência de implementação e risco aberto; não interpretar o rótulo APPROVED como prova de que o repositório está privado. Ver `01_GOVERNANCE/DECISION_LOG.md`. A alteração da configuração exige ação autorizada do responsável.
