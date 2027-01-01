# M0007 — Configuração e ciclo de vida dos provedores

**Fase:** P02  
**Ordem:** 06  
**Estado:** `IN_PROGRESS` — 4/6 AC PASS após CI #222; configuração persistente e integração UI/segredos ainda pendentes.  
**Dependências:** M0005 (`DONE`), M0003 (`DONE`); M0006 (`DONE`) confirmada como contexto de shell.  
**Branch:** `mission/M0007-provider-lifecycle`.  
**Base inicial da branch:** `0b805d71ac73e3bd6a1b22853a8bda08132be8f1`.  
**Início:** 2026-12-17.

## 1. Objetivo

Permitir configurar provedores/modelos com credenciais protegidas e contratos estáveis, incluindo selecionar e trocar o modelo ativo sem acoplamento a um modelo nominal.

## 2. Resultado esperado

Provider gateway com cadastro, validação, conectividade, erros, gerenciamento seguro de credenciais e catálogo/seleção/troca validada de modelos.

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

1. Implementar e verificar o primeiro par aprovado (Ollama local + Qwen3.5:2b), sem codificar o ID do modelo no adapter; enumerar os modelos disponíveis e permitir trocar o modelo selecionado após validação.
2. Implementar configuração tipada e validação antes de persistir.
3. Integrar SecretStore Windows Credential Manager conforme ADR-CAPRI-013, passando explicitamente `CRED_PERSIST_LOCAL_MACHINE` em toda gravação; validar persistência, isolamento por usuário e falhas sem fallback.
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

- [x] **AC-M0007-01:** O par inicial está enumerado/versionado e o adapter não é fixado a um único modelo; a seleção de outro modelo disponível pode ser validada e ativada para novas requisições sem redirecionar requisições em andamento.
  - Evidência: `07_STATE/EVIDENCE/M0007/AC-M0007-01.md`.
  - Estado: `PASS`.
- [ ] **AC-M0007-02:** Configuração inválida não é salva/ativada silenciosamente; uma troca inválida não substitui o modelo ativo anterior.
  - Evidência: `07_STATE/EVIDENCE/M0007/AC-M0007-02.md`.
  - Estado: `NOT_VERIFIED`.
- [ ] **AC-M0007-03:** Credencial não aparece em logs, export ou config texto puro.
  - Evidência: `07_STATE/EVIDENCE/M0007/AC-M0007-03.md`.
  - Estado: `NOT_VERIFIED`.
- [x] **AC-M0007-04:** Falhas comuns são classificadas com mensagem acionável.
  - Evidência: `07_STATE/EVIDENCE/M0007/AC-M0007-04.md`.
  - Estado: `PASS`.
- [x] **AC-M0007-05:** Capabilities do provider não são presumidas nem inventadas.
  - Evidência: `07_STATE/EVIDENCE/M0007/AC-M0007-05.md`.
  - Estado: `PASS`.
- [x] **AC-M0007-06:** Testes de contrato cobrem sucesso, erro, timeout e cancelamento quando suportado.
  - Evidência: `07_STATE/EVIDENCE/M0007/AC-M0007-06.md`.
  - Estado: `PASS`.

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
| M0007-R1 | Adapter ou fluxo de seleção pode ficar acoplado ao Qwen3.5:2b e impedir troca futura | O produto ficaria limitado ao primeiro modelo aprovado | Adapter genérico por provider; model ID como configuração; catálogo, validação e troca com preservação da seleção anterior; testes com pelo menos dois modelos de fixture quando viável | OPEN |
| M0007-R2 | Persistência local selecionada pode não ser aplicada ou persistir incorretamente em todos os cenários Windows aprovados | Credenciais podem desaparecer, ficar acessíveis fora do escopo ou falhar sem diagnóstico | Definir explicitamente CRED_PERSIST_LOCAL_MACHINE; validar sessões, logoff/login, restart, outro usuário, perfil ausente e erros; falhar fechado | OPEN — implementação/testes pendentes |
| M0007-R3 | Endpoint não confiável ou egress fora do escopo selecionado | Exposição de contexto a host indevido | Loopback para provider local; HTTPS/origem verificados para remoto; sem endpoint custom permissivo | OPEN |
| M0007-R4 | Capabilities, rate limit e cancelamento diferem por modelo/versão | Falsa promessa ou estado inconsistente | Descobrir/testar por provider/model/endpoint e registrar data; desconhecido = unsupported | OPEN |

## 11. Relatório de execução

