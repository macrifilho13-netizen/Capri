# M0011 — Orquestração de agentes e tarefas

**Fase:** P03  
**Ordem:** 10  
**Estado inicial:** `BLOCKED`  
**Dependências:** M0009, M0010  
**Peso inicial:** 1 unidade no roadmap documental.

## 1. Objetivo

Coordenar agentes/tarefas com limites de recursos, estado e delegação controlada.

## 2. Resultado esperado

Orchestrator com task graph, limites, cancelamento, estado observável e recuperação.

## 3. Por que esta missão existe

Esta missão transforma uma parte do roadmap em resultado verificável. Ela não autoriza executar trabalho de missões futuras. O foco é produzir a menor entrega completa que satisfaça os requisitos associados, mantenha a arquitetura e reduza os riscos descritos.

## 4. Entradas obrigatórias

- `AI_RULES.md` e `AGENTS.md`.
- `01_GOVERNANCE/OPERATING_CONTRACT.md`, `DEFINITION_OF_DONE.md`, `SECURITY_RULES.md`, `HUMAN_APPROVALS.md`.
- `02_PRODUCT/PRODUCT_VISION.md`, `V1_SCOPE.md`, `REQUIREMENTS.md`, `ACCEPTANCE_TRACEABILITY.md`.
- `03_ARCHITECTURE/ARCHITECTURE_PRINCIPLES.md` e documentos do domínio correspondente.
- `04_ROADMAP/ROADMAP.md` e `PHASE_GATES.md`.
- `07_STATE/PROJECT_STATE.md`, `MISSION_BOARD.md`, `RISK_REGISTER.md`.
- Entregáveis/evidências de todas as dependências: M0009, M0010.

## 5. Tarefas detalhadas

1. Definir entidades Task/AgentRun e estados de execução.
2. Implementar DAG de subtarefas e detectar ciclos.
3. Aplicar budget de tempo/tokens/iterações/concurrency configurável.
4. Delegar apenas contexto e capabilities necessárias.
5. Exigir policy para cada tool call de subagente.
6. Propagar cancelamento e tratar falha parcial.
7. Persistir checkpoints e permitir retomar sem duplicar side effects.
8. Exibir progresso real e resultados no modelo de operação.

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

- [ ] **AC-M0011-01:** Ciclos e grafos inválidos são rejeitados.
  - Evidência: `07_STATE/EVIDENCE/M0011/AC-M0011-01.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [ ] **AC-M0011-02:** Limites de profundidade/concorrência/budget são aplicados.
  - Evidência: `07_STATE/EVIDENCE/M0011/AC-M0011-02.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [ ] **AC-M0011-03:** Subagente não herda permissões sem declaração.
  - Evidência: `07_STATE/EVIDENCE/M0011/AC-M0011-03.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [ ] **AC-M0011-04:** Cancelamento do pai propaga a filhos.
  - Evidência: `07_STATE/EVIDENCE/M0011/AC-M0011-04.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [ ] **AC-M0011-05:** Falha parcial não é reportada como sucesso total.
  - Evidência: `07_STATE/EVIDENCE/M0011/AC-M0011-05.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [ ] **AC-M0011-06:** Estado e logs permitem reconstruir operação.
  - Evidência: `07_STATE/EVIDENCE/M0011/AC-M0011-06.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [ ] **AC-M0011-07:** Retomada não repete ação não idempotente sem confirmação.
  - Evidência: `07_STATE/EVIDENCE/M0011/AC-M0011-07.md` ou referência equivalente.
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
| M0011-R1 | Premissa ou dependência técnica divergente do estado real | Pode invalidar implementação | Confirmar em fonte oficial e ambiente real antes da decisão | OPEN |
| M0011-R2 | Evidência incompleta | Falsa conclusão | Manter AC como `NOT_VERIFIED` até validação | OPEN |

## 11. Relatório de execução

## Relatório de execução (preencher ao concluir)

- Data/ambiente: pendente
- Repo/branch/commit: pendente
- Resumo: pendente
- Arquivos/artefatos alterados: pendente
- Validações executadas e resultados: pendente
- Critérios aprovados: 0/7
- Critérios reprovados: 0
- Critérios não verificados: 7
- Riscos residuais: pendente
- Decisões/CRs: pendente
- Estado final proposto: `IN_REVIEW` ou `BLOCKED`; `DONE` somente se DoD completo.

## 12. Encerramento

Aplicar DoD. Só alterar estado para `DONE` após todos os AC obrigatórios estarem `PASS` ou `N/A_APPROVED`, entregáveis revisados e riscos críticos resolvidos/aceitos. Se houver critério em aberto, estado permanece `IN_PROGRESS`, `IN_REVIEW` ou `BLOCKED`. Atualizar `07_STATE/PROJECT_STATE.md`, `MISSION_BOARD.md`, `RISK_REGISTER.md`, `BACKLOG.md` e `DECISION_LOG.md` quando aplicável.

