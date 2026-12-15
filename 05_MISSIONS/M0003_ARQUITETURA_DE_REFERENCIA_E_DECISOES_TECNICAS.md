# M0003 — Arquitetura de referência e decisões técnicas

**Fase:** P00  
**Ordem:** 02  
**Estado inicial:** `BLOCKED`  
**Estado atual:** **IN_PROGRESS**  
**Iniciada em:** 2026-12-14 (America/Sao_Paulo)  
**Branch:** `mission/M0003-architecture-reference`  
**Base remota:** `main` em `b7288368d53eeb72cc72c6b7be70b75e6a47ee80`  
**HEAD de trabalho observado:** `5149537131b25c3228b9876516b719e344db624b`  
**Dependências:** M0002 — DONE, 7/7 PASS  
**Peso inicial:** 1 unidade no roadmap documental.

## 1. Objetivo

Definir a arquitetura de referência que permite evoluir Capri sem acoplamento excessivo e com fronteiras seguras.

## 2. Resultado esperado

Modelo de contexto/componentes/dados/fluxos, contratos de domínio, threat model e ADRs fundamentais.

## 3. Por que esta missão existe

Esta missão transforma uma parte do roadmap em resultado verificável. Ela não autoriza executar trabalho de missões futuras. O foco é produzir a menor entrega completa que satisfaça os requisitos associados, mantenha a arquitetura e reduza os riscos descritos.

## 4. Entradas obrigatórias

- `AI_RULES.md` e `AGENTS.md`.
- `01_GOVERNANCE/OPERATING_CONTRACT.md`, `DEFINITION_OF_DONE.md`, `SECURITY_RULES.md`, `HUMAN_APPROVALS.md`.
- `02_PRODUCT/PRODUCT_VISION.md`, `V1_SCOPE.md`, `REQUIREMENTS.md`, `ACCEPTANCE_TRACEABILITY.md`.
- `03_ARCHITECTURE/ARCHITECTURE_PRINCIPLES.md` e documentos do domínio correspondente.
- `04_ROADMAP/ROADMAP.md` e `PHASE_GATES.md`.
- `07_STATE/PROJECT_STATE.md`, `MISSION_BOARD.md`, `RISK_REGISTER.md`.
- Entregáveis/evidências de todas as dependências: M0002.

## 5. Tarefas detalhadas

1. Inspecionar arquitetura encontrada e distinguir o que deve ser preservado do que falta.
2. Produzir C4/contexto, componentes, dependências e fluxos de dados.
3. Decidir boundaries/crates/módulos sem fragmentação prematura.
4. Definir contratos iniciais de providers, conversa, tools, Skills, agents, policy e audit.
5. Definir persistência, segredo, migração, retenção, backup e exclusão.
6. Modelar ameaças, fronteiras de confiança, prompt injection e Computer Use.
7. Avaliar GPUI, Windows APIs, UI Automation, IPC apenas se justificado, e dependências.
8. Registrar ADRs com alternativas, trade-offs, consequências e revisão.

## 6. Limites e não objetivos

- Não implementar escopo pertencente a outra missão.
- Não alterar baseline, arquitetura, permissões ou dependências críticas sem registrar decisão/CR.
- Não presumir que API, versão ou serviço funciona sem verificar fonte oficial e testar.
- Não descartar alteração preexistente do usuário.
- Não transformar protótipo, mock ou stub em alegação de funcionalidade pronta.
- Operações externas, destrutivas, privilegiadas, push, merge e publicação seguem `HUMAN_APPROVALS.md`.
- Se o estado real contradisser o plano, documentar a divergência e solicitar decisão apenas se irreversível/material.

## 7. Entregáveis

- Artefato funcional/documental correspondente ao resultado esperado.
- Testes e validações criados/ajustados dentro do escopo.
- Documentação técnica e de uso pertinente.
- Evidência por critério em `07_STATE/EVIDENCE/` ou local rastreável no repo.
- Relatório de execução atualizado neste arquivo.
- Atualização do estado, board, riscos, backlog e próximo prompt.

## 8. Critérios de aceitação

