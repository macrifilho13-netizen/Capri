# M0007 — Configuração e ciclo de vida dos provedores

**Fase:** P02  
**Ordem:** 06  
**Estado:** `IN_PROGRESS` — kickoff concluído; decisões nominais e de persistência em preparação.  
**Dependências:** M0005 (`DONE`), M0003 (`DONE`); M0006 (`DONE`) confirmada como contexto de shell.  
**Branch:** `mission/M0007-provider-lifecycle`.  
**Base inicial da branch:** `0b805d71ac73e3bd6a1b22853a8bda08132be8f1`.  
**Início:** 2026-12-17.

## 1. Objetivo

Permitir configurar provedores/modelos com credenciais protegidas e contratos estáveis.

## 2. Resultado esperado

Provider gateway com cadastro, validação, conectividade, erros e gerenciamento seguro de credenciais.

## 3. Por que esta missão existe

Esta missão transforma uma parte do roadmap em resultado verificável. Ela não autoriza executar trabalho de missões futuras. O foco é produzir a menor entrega completa que satisfaça os requisitos associados, mantenha a arquitetura e reduza os riscos descritos.

## 4. Entradas obrigatórias

- `AI_RULES.md` e `AGENTS.md`.
- `01_GOVERNANCE/OPERATING_CONTRACT.md`, `DEFINITION_OF_DONE.md`, `SECURITY_RULES.md`, `HUMAN_APPROVALS.md`.
- `01_GOVERNANCE/DECISION_LOG.md`.
- `02_PRODUCT/PRODUCT_VISION.md`, `V1_SCOPE.md`, `REQUIREMENTS.md`, `ACCEPTANCE_TRACEABILITY.md`, `OPEN_PRODUCT_DECISIONS.md`.
- `03_ARCHITECTURE/ARCHITECTURE_PRINCIPLES.md`, `PROVIDER_CONTRACT.md`, `CONFIGURATION_AND_FEATURE_FLAGS.md`, `STORAGE_AND_MIGRATIONS.md` e ADR-CAPRI-013 (Windows Credential Manager).
- ADR-CAPRI-010 (modular monolith) e ADR-CAPRI-011 (policy/egress).
- `04_ROADMAP/ROADMAP.md` e `PHASE_GATES.md`.
- `07_STATE/PROJECT_STATE.md`, `MISSION_BOARD.md`, `RISK_REGISTER.md`, `BACKLOG.md`, `DECISION_REGISTER.md`.
- Entregáveis/evidências das dependências M0005 e M0003, encerramento M0006 e estado remoto da `main`.

## 5. Tarefas detalhadas

1. Definir primeiro conjunto explícito de providers/models da 1.0, após resolver PD-M0002-01 com o responsável de produto.
2. Implementar configuração tipada e validação antes de persistir.
3. Integrar SecretStore Windows Credential Manager conforme ADR-CAPRI-013; resolver a subdecisão `CREDENTIALW.Persist` antes de fixar comportamento de gravação.
4. Implementar provider adapter/gateway e capabilities efetivamente declaradas e verificadas.
5. Mapear erros de auth, authorization, quota/rate limit, rede, timeout, provider e endpoint.
6. Criar testes de contrato com fakes e integração real opt-in, sem depender de credencial real em CI.
7. Exibir status e ações de conectar/desconectar/remover sem expor segredo.

## 6. Limites e não objetivos

- Não implementar escopo pertencente a outra missão.
- Não alterar baseline, arquitetura, permissões ou dependências críticas sem registrar decisão/CR.
- Não presumir que API, versão, modelo ou serviço funciona sem verificar fonte oficial e testar.
- Não descartar alteração preexistente do usuário.
- Não transformar protótipo, mock ou stub em alegação de funcionalidade pronta.
- Não armazenar credenciais em config, SQLite, logs, clipboard, prompts, export ou crash payload.
- Não aceitar defaults silenciosos de endpoint customizado ou persistência de credencial.
- Operações externas, destrutivas, privilegiadas, push, merge e publicação seguem `HUMAN_APPROVALS.md`.
- Se o estado real contradisser o plano, documentar a divergência e solicitar decisão apenas se irreversível/material.

## 7. Entregáveis

- Provider gateway funcional para o conjunto explicitamente aprovado.
- Configuração tipada e validação antes de persistir/ativar.
- SecretStore Windows seguro, com referência opaca e política de persistência aprovada.
- Provider adapters e mapa de capabilities verificadas, por modelo/endpoint/data.
- Testes de contrato, unidade, negativos e integração opt-in.
- Evidência por critério em `07_STATE/EVIDENCE/M0007/`.
- Relatório de execução atualizado neste arquivo.
- Atualização do estado, board, riscos, backlog, decisões e handoff.

## 8. Critérios de aceitação

- [ ] **AC-M0007-01:** Provider/model suportado está enumerado e versionado.
  - Evidência: `07_STATE/EVIDENCE/M0007/AC-M0007-01.md`.
  - Estado: `NOT_VERIFIED`.
- [ ] **AC-M0007-02:** Configuração inválida não é salva/ativada silenciosamente.
  - Evidência: `07_STATE/EVIDENCE/M0007/AC-M0007-02.md`.
  - Estado: `NOT_VERIFIED`.
- [ ] **AC-M0007-03:** Credencial não aparece em logs, export ou config texto puro.
  - Evidência: `07_STATE/EVIDENCE/M0007/AC-M0007-03.md`.
  - Estado: `NOT_VERIFIED`.
