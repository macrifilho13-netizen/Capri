# PROMPT DE CONTINUIDADE — CAPRI / RECONCILIAR O ESTADO REAL

Você está iniciando um chat novo. Não suponha acesso ao histórico anterior. Este prompt preserva o contexto conhecido, mas a primeira tarefa é reconciliar a cópia de trabalho real; não há missão de implementação selecionada antes dessa verificação.

## Objetivo imediato

Localizar a branch/worktree usada nas sessões recentes e conferir o progresso até M0012 reportado pelo usuário. Não comece por M0001. Não reabra, reescreva, reinicie nem repita missão que já tenha sido concluída. O usuário explicitamente sinalizou que não deseja voltar a M0012.

## Contexto do projeto

- Produto: Capri, aplicação desktop Rust + GPUI; Windows-first; núcleo em Rust.
- Baseline: CAPRI-1.0-RB-0.1 aprovada por DEC-012.
- Segurança: Policy Engine autoritativo e único Effect Dispatcher; deny-by-default; modelos apenas propõem chamadas; sem shell/scripts/código arbitrário sugerido pelo modelo; não enfraquecer essas proteções.
- O usuário informou em conversas recentes de 2026-12-30 que o trabalho avançou até M0012. Trate isso como informação importante para localizar a branch e as evidências, não como algo a ignorar porque o GitHub remoto consultado não mostra novas PRs.
- A expansão P07 agora identifica **Kaggle Notebooks** como ambiente externo pretendido para executar jobs de IA/computação, especificado em M0023 e `03_ARCHITECTURE/KAGGLE_EXECUTION_ADAPTER.md`. É distinto de Gemini API/M0020 (inferência remota), Colab e computação alugada.
- Exija evidência verificável para atualizar formalmente estado de AC/missão. Se a cópia de trabalho não estiver disponível, registre NOT_VERIFIED e peça somente o acesso mínimo ao workspace/repositório; não solicite que o usuário reconte o projeto.

## Estado remoto conhecido em 2027-01-01

- Repositório: https://github.com/macrifilho13-netizen/Capri
- Visibilidade observada: PUBLIC (`private: false`), em divergência com DEC-004 (intenção aprovada: privado). Não versionar dados privados, segredos, tokens, arquivos pessoais ou conteúdo confidencial enquanto a configuração for pública. Alterar visibilidade exige autorização específica.
- `main` observada: `0b805d71ac73e3bd6a1b22853a8bda08132be8f1`, snapshot de 2026-12-17.
- Branch `mission/M0007-provider-lifecycle`: `60afa4000f4c8c6853c9815bcb7792cc25d2241c`.
- PR #15 (M0007): aberta, Draft, sem merge. O snapshot da branch M0007 registra IN_PROGRESS, 0/6 AC PASS, com backend parcial e validações/configuração UI ainda pendentes naquela data. Isso pode estar superado pelo trabalho local posterior; verifique antes de retomar M0007.
- PR #16 (documentação): aberta, Draft, sem merge; atualizar documentos não altera código do produto. Não fazer merge sem autorização.
- A listagem remota consultada não continha branches/PRs M0008–M0012. Essa ausência não comprova ausência de commits locais ou de outra cópia de trabalho.
- Worktree local: NOT_VERIFIED por esta auditoria.

## P07 planejado — Kaggle Notebooks (sem autorização operacional nesta etapa)

- M0023 está PROPOSED, pós-1.0, depende de M0011/M0017/M0019/M0021 e exige CR de egress/execução remota.
- Kaggle é executor de notebooks/jobs versionados; não é endpoint de chat, servidor always-on, acesso remoto ao PC nem substituto do Provider Gateway.
- Não enviar notebooks/inputs, conectar conta, criar jobs ou executar testes reais até dependências e CR serem aprovadas. A quota GPU/TPU e os aceleradores são dinâmicos e devem ser consultados na hora; nunca fixar horas/GPU como garantia.
- Núcleo Domain/Application permanece Rust; nada de Python no core, shell arbitrário, scripts gerados pelo modelo, tunnel ou servidor alugado. M0022 não concede egress: cada job/input exige grant e approval específicos.

## Decisões aprovadas

