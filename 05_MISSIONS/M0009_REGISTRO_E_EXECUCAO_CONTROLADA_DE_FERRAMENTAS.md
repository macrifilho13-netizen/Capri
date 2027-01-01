# M0009 — Registro e execução controlada de ferramentas

**Fase:** P03  
**Ordem:** 08  
**Estado inicial:** `BLOCKED`  
**Dependências:** M0003, M0008  
**Peso inicial:** 1 unidade no roadmap documental.

## 1. Objetivo

Implementar contratos e pipeline de execução de tools com validação e policy autoritativa.

## 2. Resultado esperado

Registry, schemas, dispatcher, autorização, aprovação, timeout, cancelamento e audit.

## 3. Por que esta missão existe

Esta missão transforma uma parte do roadmap em resultado verificável. Ela não autoriza executar trabalho de missões futuras. O foco é produzir a menor entrega completa que satisfaça os requisitos associados, mantenha a arquitetura e reduza os riscos descritos.

## 4. Entradas obrigatórias

- `AI_RULES.md` e `AGENTS.md`.
- `01_GOVERNANCE/OPERATING_CONTRACT.md`, `DEFINITION_OF_DONE.md`, `SECURITY_RULES.md`, `HUMAN_APPROVALS.md`.
- `02_PRODUCT/PRODUCT_VISION.md`, `V1_SCOPE.md`, `REQUIREMENTS.md`, `ACCEPTANCE_TRACEABILITY.md`.
- `03_ARCHITECTURE/ARCHITECTURE_PRINCIPLES.md` e documentos do domínio correspondente.
- `04_ROADMAP/ROADMAP.md` e `PHASE_GATES.md`.
- `07_STATE/PROJECT_STATE.md`, `MISSION_BOARD.md`, `RISK_REGISTER.md`.
- Entregáveis/evidências de todas as dependências: M0003, M0008.

## 5. Tarefas detalhadas

1. Definir manifesto tipado de tool e versionamento.
2. Implementar registry determinístico, descoberta e validação de nomes/IDs.
3. Validar schema de input/output e limitar payload.
4. Implementar Policy Engine com deny-by-default e níveis de risco.
5. Vincular approval a ação/alvo/parâmetros exatos e validade.
6. Implementar dispatcher com timeout/cancelamento/limites.
7. Sanitizar output e auditar operação.
8. Criar tools de demonstração seguras e testes adversariais.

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

- [ ] **AC-M0009-01:** Tool desconhecida/schema inválido é rejeitado antes de executar.
  - Evidência: `07_STATE/EVIDENCE/M0009/AC-M0009-01.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [ ] **AC-M0009-02:** Nenhuma permissão implícita é concedida ao modelo/agent.
  - Evidência: `07_STATE/EVIDENCE/M0009/AC-M0009-02.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [ ] **AC-M0009-03:** Ação sensível requer approval válido vinculado à operação.
  - Evidência: `07_STATE/EVIDENCE/M0009/AC-M0009-03.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [ ] **AC-M0009-04:** Backend revalida permissão independentemente da UI.
  - Evidência: `07_STATE/EVIDENCE/M0009/AC-M0009-04.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [ ] **AC-M0009-05:** Timeout, cancelamento e limites são aplicados.
  - Evidência: `07_STATE/EVIDENCE/M0009/AC-M0009-05.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [ ] **AC-M0009-06:** Output inválido/excessivo é bloqueado ou truncado com status.
  - Evidência: `07_STATE/EVIDENCE/M0009/AC-M0009-06.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [ ] **AC-M0009-07:** Audit event registra operação sem vazar secrets.
  - Evidência: `07_STATE/EVIDENCE/M0009/AC-M0009-07.md` ou referência equivalente.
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
| M0009-R1 | Premissa ou dependência técnica divergente do estado real | Pode invalidar implementação | Confirmar em fonte oficial e ambiente real antes da decisão | OPEN |
| M0009-R2 | Evidência incompleta | Falsa conclusão | Manter AC como `NOT_VERIFIED` até validação | OPEN |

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

> ## Prompt autocontido para executar M0009