- [ ] **AC-M0007-04:** Falhas comuns são classificadas com mensagem acionável.
  - Evidência: `07_STATE/EVIDENCE/M0007/AC-M0007-04.md`.
  - Estado: `NOT_VERIFIED`.
- [ ] **AC-M0007-05:** Capabilities do provider não são presumidas nem inventadas.
  - Evidência: `07_STATE/EVIDENCE/M0007/AC-M0007-05.md`.
  - Estado: `NOT_VERIFIED`.
- [ ] **AC-M0007-06:** Testes de contrato cobrem sucesso, erro, timeout e cancelamento quando suportado.
  - Evidência: `07_STATE/EVIDENCE/M0007/AC-M0007-06.md`.
  - Estado: `NOT_VERIFIED`.

## 9. Plano de validação

- Validar cada entregável contra critério associado.
- Executar testes pertinentes em ambiente identificado; não substituir teste real por afirmação.
- Cobrir fluxo positivo, negativo, limites, timeout/cancelamento e regressão quando aplicável.
- Registrar comandos exatos, exit code, SHA e resumo de saída; sanitizar dados.
- Separar testes fake determinísticos de integração real opt-in.
- Se o recurso depender de serviço/credencial indisponível, registrar `NOT_VERIFIED` e impacto.
- Verificar a matriz Windows aprovada; não extrapolar resultados do runner para hardware/OS não testados.

## 10. Riscos e bloqueios específicos

| ID | Risco | Impacto | Mitigação/evidência | Estado |
|---|---|---|---|---|
| M0007-R1 | Provider/model nominal ainda não aprovado (PD-M0002-01) | Pode resultar em integração que não atende expectativa/custo/privacidade | Comparar opções e obter decisão explícita antes de fixar suporte | OPEN |
| M0007-R2 | CREDENTIALW.Persist permanece OPEN | Persistência de segredo pode divergir da expectativa do usuário | Propor SESSION/LOCAL_MACHINE/ENTERPRISE com trade-offs; não codificar default sem aprovação | OPEN |
| M0007-R3 | Endpoint não confiável ou egress fora do escopo selecionado | Exposição de contexto a host indevido | Loopback para provider local; HTTPS/origem verificados para remoto; sem endpoint custom permissivo | OPEN |
| M0007-R4 | Capabilities, rate limit e cancelamento diferem por modelo/versão | Falsa promessa ou estado inconsistente | Descobrir/testar por provider/model/endpoint e registrar data; desconhecido = unsupported | OPEN |

## 11. Relatório de execução

- Data: 2026-12-17.
- Repo: `macrifilho13-netizen/Capri`.
- Estado remoto observado: `main` em `0b805d71ac73e3bd6a1b22853a8bda08132be8f1` no início desta execução.
- Branch da missão: `mission/M0007-provider-lifecycle`, criada desse SHA.
- Working tree local do usuário: `NOT_VERIFIED`; a sessão utilizou GitHub API e não inspecionou um workspace local.
- Trabalho realizado até o kickoff: recuperação de contexto; leitura das entradas obrigatórias; inspeção de manifests, contratos e dependências existentes; pesquisa preliminar de Ollama/Qwen e Credential Manager; proposta técnica registrada em `07_STATE/EVIDENCE/M0007/PROVIDER_SELECTION_RESEARCH.md`.
- Código executável alterado: nenhum até o kickoff.
- Validações de M0007: nenhuma; CI ainda não iniciada.
- Critérios aprovados: 0/6.
- Critérios reprovados: 0.
- Critérios não verificados: 6.
- Gate imediato: decisão nominal PD-M0002-01 e subdecisão CREDENTIALW.Persist antes de fixar provider/model e política de escrita de segredos.
- Estado: `IN_PROGRESS`.

## 12. Encerramento

Aplicar DoD. Só alterar estado para `DONE` após todos os AC obrigatórios estarem `PASS` ou `N/A_APPROVED`, entregáveis revisados e riscos críticos resolvidos/aceitos. Se houver critério em aberto, estado permanece `IN_PROGRESS`, `IN_REVIEW` ou `BLOCKED`. Atualizar `07_STATE/PROJECT_STATE.md`, `MISSION_BOARD.md`, `RISK_REGISTER.md`, `BACKLOG.md` e `DECISION_REGISTER.md` quando aplicável.

## 13. Prompt de execução

> ## Prompt autocontido para executar M0007
>
> Você é o agente de desenvolvimento da Capri. Leia as entradas obrigatórias listadas nesta missão integralmente. Confirme o HEAD atual da `main`, PRs abertas, branch, SHA e working tree disponível (ou `NOT_VERIFIED`). Execute exclusivamente M0007.
>
> Primeiro, resolva PD-M0002-01 e CREDENTIALW.Persist com propostas claras e aprovação do responsável antes de fixar um provider/model nominal ou comportamento persistente de credenciais. Não peça nem grave segredo real no chat. Em seguida, implemente configuração tipada, SecretStore, provider adapter/gateway, capacidades verificadas, classificação de erros e testes de contrato. Siga limites da baseline, ADR-CAPRI-013, PROVIDER_CONTRACT e SECURITY_RULES. Não enviar dados para serviços externos sem aprovação específica. Não fazer merge/publicação sem autorização. Ao terminar, valide cada AC, atualize estado/board/risco/backlog/decisões, preencha o relatório e prepare handoff/prompt completo. Se bloqueado, mantenha critérios NOT_VERIFIED e registre a decisão exata necessária.
