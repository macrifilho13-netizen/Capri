# Referência rápida — Capri

**Playbook 2.2.0.** O usuário abre um chat novo após cada missão; o contexto deve ser transferido explicitamente.

## Recuperação do estado
- Não há missão liberada fixa neste guia. Reconciliar CURRENT_CONTEXT, PROJECT_STATE, MISSION_BOARD, branches/PRs, evidências e worktree local antes de selecionar trabalho. M0001 é histórica e só se aplica se o diagnóstico inicial ainda não estiver comprovadamente concluído.
- Produto: desktop Rust + GPUI.
- DEC-013: primeiro par Ollama local + Qwen3.5:2b; permitir seleção/troca validada de modelos compatíveis; sem remoto/download automático.
- DEC-014: `CRED_PERSIST_LOCAL_MACHINE` explícito no Credential Manager; sem fallback SESSION/ENTERPRISE/plaintext.
- Windows: 10 22H2 como alvo de compatibilidade escolhido; Windows 11 secundário.
- GitHub: DEC-004 determina privado, mas a API retornou `private: false` em 2027-01-01. Tratar conteúdo como público até correção autorizada; não versionar segredos.
- IA de desenvolvimento: ChatGPT no navegador.
- Painel próprio integrado à Capri.
- Playbook apenas Markdown; sem runtime de gestão.

## Estados
BLOCKED = dependência pendente; READY = dependências DONE e escopo liberado; IN_PROGRESS = execução iniciada; IN_REVIEW = critérios em revisão; DONE = critérios obrigatórios aprovados; DEFERRED = adiamento autorizado, não equivale a DONE.

## Critérios
PASS, FAIL, NOT_VERIFIED, N/A_APPROVED. Sem evidência não há PASS. N/A exige justificativa e aprovação.

## Encerramento
Revisar diff/Git, rodar validações, preencher evidências, atualizar estado/board/riscos/backlog/decisões e escrever próximo prompt.

## Troca de chat
Ao concluir missão, não iniciar a próxima no mesmo chat. Atualizar CURRENT_CONTEXT, criar handoff e regenerar NEXT_SESSION_PROMPT com contexto integral para novo chat. Missão incompleta/bloqueada gera prompt de retomada da mesma missão. Ver `06_WORKFLOW/CHAT_HANDOFF_PROTOCOL.md`.