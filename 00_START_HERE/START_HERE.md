# Comece aqui — Manual de operação da IA

## Objetivo do primeiro ciclo

Chegar a uma Capri 1.0 útil, segura, instalável e documentada, sem presumir que o repositório começa vazio nem que qualquer componente já existe. A primeira tarefa é descobrir a verdade do repositório.

## Sequência de leitura

1. `../README.md`, `../AGENTS.md`, `../AI_RULES.md` e `../QUICK_REFERENCE.md`.
2. `../01_GOVERNANCE/OPERATING_CONTRACT.md`, `DEFINITION_OF_DONE.md`, `HUMAN_APPROVALS.md`, `SECURITY_RULES.md`.
3. `../01_GOVERNANCE/DECISION_LOG.md` e `CHANGE_CONTROL.md`.
4. `../02_PRODUCT/PRODUCT_VISION.md`, `V1_SCOPE.md`, `REQUIREMENTS.md`, `PLATFORM_SUPPORT.md`.
5. `../04_ROADMAP/ROADMAP.md` e `PHASE_GATES.md`.
6. `../07_STATE/PROJECT_STATE.md`, `MISSION_BOARD.md`, `RISK_REGISTER.md`, `BACKLOG.md`.
7. A missão ativa e o índice em `../05_MISSIONS/INDEX.md`, sempre depois de reconciliar o estado real do projeto.
8. Prompts relevantes em `../09_PROMPTS/`.

## Como começar na prática

- Anexar/abrir este playbook no ChatGPT junto ao contexto do repositório Capri.
- Executar `09_PROMPTS/START_PROMPT.md`.
- Se houver acesso ao GitHub, confirmar identidade e repositório antes de qualquer modificação.
- Se não houver acesso, produzir um diagnóstico do que está disponível e registrar o bloqueio; nunca simular o conteúdo remoto.

## Seleção da missão inicial ou de retomada

**Não comece automaticamente pela M0001.** M0001 é a inspeção histórica inicial e só deve ser executada se o diagnóstico comprovar que ela ainda não foi concluída no estado autoritativo do projeto. Em repositório já em andamento, primeiro confronte `CURRENT_CONTEXT.md`, `PROJECT_STATE.md`, `MISSION_BOARD.md`, branches/PRs, handoffs e evidências com a worktree local disponível. Continue a missão realmente incompleta ou selecione a próxima `READY` pela DAG após validar dependências. Se snapshots divergirem ou a worktree não estiver acessível, marque a situação `NOT_VERIFIED`, preserve o conteúdo de missões concluídas e não reinicie o projeto do zero.

## O que constitui um avanço real

Um avanço precisa ter: artefato identificável, critério de aceitação associado, evidência atual, validação compatível e estado persistido. Documentos planejados não são funcionalidades implementadas. Uma compilação bem-sucedida não prova UX, segurança ou compatibilidade universal.

## Encerramento

Não encerrar sem indicar exatamente: missão e estado, o que mudou, o que não mudou, arquivos tocados, validações com resultados, critérios aprovados/falhos/não verificados, riscos e próximo passo executável.