- [ ] **AC-M0003-01:** Arquitetura cobre todos os domínios da 1.0 e suas dependências.
  - Evidência: `07_STATE/EVIDENCE/M0003/AC-M0003-01.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [ ] **AC-M0003-02:** Direção de dependências mantém domínio independente de UI/infra.
  - Evidência: `07_STATE/EVIDENCE/M0003/AC-M0003-02.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [ ] **AC-M0003-03:** Policy intercepta toda execução com side effect.
  - Evidência: `07_STATE/EVIDENCE/M0003/AC-M0003-03.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [ ] **AC-M0003-04:** Data flows, storage e secret handling estão definidos.
  - Evidência: `07_STATE/EVIDENCE/M0003/AC-M0003-04.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [ ] **AC-M0003-05:** Threat model identifica ativos, atores, ameaças e controles.
  - Evidência: `07_STATE/EVIDENCE/M0003/AC-M0003-05.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [ ] **AC-M0003-06:** GPUI/toolchain/Windows assumptions foram validados em fontes oficiais atuais.
  - Evidência: `07_STATE/EVIDENCE/M0003/AC-M0003-06.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [ ] **AC-M0003-07:** Decisões críticas têm ADR e riscos residuais.
  - Evidência: `07_STATE/EVIDENCE/M0003/AC-M0003-07.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.

## 9. Plano de validação

- Validar cada entregável contra critério associado.
- Executar testes pertinentes em ambiente identificado; não substituir teste real por afirmação.
- Cobrir fluxo positivo, negativo, limites, timeout/cancelamento e regressão quando aplicável.
- Registrar comandos exatos, exit code e resumo de saída; sanitizar dados.
- Se o recurso depender de serviço/credencial indisponível, registrar `NOT_VERIFIED` e impacto.

## 10. Riscos e bloqueios específicos

| ID | Risco | Impacto | Mitigação/evidência | Estado |
|---|---|---|---|---|
| M0003-R1 | Premissa ou dependência técnica divergente do estado real | Pode invalidar implementação | Confirmar em fonte oficial e ambiente real antes da decisão | OPEN |
| M0003-R2 | Evidência incompleta | Falsa conclusão | Manter AC como `NOT_VERIFIED` até validação | OPEN |

## 11. Relatório de execução — em andamento

- **Data/ambiente:** 2026-12-14; revisão documental remota via integração GitHub; pesquisa de documentação oficial vigente.
- **Repositório:** macrifilho13-netizen/Capri.
- **Base:** main em b7288368d53eeb72cc72c6b7be70b75e6a47ee80.
- **Branch:** mission/M0003-architecture-reference.
- **HEAD de trabalho observado nesta etapa:** 5149537131b25c3228b9876516b719e344db624b.
- **Resumo parcial:** arquitetura de referência, topologia modular de quatro crates, mapa de domínios, contratos iniciais, policy/dispatcher, storage SQLite, SecretStore Windows, UI Automation MTA e ADRs fundamentais preparados.
- **Arquivos:** novos REFERENCE_ARCHITECTURE_1_0.md e ADR-CAPRI-010..016; atualização de princípios, contexto, componentes, fluxos, modelo de dados, providers, tools, storage, Windows, Computer Use, GPUI, async, Skills, MCP/browser, agents e acessibilidade.
- **Validações executadas:** leitura da missão e entradas; comparação da documentação existente; consulta às fontes oficiais GPUI, Rust, Microsoft Windows e SQLite.
- **Ainda não executados:** Cargo build, rustfmt, clippy, testes unitários/integrados, teste em Windows real, teste UIA/COM, CredMan, SQLite ou GPUI em runtime. A missão é documental e não adicionou código.
- **Critérios:** evidências individuais ainda estão sendo consolidadas; manter NOT_VERIFIED até revisão final por AC.
- **Riscos residuais:** GPUI pré-1.0; policy/dispatcher ainda não implementados; wrapper SQLite e toolchain a fixar em M0004; retenção/criptografia/backup sujeitos a decisão do responsável de produto.
- **Decisões:** ADR-CAPRI-010..015 APPROVED no escopo técnico de M0003; ADR-CAPRI-016 PROPOSED, aguarda decisão do responsável de produto.
- **Estado atual:** IN_PROGRESS; não declarar DONE até todas as evidências, revisão do diff e PR revisada.

## 12. Encerramento

Aplicar DoD. Só alterar estado para `DONE` após todos os AC obrigatórios estarem `PASS` ou `N/A_APPROVED`, entregáveis revisados e riscos críticos resolvidos/aceitos. Se houver critério em aberto, estado permanece `IN_PROGRESS`, `IN_REVIEW` ou `BLOCKED`. Atualizar `07_STATE/PROJECT_STATE.md`, `MISSION_BOARD.md`, `RISK_REGISTER.md`, `BACKLOG.md` e `DECISION_LOG.md` quando aplicável.

## 13. Prompt de execução

> ## Prompt autocontido para executar M0003

Você é o agente de desenvolvimento da Capri. Antes de atuar, leia `README.md`, `AGENTS.md`, `AI_RULES.md`, `QUICK_REFERENCE.md`, `01_GOVERNANCE/OPERATING_CONTRACT.md`, `01_GOVERNANCE/DEFINITION_OF_DONE.md`, `01_GOVERNANCE/SECURITY_RULES.md`, `01_GOVERNANCE/HUMAN_APPROVALS.md`, `01_GOVERNANCE/DECISION_LOG.md`, `02_PRODUCT/PRODUCT_VISION.md`, `02_PRODUCT/V1_SCOPE.md`, `02_PRODUCT/REQUIREMENTS.md`, `03_ARCHITECTURE/ARCHITECTURE_PRINCIPLES.md`, `04_ROADMAP/ROADMAP.md`, `07_STATE/PROJECT_STATE.md`, `07_STATE/MISSION_BOARD.md` e esta missão integralmente.

Confirme repo/branch/commit/working tree e que dependências (M0002) estão `DONE` com evidências. Execute exclusivamente **M0003 — Arquitetura de referência e decisões técnicas**. Objetivo: Definir a arquitetura de referência que permite evoluir Capri sem acoplamento excessivo e com fronteiras seguras. Resultado esperado: Modelo de contexto/componentes/dados/fluxos, contratos de domínio, threat model e ADRs fundamentais. Siga tarefas, limites e ACs. Não invente estado, APIs, comandos ou resultados. Faça mudanças incrementais e preserve trabalho existente. Para tecnologias mutáveis, consulte a documentação oficial da revisão realmente usada. Não faça merge/publicação/ação sensível sem aprovação humana. Ao terminar, valide cada AC, atualize estado/board/risco/backlog/decisões, preencha este relatório e escreva o próximo prompt em `09_PROMPTS/NEXT_SESSION_PROMPT.md`. Apresente resumo, evidências, testes e limitações. Se bloqueado, pare no limite seguro e registre o próximo passo específico.