Você é o agente de desenvolvimento da Capri. Antes de atuar, leia `README.md`, `AGENTS.md`, `AI_RULES.md`, `QUICK_REFERENCE.md`, `01_GOVERNANCE/OPERATING_CONTRACT.md`, `01_GOVERNANCE/DEFINITION_OF_DONE.md`, `01_GOVERNANCE/SECURITY_RULES.md`, `01_GOVERNANCE/HUMAN_APPROVALS.md`, `01_GOVERNANCE/DECISION_LOG.md`, `02_PRODUCT/PRODUCT_VISION.md`, `02_PRODUCT/V1_SCOPE.md`, `02_PRODUCT/REQUIREMENTS.md`, `03_ARCHITECTURE/ARCHITECTURE_PRINCIPLES.md`, `04_ROADMAP/ROADMAP.md`, `07_STATE/PROJECT_STATE.md`, `07_STATE/MISSION_BOARD.md` e esta missão integralmente.

Confirme repo/branch/commit/working tree e que dependências (M0003, M0008) estão `DONE` com evidências. Execute exclusivamente **M0009 — Registro e execução controlada de ferramentas**. Objetivo: Implementar contratos e pipeline de execução de tools com validação e policy autoritativa. Resultado esperado: Registry, schemas, dispatcher, autorização, aprovação, timeout, cancelamento e audit. Siga tarefas, limites e ACs. Não invente estado, APIs, comandos ou resultados. Faça mudanças incrementais e preserve trabalho existente. Para tecnologias mutáveis, consulte a documentação oficial da revisão realmente usada. Não faça merge/publicação/ação sensível sem aprovação humana. Ao terminar, valide cada AC, atualize estado/board/risco/backlog/decisões, preencha este relatório e escreva o próximo prompt em `09_PROMPTS/NEXT_SESSION_PROMPT.md`. Apresente resumo, evidências, testes e limitações. Se bloqueado, pare no limite seguro e registre o próximo passo específico.

## Complemento de planejamento — execução unificada por modelos locais e remotos

Este complemento orienta a extensibilidade futura sem substituir os ACs originais de M0009 nem alterar a baseline aprovada da 1.0.

### Contrato único de tool calling
- A tool call retornada por qualquer provider é uma proposta não confiável, nunca autorização nem execução.
- Definir envelope interno independente do provider contendo snapshot de provider/model, conversation/turn/task IDs, provider call ID, tool ID e versão resolvidos pelo registry, argumentos tipados, digest e correlation ID.
- Cada adapter de provider apenas traduz o formato nativo para o envelope comum e traduz o resultado de volta. Não criar dispatchers, tool catalogs ou políticas paralelas por provider.
- Modelos locais/remotos, Skills e agentes passam pelo mesmo fluxo: registry, schema, canonicalização de target, Policy Engine, approval quando exigida, recheck backend, Effect Dispatcher, pós-condição e audit.
- IDs de sessão do provider não substituem IDs nem estado local da Capri.

### Fronteiras
- O modelo nunca recebe handles, tokens de acesso, permissões Windows ou acesso direto às APIs de filesystem/processo/UI.
- O catálogo amplo de arquivos e sistema será entregue em M0021. M0009 constrói o mecanismo comum sem antecipar todo o catálogo.
- Execução automática de operações LOW_RISK pertence à M0022 e depende de Change Request aprovada. M0009 não relaxa a aprovação vigente.
- Shell, scripts, binários e código fornecido pelo modelo continuam proibidos como mecanismo geral de execução.

### Critérios complementares de aceitação
- [ ] **AC-M0009-08:** Chamadas de ferramenta de providers distintos são normalizadas para o mesmo contrato tipado, preservando call ID, versão, argumentos e correlation ID.
  - Evidência: testes de contrato com adapters/fakes e fixtures de chamadas malformadas.
- [ ] **AC-M0009-09:** Nenhuma chamada local ou remota chega diretamente a adapter com efeitos; todas passam pelo mesmo Policy Engine e Effect Dispatcher.
  - Evidência: testes negativos que tentam invocar adapters por caminhos alternativos.
- [ ] **AC-M0009-10:** Resultado de tool só retorna ao modelo após validação e sanitização; UNKNOWN, timeout ou pós-condição divergente não são sucesso.
  - Evidência: testes de timeout, output inválido, resultado incerto e falha de pós-condição.
- [ ] **AC-M0009-11:** A autorização efetiva é recalculada no backend e não pode ser ampliada por schema, prompt, Skill, agente ou provider.
  - Evidência: testes de revogação durante execução e capability não concedida.
