# Quadro de missões — Capri

**Atualizado:** 2027-01-01 (America/Sao_Paulo)
**Estado do quadro:** RECONCILIATION_REQUIRED — não selecionar missão até confrontar o workspace atual.

## Evidência remota acessível nesta auditoria

- main: 0b805d71ac73e3bd6a1b22853a8bda08132be8f1 (último commit observado em 2026-12-17).
- Branch mission/M0007-provider-lifecycle: 60afa4000f4c8c6853c9815bcb7792cc25d2241c.
- PR #15 — M0007: aberta, Draft, sem merge. O último estado persistido na branch registra M0007 IN_PROGRESS, 0/6 AC PASS e 6 NOT_VERIFIED.
- PR #16 — documentação operacional: aberta, Draft, sem merge. Esta revisão continua documental.
- A listagem remota consultada não apresentou branches/PRs para M0008–M0012. Isso não prova ausência de trabalho em checkout local ou em outra sessão.
- A worktree local do usuário não foi acessada nesta auditoria: NOT_VERIFIED.

## Estado por missão

| ID | Estado neste quadro | Evidência/observação |
|---|---|---|
| M0001 | DONE | Diagnóstico remoto e fechamento registrados. |
| M0002 | DONE | Baseline CAPRI-1.0-RB-0.1 aprovada por DEC-012. |
| M0003 | DONE | Arquitetura/ADRs documentais e evidências 7/7. |
| M0004 | DONE | PR #8 integrada; toolchain smoke documentado. |
| M0005 | DONE | PR #9 integrada; 6/6 PASS conforme fechamento registrado. |
| M0006 | DONE | PR #11 integrada; 6/6 AC PASS; limites de plataforma/método permanecem registrados. |
| M0007 | IN_PROGRESS (último estado remoto conhecido) | PR #15 Draft; backend parcial descrito na branch; 0/6 AC PASS no último snapshot de 2026-12-17. Pode ter sido superado por trabalho local posterior. |
| M0008 | RECONCILIATION_REQUIRED | O contexto recente do usuário indica que o projeto avançou; localizar relatório/evidências no workspace. |
| M0009 | RECONCILIATION_REQUIRED | Não reabrir nem modificar seu conteúdo histórico; verificar somente o estado e as evidências. |
| M0010 | RECONCILIATION_REQUIRED | Verificar no workspace atual; não inferir bloqueio a partir de main antiga. |
| M0011 | RECONCILIATION_REQUIRED | Preservar seu histórico; localizar evidência de fechamento se concluída. |
| M0012 | RECONCILIATION_REQUIRED | O usuário informou avanço até esta missão; localizar evidências sem reabrir ou reescrever seu documento. |
| M0013–M0019 | RECONCILIATION_REQUIRED | Estado depende da sincronização real de M0007–M0012; não selecionar por snapshots antigos. |
| M0020–M0022 | PROPOSED — P07 | Inferência remota, ferramentas locais e autonomia; pós-1.0. M0022 exige CR de autonomia. |
| **M0023** | **PROPOSED — P07** | **Kaggle Notebooks como executor remoto de jobs; depende de M0011/M0017/M0019/M0021 e CR de egress.** |

> RECONCILIATION_REQUIRED é um marcador de consistência documental, não um novo estado formal de missão. Não substitui READY, IN_PROGRESS, DONE, BLOCKED ou DEFERRED.

## Regras de continuidade

1. Não executar M0001 novamente: está concluída por evidência.
2. Não reabrir nem reescrever M0009, M0011 ou M0012 apenas porque não aparecem na listagem remota atual.
3. Primeiro localizar o checkout/branch usado nas sessões recentes, confirmar git status, HEAD, histórico, PRs e diretório de evidências.
4. Reconciliar cada missão com critérios e provas; somente depois atualizar estados e selecionar a próxima missão pela DAG.
5. Se a worktree não estiver acessível, manter a situação como NOT_VERIFIED e pedir apenas a conexão/acesso mínimo necessário, sem pedir ao usuário para recontar o histórico.
6. PR #15 e PR #16 permanecem Draft; nenhum merge foi executado ou autorizado por esta atualização.

## Próxima ação

**Recuperar o workspace e a branch mais recentes e localizar a evidência de encerramento de M0012.** A missão de implementação seguinte ainda não está selecionada neste quadro.