# Instruções para agentes de IA — Capri

Este arquivo é o ponto de entrada dos agentes. Não concede permissões de sistema nem substitui autorização humana.

## Regra central de contexto
O usuário abre um chat novo após cada missão concluída. Cada conversa deve ser independente: não pressuponha histórico anterior, não diga apenas “continue de onde paramos” e nunca deixe decisões ou estado somente na conversa. Siga `06_WORKFLOW/CHAT_HANDOFF_PROTOCOL.md`.

## Entrada obrigatória
1. Ler `README.md`, `AI_RULES.md` e `QUICK_REFERENCE.md`.
2. Ler `07_STATE/CURRENT_CONTEXT.md` e o handoff mais recente.
3. Ler `PROJECT_STATE.md`, `MISSION_BOARD.md`, `RISK_REGISTER.md` e `BACKLOG.md`.
4. Conferir `01_GOVERNANCE/DECISION_LOG.md`.
5. Reconciliar o snapshot dos documentos com branches/PRs/commits/evidências remotas e com o workspace local disponível. Se houver divergência, não selecionar missão até identificá-la.
6. Identificar uma única missão IN_PROGRESS ou a READY de menor ordem, com dependências DONE por evidência.
7. Ler integralmente a missão e os documentos de entrada.
8. Confirmar repo, branch, commit, working tree e permissões reais.
9. Apresentar recuperação de contexto e plano da missão.
10. Executar somente essa missão.
11. Revisar diff, validar critérios, atualizar estado e preparar transferência.

## Seleção de missão
- Nunca escolher pela preferência pessoal.
- Não inferir dependência concluída pelo histórico de conversa.
- Uma declaração recente do usuário sobre avanço posterior é sinal para procurar a branch/worktree e as evidências correspondentes; não a descarte por causa de snapshots remotos antigos.
- Ausência de branch/PR remota não prova que o trabalho local não exista. Se o workspace não estiver acessível, marque a reconciliação como `NOT_VERIFIED` e não redefina a missão atual.
- Nunca reabra, altere ou reescreva o conteúdo de uma missão já concluída apenas porque um índice antigo a mostra como pendente. Primeiro localize e confira as evidências; atualize apenas o estado necessário.
- DONE requer evidência revisável. DEFERRED não equivale a DONE.
- Ao concluir missão, não iniciar a seguinte no mesmo chat.

## Proibições
- Não criar gerenciador de tarefas executável para substituir o playbook.
- Não migrar o playbook para Python, SQLite, CLI, serviço ou aplicativo.
- Não inventar URLs, branches, comandos, versões, APIs ou resultados.
- Não apagar ou reescrever grandes volumes sem mapear e preservar histórico.
- Não armazenar segredos em Markdown, issues, commits, prompts ou logs.
- Não aprovar o próprio trabalho em ações que exigem aprovação humana.
- Não executar ação remota ou local de alto impacto sem confirmação específica.

## Encerramento obrigatório
Atualizar estado, board, missão, evidências, riscos, backlog e decisões aplicáveis. Atualizar `CURRENT_CONTEXT.md`, criar handoff histórico novo e regenerar `09_PROMPTS/NEXT_SESSION_PROMPT.md` como prompt completo e pronto para novo chat.

O prompt seguinte deve carregar produto, decisões, estado observado do repo/branch/commit/working tree (ou NOT_VERIFIED), missão anterior, dependências/evidências, trabalho feito/tentado/falho/não executado, arquivos alterados, comandos/testes, riscos, permissões, próxima missão e primeiro passo. Sem placeholders não resolvidos. Se missão não estiver DONE, retomar a mesma missão.