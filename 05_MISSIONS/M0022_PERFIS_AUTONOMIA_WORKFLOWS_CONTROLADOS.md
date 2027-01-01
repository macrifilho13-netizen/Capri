# M0022 — Perfis de autonomia e workflows autônomos controlados

**Fase:** P07 — expansão operacional pós-1.0  
**Ordem:** 22  
**Estado inicial:** PROPOSED — CHANGE REQUEST OBRIGATÓRIA.  
**Dependências:** M0011, M0014, M0015, M0017, M0019, M0020, M0021 e aprovação formal do CR de autonomia.

## 1. Objetivo

Permitir workflows operacionais completos sem pedir confirmação a cada operação inofensiva, preservando controle humano, limites explícitos e enforcement inviolável no Runtime.

## 2. Resultado esperado

Perfis de autonomia configuráveis, grants por tarefa/recurso/operação, execução automática restrita de LOW_RISK, approvals contextuais para ações sensíveis, auditoria, interrupção imediata e recuperação.

## 3. Perfis propostos

- **OBSERVAÇÃO:** inspeção e leitura dentro dos grants concedidos; nenhuma mutação.
- **ASSISTIDO:** prepara alterações e pode executar operações de baixo risco dentro do escopo autorizado. Operações sensíveis ou fora do grant exigem approval.
- **AUTÔNOMO CONTROLADO:** conduz workflow multi-etapa e executa LOW_RISK sem confirmação por etapa, somente dentro de autorização de tarefa delimitada, com orçamento, prazo, alvos e capabilities explícitos.

A classificação efetiva pertence à Policy Engine, nunca ao modelo. Texto da conversa, confiança do agente ou escolha do provider não concede autonomia.

## 4. Grants e limites

Cada grant inclui task ID e actor; recursos delimitados (raízes/pastas/arquivos/aplicações/domínios); operações/capabilities; classes de risco máximas; duração/expiração/revogação; budgets de tempo, iterações, tokens, bytes, chamadas e concorrência; condições de parada e pós-condições; data scopes permitidos por provider e condição de egress.

Permissões do agente filho são subconjuntos do grant pai. Nenhuma delegação amplia escopo, budgets ou risco. Revogação bloqueia novas chamadas e cancela operações compatíveis ainda não concluídas. Se uma tarefa usar Kaggle, o grant deve identificar separadamente a submissão do notebook, cada input enviado, o destino/visibilidade, a quota/recursos e a recuperação de outputs; dependência técnica de Kaggle só pode ser usada após M0023 concluída.

## 5. Matriz de confirmação

- READ_ONLY: permitido apenas nos recursos/dados concedidos.
- LOW_RISK: pode ser automático em AUTÔNOMO CONTROLADO quando dentro do grant, budget e deadline.
- SENSITIVE: sempre exige approval contextual, com operação, recurso, dados e efeito exatos.
- DESTRUCTIVE: exige preview, approval explícito e plano de recuperação/backup quando aplicável.
- UNKNOWN: deny.
- Ações privilegiadas, credenciais, autenticação, envio de dados fora do destino permitido, instalação/desinstalação, publicação, compras e operações financeiras permanecem bloqueadas ou exigem autorização específica independente. Modo autônomo não as libera.
- Submeter notebooks/jobs ao Kaggle, enviar inputs a terceiros ou baixar artefatos externos não é LOW_RISK automático por padrão; exige grant e approval contextual específicos, mesmo quando a tarefa pai esteja no perfil AUTÔNOMO CONTROLADO.

## 6. Controles obrigatórios do Runtime

