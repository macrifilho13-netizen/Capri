# Capri — AI Development Playbook

**Versão documental:** 2.2.0  
**Natureza:** manual operacional, especificação de trabalho e memória persistente para IA  
**Formato do playbook:** documentação Markdown. O playbook não é um gerenciador de missões e não possui CLI, banco de dados ou automação própria. O repositório também contém código-fonte Rust da aplicação Capri e seus artefatos de build/CI.

## Propósito
Este repositório reúne o código-fonte da aplicação desktop **Capri** e o playbook que orienta seu desenvolvimento até a release 1.0. O playbook torna o trabalho previsível, rastreável e verificável entre sessões independentes; não substitui o código, os testes nem as evidências da aplicação.

## Decisões estabelecidas
- Produto desktop Capri; escopo deste playbook: Capri 1.0.
- Produto implementado em Rust + GPUI.
- IA de desenvolvimento: ChatGPT no navegador.
- DEC-004 determina repositório privado. A consulta ao GitHub em 2027-01-01 observou `private: false` (público); até correção autorizada, tratar todo o conteúdo como público e não enviar segredos/dados confidenciais.
- Branch por missão, Pull Request e merge somente com aprovação humana.
- Windows 10 22H2 como alvo histórico/de compatibilidade a validar; Windows 11 secundário.
- Painel próprio de desenvolvimento/operação integrado à Capri.
- DEC-013: Ollama local + Qwen3.5:2b como primeiro par provider/model; seleção posterior de modelos compatíveis deve ser substituível, sem autorizar provider remoto/download automático.
- DEC-014: `CRED_PERSIST_LOCAL_MACHINE` explícito no Windows Credential Manager, sem fallback permissivo.
- Playbook exclusivamente Markdown.

## Avisos técnicos
O suporte regular geral do Windows 10 terminou em 14/10/2025 para as edições abrangidas; LTSC e ESU têm políticas específicas. Diferencie compatibilidade técnica de suporte de segurança. GPUI é pré-1.0 e pode ter breaking changes; fixe revisão e valide APIs da versão usada.

## Como começar
1. Leia `AGENTS.md` e `AI_RULES.md`.
2. Leia `00_START_HERE/START_HERE.md`.
3. Leia governança, decisões, requisitos e arquitetura.
4. Consulte `07_STATE/PROJECT_STATE.md` e `MISSION_BOARD.md`.
5. Leia `06_WORKFLOW/CHAT_HANDOFF_PROTOCOL.md`.
6. Copie o conteúdo integral de `09_PROMPTS/NEXT_SESSION_PROMPT.md` como primeira mensagem de um chat novo.
7. Reconcilie branch, commit, PRs, working tree e evidências antes de selecionar missão. M0001 é a inspeção histórica inicial e não deve ser repetida quando já concluída.

## Regra operacional
**Uma missão ativa por vez. Nenhuma conclusão sem evidências.**

## Estrutura
`apps/` aplicações; `crates/` núcleo Rust; `tooling/` ferramentas de desenvolvimento; `.github/` CI e automações de repositório; `00_START_HERE/` início; `01_GOVERNANCE/` governança; `02_PRODUCT/` produto; `03_ARCHITECTURE/` arquitetura; `04_ROADMAP/` roadmap; `05_MISSIONS/` 22 missões (19 da baseline 1.0 e 3 propostas P07 pós-1.0); `06_WORKFLOW/` processos; `07_STATE/` estado/handoffs; `08_TEMPLATES/` modelos; `09_PROMPTS/` prompts; `10_REFERENCES/` fontes.

## Limites
Os documentos de planejamento não provam que um recurso esteja implementado; a implementação deve ser confirmada no código, build e testes da revisão em questão. A existência do código-fonte no repositório também não prova que o workspace local esteja sincronizado ou que os testes atuais passem. O início de cada sessão deve descobrir e reconciliar o estado real antes de qualquer mudança. M0001 só é executada se a evidência indicar que o diagnóstico inicial ainda não foi concluído.

## Continuidade entre chats
O usuário abre novo chat após cada missão. Nenhuma missão depende do histórico anterior. Ao encerrar, atualizar CURRENT_CONTEXT, criar handoff histórico e regenerar NEXT_SESSION_PROMPT como prompt completo, preenchido e pronto para colar. Para missão incompleta, gerar prompt de retomada. Não escrever apenas “continue de onde paramos”.