- Data: 2026-12-17.
- Repo: `macrifilho13-netizen/Capri`.
- Main/base da PR #15: `0b805d71ac73e3bd6a1b22853a8bda08132be8f1`.
- Branch: `mission/M0007-provider-lifecycle`.
- PR #15: Draft, aberta, sem merge; integração apenas após DoD e autorização humana separada.
- Working tree local do usuário: `NOT_VERIFIED`; esta execução usou a integração GitHub, sem acesso a um checkout local.
- Código de backend adicionado na branch: tipos de provider/model/capabilities; `ModelSelectionService` com validação de disponibilidade, capabilities, preservação do modelo anterior e snapshots imutáveis; adapter Ollama loopback-only para catálogo e metadados; adapter Windows Credential Manager com persistência Local explícita, leitura de volta da metadata e limite de blob.
- Probes adicionados: binário de integração Ollama, binário de credencial dummy e script para testar dois processos autenticados com tokens de logon novos do mesmo usuário.
- Testes associados: seleção/troca/snapshot; catálogo e capabilities; classes de erro HTTP/transporte; redaction de `SecretValue` e `SecretReference`; round-trip/update/delete e metadata Local em Windows.
- Limitações de entrega identificadas: ainda não existe fluxo de configuração tipada/persistente nem ligação das ações de Providers na UI; o probe não comprova logoff/login interativo, reinício do Windows ou isolamento entre usuários.
- CI anterior: run #191 no SHA `e70e34b76a2923ca05be5c57e5b79c27087aac99` terminou com os dois jobs Windows em sucesso e forneceu cinco capturas do smoke gráfico; não testou Ollama live nem novo logon.
- CI do HEAD `39b6f01b660d1468b3d19bbc472878781c05f681`: run #195 (push) passou por fmt/Clippy/testes/build e smoke nativo da janela, mas falhou ao preparar o usuário temporário para o teste de credenciais: o nome gerado tinha 26 caracteres e o Windows limita o nome local a 20. O erro ocorreu antes da criação da conta e antes de qualquer gravação de credencial; o nome foi encurtado para `CapriP_<10 hex chars>`.
- Run #196 (PR) compilou com sucesso o binário do probe Ollama, mas o passo PowerShell terminou antes de iniciar o servidor porque invocava `ollama version` em vez do argumento CLI `--version`. O job não provou catálogo, troca ou inferência. Os jobs Windows x64 e Windows 11 estavam em andamento no momento da inspeção; a execução de persistência do job x64 estava sujeita ao mesmo problema de nome.
- Correções preparadas para a próxima revisão: encurtar o nome da conta temporária; remover a chamada CLI de versão e não duplicar inferência; o binário Rust será a fonte única do teste `/api/generate`. Testes adicionais de timeout, classificação e mensagens acionáveis também foram preparados.
- Evidências individuais: `07_STATE/EVIDENCE/M0007/AC-M0007-01.md` a `AC-M0007-06.md`. Após CI #222: AC-01/04/05/06 `PASS`; AC-02/03 `NOT_VERIFIED`. A execução #222 supersede a pendência operacional registrada em #196 para o probe live; o ZIP do artefato foi registrado no log como enviado, mas não foi recuperado pela API nesta revisão.
- Critérios aprovados: 4/6 (AC-01, AC-04, AC-05, AC-06), conforme CI #222.
- Critérios reprovados: 0.
- Critérios não verificados: 2 (AC-02 e AC-03).
- Estado: `IN_PROGRESS`.

## 12. Encerramento

Aplicar DoD. Só alterar estado para `DONE` após todos os AC obrigatórios estarem `PASS` ou `N/A_APPROVED`, entregáveis revisados e riscos críticos resolvidos/aceitos. Se houver critério em aberto, estado permanece `IN_PROGRESS`, `IN_REVIEW` ou `BLOCKED`. Atualizar `07_STATE/PROJECT_STATE.md`, `MISSION_BOARD.md`, `RISK_REGISTER.md`, `BACKLOG.md` e `DECISION_REGISTER.md` quando aplicável.

## 13. Prompt de execução

> ## Prompt autocontido para executar M0007
>
> Você é o agente de desenvolvimento da Capri. Leia as entradas obrigatórias listadas nesta missão integralmente. Confirme o HEAD atual da `main`, PRs abertas, branch, SHA e working tree disponível (ou `NOT_VERIFIED`). Execute exclusivamente M0007.
>
> DEC-013 já aprovou Ollama local + Qwen3.5:2b como primeiro par, com requisito obrigatório de catálogo e troca posterior de modelo sem hardcode. Não tratar Qwen como modelo único. Aplicar a política já aprovada em DEC-014: CRED_PERSIST_LOCAL_MACHINE explícito, sem default/fallback; validar todos os cenários do ADR-CAPRI-013. Não peça nem grave segredo real no chat. Em seguida, implemente configuração tipada, SecretStore, provider adapter/gateway, capacidades verificadas, classificação de erros e testes de contrato, incluindo troca validada e snapshot de modelo por requisição. Siga limites da baseline, ADR-CAPRI-013, PROVIDER_CONTRACT e SECURITY_RULES. Não enviar dados para serviços externos sem aprovação específica. Não fazer merge/publicação sem autorização. Ao terminar, valide cada AC, atualize estado/board/risco/backlog/decisões, preencha o relatório e prepare handoff/prompt completo. Se bloqueado, mantenha critérios NOT_VERIFIED e registre a decisão exata necessária.


## Addendum de execução — CI #222 (revisão em 2027-01-01)

A execução #222, no SHA `60afa4000f4c8c6853c9815bcb7792cc25d2241c`, terminou SUCCESS em 3/3 jobs: Ollama live, Windows x64 MSVC e Windows 11 GUI smoke. Relatório: `07_STATE/EVIDENCE/M0007/CI-RUN-222-2026-12-17.md`.

**Estado atualizado:** 4/6 AC PASS (01, 04, 05, 06), 0 FAIL e 2 NOT_VERIFIED (02, 03). M0007 continua IN_PROGRESS. Gaps: configuração tipada/persistente, integração da UI Providers e inspeção end-to-end de logs/export/configuração. A matriz de logon confirmou apenas processos com novos tokens do mesmo SID; não confirmou isolamento entre usuários diferentes nem reboot completo.

Não houve build ou teste local nesta revisão; os resultados são exclusivamente do GitHub Actions. PR #15 continua Draft, sem merge.