- Policy Engine continua autoridade. Cada chamada revalida grant, versão da policy, target, digest de argumentos, orçamento, prazo e estado da tarefa.
- Effect Dispatcher permanece única entrada para efeitos externos. Não criar execução paralela para autonomia.
- Uma integração Kaggle, se aprovada e implementada em M0023, deve usar o mesmo Policy Engine/Effect Dispatcher. O modelo não pode submeter job, escolher visibilidade ou aumentar a lista de arquivos enviados por conta própria.
- Kill switch global e por tarefa, pause/resume e revogação funcionam independentemente do provider.
- Approval é single-use e vinculada ao intent exato; não há aprovação genérica para conversa, agente, ferramenta ou sessão.
- Falha de policy, audit ou persistência crítica resulta em deny/pause, não permissões permissivas.
- Não repetir side effects não idempotentes quando o resultado estiver UNKNOWN; reconciliar antes.
- Manter hard caps globais existentes, inclusive HARD_MAX_CONCURRENCY e MAX_ACTIVE_TOOL_WORKERS caso confirmados no código atual; nunca relaxá-los por perfil.
- Autonomia não habilita shell, scripts, binários ou código fornecido pelo modelo; não introduzir processo elevado, driver ou serviço persistente.

## 7. Entregáveis

- CR e ADR aprovados com threat model, alternativas e rollback.
- Matriz risco × operação × grant × perfil.
- Implementação no Policy Engine/Dispatcher existentes; migração versionada se necessária.
- Painel para grants, prazo, budget, estado, approvals e kill switch.
- Suite adversarial e evidências em 07_STATE/EVIDENCE/M0022/.

## 8. Critérios de aceitação

- [ ] **AC-M0022-01:** Sem CR aprovado, AUTÔNOMO CONTROLADO permanece indisponível e baseline vigente não é alterada.
- [ ] **AC-M0022-02:** Três perfis expõem capabilities distintas e a policy real impõe cada limite no backend.
- [ ] **AC-M0022-03:** LOW_RISK só executa automaticamente dentro de grant, alvo, budget e prazo válidos.
- [ ] **AC-M0022-04:** SENSITIVE exige approval contextual; DESTRUCTIVE exige preview e approval explícito; UNKNOWN é negado.
- [ ] **AC-M0022-05:** Agente filho não amplia capability, recurso, budget ou risco do parent.
- [ ] **AC-M0022-06:** Kill switch, pause, cancel e revoke interrompem novas ações e reportam operações em curso/incertas corretamente.
- [ ] **AC-M0022-07:** Timeout/interrupção não duplica side effects; UNKNOWN requer reconciliação.
- [ ] **AC-M0022-08:** Audit persiste quem autorizou o quê, para qual recurso, perfil, duração e resultado, sem conteúdo sensível desnecessário.
- [ ] **AC-M0022-09:** Providers locais/remotos estão sujeitos à mesma policy e não podem solicitar/conceder privilégios.
- [ ] **AC-M0022-10:** Nenhum modo habilita shell arbitrário, scripts, código do modelo, autoelevação ou bypass de segurança.
- [ ] **AC-M0022-11:** Uso do Kaggle, quando previsto em um workflow, depende de M0023 concluída, egress/grant próprios e approval contextual por job/inputs; não é liberado automaticamente pelo perfil de autonomia.

## 9. Riscos

- Confusão entre LOW_RISK e ação reversível.
- Grant excessivo ou excessivamente duradouro.
- Prompt injection induzir workflow fora do objetivo.
- Corrida entre revogação e operação em andamento.
- Estado UNKNOWN em ferramenta com efeito parcial.
- Pressão para ampliar budgets ou relaxar hard caps.

Mitigar com deny-by-default, grants curtos/específicos, target revalidation, audit durável, kill switch, reconciliação e testes negativos.

## 10. Limites e encerramento

Esta missão altera substancialmente a autonomia prevista na baseline 1.0, que exclui AUTOMATION_SESSION persistente e limita Computer Use a OBSERVE/ASSISTED_ACTION. Nenhum código ou política de produção pode ser alterado antes de Change Request e aprovação humana explícitas. Até lá, permanece PROPOSED e não libera dependências.