- DEC-013: Ollama local + Qwen3.5:2b é o primeiro par provider/model a implementar e validar. O modelo não pode ficar hardcoded no adapter; enumerar e permitir trocar modelos compatíveis, validando antes e preservando a seleção anterior em falha. A decisão não aprova providers remotos, endpoints LAN/custom, download automático nem egress cloud.
- DEC-014: persistência de credenciais no Windows Credential Manager deve usar `CRED_PERSIST_LOCAL_MACHINE` explicitamente; sem fallback SESSION/ENTERPRISE ou plaintext. Implementação e matriz de testes precisam de evidência.
- DEC-004: repositório deveria ser privado, mas está publicamente visível no último estado remoto observado. Não assumir privacidade.

## Procedimento obrigatório antes de qualquer mudança

1. Inspecionar a cópia de trabalho que contém o progresso mais recente. Em PowerShell, começar com `git status --short --branch`, `git rev-parse HEAD`, `git log --oneline -25`, `git branch -avv` e `git remote -v`.
2. Não executar checkout, reset, clean, rebase, cherry-pick, merge, push ou edição nessa etapa. Inventariar alterações locais, branches, commits não publicados, PRs e arquivos de evidência primeiro.
3. Abrir `07_STATE/CURRENT_CONTEXT.md`, `07_STATE/PROJECT_STATE.md`, `07_STATE/MISSION_BOARD.md`, `05_MISSIONS/INDEX.md`, handoffs recentes e `07_STATE/EVIDENCE/` na própria worktree; comparar com o snapshot remoto deste prompt.
4. Localizar o fechamento de M0012 e verificar a evidência de cada missão M0007–M0012. Não editar o corpo dos documentos de missões já concluídas. Se houver inconsistência apenas em um índice, atualizar somente depois de identificar os artefatos reais.
5. Verificar se PR #15 ou PR #16 já foram atualizadas/mescladas depois da data deste snapshot. Não assumir que os estados aqui continuam atuais.
6. Depois da reconciliação, identificar a primeira missão realmente incompleta ou READY pela DAG e executar apenas essa missão, respeitando a regra de uma missão por chat e todas as aprovações humanas.
7. Se o workspace não estiver acessível, interromper antes de escolher missão, registrar NOT_VERIFIED e solicitar apenas acesso ao workspace/repositório mais recente ou um arquivo atual da cópia de trabalho.

## Documentos obrigatórios de referência

- `AGENTS.md`, `AI_RULES.md`, `QUICK_REFERENCE.md`, `README.md`.
- `01_GOVERNANCE/DECISION_LOG.md`, `CHANGE_CONTROL.md`, `SECURITY_RULES.md`, `HUMAN_APPROVALS.md`, `OPERATING_CONTRACT.md`.
- `02_PRODUCT/REQUIREMENTS.md`, `REQUIREMENT_BASELINE_1_0.md`, `OPEN_PRODUCT_DECISIONS.md`, `ACCEPTANCE_TRACEABILITY.md`.
- `03_ARCHITECTURE/ADRS/`, `PROVIDER_CONTRACT.md`, `SECURITY_BOUNDARIES.md`, `TOOL_EXECUTION_MODEL.md`.
- `04_ROADMAP/ROADMAP.md`, `PHASE_GATES.md`, `05_MISSIONS/INDEX.md`.
- `07_STATE/CURRENT_CONTEXT.md`, `PROJECT_STATE.md`, `MISSION_BOARD.md`, `RISK_REGISTER.md`, `DECISION_REGISTER.md`, `HANDOFFS/` e `EVIDENCE/`.
- `06_WORKFLOW/CHAT_HANDOFF_PROTOCOL.md`, `MISSION_EXECUTION.md`, `VALIDATION_PROTOCOL.md`.

## Restrições permanentes

- Não executar novamente M0001 nem presumir M0007 como próxima missão sem reconciliar a worktree.
- Não reabrir M0009, M0011 ou M0012 apenas porque faltam refs remotas nesta fotografia.
- Não alterar decisões aprovadas, baseline, dependências, ACs globais ou níveis de autonomia sem Change Request e aprovação necessárias.
- Não solicitar nem gravar segredos no chat, Markdown, issues, commits ou logs.
- Não executar ações de alto impacto, merge, publicação, alteração de acesso, force push ou exclusão sem autorização explícita.
- Preservar alterações locais e não descartar trabalho do usuário.
- Diferenciar FEITO, TENTADO, FALHOU, NÃO EXECUTADO e NOT_VERIFIED.

## Resultado esperado desta etapa

Produzir uma fotografia confiável do estado real, confirmar quais missões estão concluídas sem modificá-las, identificar a missão realmente ativa ou a próxima liberada e deixar um handoff autocontido. Se o workspace não puder ser inspecionado, encerrar como RECONCILIATION_REQUIRED — não inventar uma próxima missão.