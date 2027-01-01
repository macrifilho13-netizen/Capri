# Contexto atual da Capri — reconciliação obrigatória

**Atualizado:** 2027-01-01 (America/Sao_Paulo)
**Estado da sessão:** RECONCILIATION_REQUIRED / PAUSED.
**Missão ativa:** NOT_VERIFIED — não selecionar nem iniciar missão até reconciliar o workspace mais recente.
**Playbook:** 2.2.0. **Baseline produto:** CAPRI-1.0-RB-0.1 APPROVED (DEC-012).

## Contexto de progresso informado pelo usuário

As conversas recentes de 2026-12-30 indicam que o trabalho de desenvolvimento avançou até M0012 e que o usuário não quer voltar a missões já concluídas, especialmente M0012. Essa informação deve ser preservada e usada para localizar o estado correto. Ela não foi descartada por falta de branches públicas, mas a worktree/checkout que contém esse progresso não estava acessível nesta auditoria; portanto, a confirmação formal das missões M0007–M0012 permanece NOT_VERIFIED nesta cópia documental.

**Regra:** não reabrir, reescrever, reiniciar ou reexecutar missão concluída por causa de uma fotografia antiga da main. Procurar primeiro o checkout, branch, handoffs e evidências mais recentes. Não declarar DONE sem provas nem declarar pendente apenas porque o trabalho não aparece no remoto consultado.

## Repositório e refs observados no GitHub

- Repositório: https://github.com/macrifilho13-netizen/Capri
- Visibilidade observada pela API em 2027-01-01: **público** (`private: false`). Isso diverge da DEC-004, que aprova repositório privado. Nenhuma alteração de visibilidade foi executada. Tratar todo o conteúdo como público até correção autorizada.
- `main`: `0b805d71ac73e3bd6a1b22853a8bda08132be8f1` (último commit remoto observado em 2026-12-17).
- `mission/M0007-provider-lifecycle`: `60afa4000f4c8c6853c9815bcb7792cc25d2241c`.
- PR #15: M0007, aberta, Draft, sem merge. A branch registra M0007 IN_PROGRESS, 0/6 AC PASS e 6 NOT_VERIFIED no último snapshot persistido em 2026-12-17.
- PR #16: atualização documental operacional, aberta, Draft, sem merge. Não contém implementação de código.
- Não foram encontradas branches/PRs remotas para M0008–M0012 na lista consultada. Isso não prova que o trabalho local ou em outro workspace não exista.
- Worktree local do usuário: NOT_VERIFIED; não foi acessada nesta sessão.

## Decisões aprovadas relevantes

- DEC-013: Ollama local + Qwen3.5:2b é o primeiro par provider/model a implementar e validar. Seleção de modelos deve ser substituível, dinâmica e desacoplada do ID Qwen. Sem download automático, providers remotos, endpoints LAN/custom ou egress cloud aprovados por essa decisão.
- DEC-014: Windows Credential Manager usa `CRED_PERSIST_LOCAL_MACHINE` explicitamente em todas as gravações. Não usar SESSION/ENTERPRISE como fallback nem plaintext. A aprovação não significa que os testes de persistência/isolamento estejam concluídos.
- DEC-004: repositório privado continua sendo a decisão aprovada; a configuração pública observada é uma divergência aberta.
- Policy Engine e Effect Dispatcher únicos, deny-by-default, sem scripts/shell arbitrário nem bypass de segurança continuam obrigatórios.

## Último estado funcional remoto conhecido

- M0001–M0006: DONE conforme commits, PRs e evidências já registradas.
- M0007: backend parcial descrito na PR #15 (catálogo/troca de modelos, adapter Ollama e SecretStore); configuração persistente, integração UI e verificações live ainda constavam pendentes no snapshot da branch. 0/6 AC PASS naquele snapshot.
- M0008–M0012: progresso até M0012 reportado pelo usuário, mas a worktree/evidências atuais precisam ser localizadas e reconciliadas. Não editar conteúdo dessas missões nesta revisão.
- M0013–M0019: estado de execução não determinado nesta auditoria; depende da reconciliação de M0007–M0012.
- M0020–M0023: propostas P07 pós-1.0. M0020 trata inferência remota via API; M0023 trata execução de jobs por Kaggle Notebooks e depende de M0011/M0017/M0019/M0021 e CR de egress. M0022 continua dependente de CR de autonomia; workflows Kaggle também exigem M0023 concluída.
- Kaggle não está autorizado operacionalmente nesta revisão: sem upload de dados, criação/submissão de notebook, uso de credenciais ou execução real.

## Próximo passo obrigatório

1. Acessar a cópia de trabalho usada nas sessões recentes e obter branch, HEAD, `git status`, histórico, refs, PRs e artefatos de M0007–M0012.
2. Inspecionar o registro de encerramento/evidências de M0012 sem reabrir ou modificar sua missão.
3. Confirmar quais commits e documentos já estão integrados, quais PRs permanecem pendentes e qual é a primeira missão realmente incompleta/liberada pela DAG.
4. Atualizar este contexto, o quadro e o índice somente depois da reconciliação baseada em evidência.
5. Manter PR #15 e PR #16 sem merge, e não alterar visibilidade/permissões do GitHub, até aprovação humana específica.

**Auditoria documental:** nenhuma alteração de código, build ou teste funcional foi executada. As missões concluídas não foram reabertas.