## 13. Prompt de execução

> ## Prompt autocontido para executar M0011

Você é o agente de desenvolvimento da Capri. Antes de atuar, leia `README.md`, `AGENTS.md`, `AI_RULES.md`, `QUICK_REFERENCE.md`, `01_GOVERNANCE/OPERATING_CONTRACT.md`, `01_GOVERNANCE/DEFINITION_OF_DONE.md`, `01_GOVERNANCE/SECURITY_RULES.md`, `01_GOVERNANCE/HUMAN_APPROVALS.md`, `01_GOVERNANCE/DECISION_LOG.md`, `02_PRODUCT/PRODUCT_VISION.md`, `02_PRODUCT/V1_SCOPE.md`, `02_PRODUCT/REQUIREMENTS.md`, `03_ARCHITECTURE/ARCHITECTURE_PRINCIPLES.md`, `04_ROADMAP/ROADMAP.md`, `07_STATE/PROJECT_STATE.md`, `07_STATE/MISSION_BOARD.md` e esta missão integralmente.

Confirme repo/branch/commit/working tree e que dependências (M0009, M0010) estão `DONE` com evidências. Execute exclusivamente **M0011 — Orquestração de agentes e tarefas**. Objetivo: Coordenar agentes/tarefas com limites de recursos, estado e delegação controlada. Resultado esperado: Orchestrator com task graph, limites, cancelamento, estado observável e recuperação. Siga tarefas, limites e ACs. Não invente estado, APIs, comandos ou resultados. Faça mudanças incrementais e preserve trabalho existente. Para tecnologias mutáveis, consulte a documentação oficial da revisão realmente usada. Não faça merge/publicação/ação sensível sem aprovação humana. Ao terminar, valide cada AC, atualize estado/board/risco/backlog/decisões, preencha este relatório e escreva o próximo prompt em `09_PROMPTS/NEXT_SESSION_PROMPT.md`. Apresente resumo, evidências, testes e limitações. Se bloqueado, pare no limite seguro e registre o próximo passo específico.

## Complemento de planejamento — tarefas duráveis e recuperação independente do provider

O estado autoritativo da tarefa pertence à Capri; sessão remota, processo do modelo ou conversa aberta não é requisito de continuidade.

### Estado persistente
- Persistir localmente definição da tarefa, DAG/subtarefas, objetivo, estado, orçamento, deadline, provider/model selecionado, snapshot de capabilities, checkpoint atual, correlation IDs, OperationIntents e receipts das ferramentas.
- Usar o repositório SQLite já decidido; não introduzir outro banco, serviço ou arquivo de estado concorrente.
- Checkpoints em transações curtas nos limites consistentes: antes da inferência, após resposta do modelo, antes do dispatch, após resultado verificado e antes de marcar tarefa concluída.
- IDs/tokens de sessão do provider são referências auxiliares, nunca a única fonte de contexto ou recuperação.
- Reconstruir contexto usando conversas, checkpoints, decisões e resultados locais; enviar a outro provider somente o subconjunto permitido pela política de egress.
- Estados distintos: PLANNED, RUNNING, WAITING_PROVIDER, WAITING_TOOL, WAITING_APPROVAL, CANCEL_REQUESTED, SUCCEEDED, FAILED, CANCELLED, UNKNOWN e RECOVERY_REQUIRED.
- Timeout/desconexão depois do dispatch e antes do receipt gera UNKNOWN/RECOVERY_REQUIRED. O runtime inspeciona o alvo e reconcilia o efeito antes de retry. Operação não idempotente nunca é repetida cegamente.
- Troca de provider/model ocorre em fronteira segura, preservando checkpoints, decisões, tool receipts e budgets. Não retargetar silenciosamente inferência já iniciada.
- Preservar hard caps de concorrência e workers aprovados; adaptação CAR/CDF não soma RAM de nós como memória compartilhada.

### Critérios complementares de aceitação
- [ ] **AC-M0011-08:** Restart da aplicação preserva tarefas, checkpoints, decisões e receipts confirmados.
  - Evidência: teste de restart com recuperação do mesmo task ID e sequência de eventos.
- [ ] **AC-M0011-09:** Falha entre dispatch e confirmação produz estado incerto; recuperação verifica o efeito real antes de repetir.
  - Evidência: injeção de falha antes/depois do efeito e teste de ausência de duplicação.
- [ ] **AC-M0011-10:** Uma tarefa continua com outro provider/model em checkpoint seguro sem depender da sessão remota anterior.
  - Evidência: teste com dois providers fake e contexto reconstruído do estado local.
- [ ] **AC-M0011-11:** Cada transição, approval, revogação, troca de provider e resultado de ferramenta é auditável por IDs estáveis, sem secrets ou conteúdo sensível por padrão.
  - Evidência: inspeção dos registros e testes de redaction.
