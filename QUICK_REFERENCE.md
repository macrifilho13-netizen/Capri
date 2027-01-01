# Referência rápida — Capri

**Playbook 2.1.0.** O usuário abre um chat novo após cada missão; o contexto deve ser transferido explicitamente.

## Estado inicial
- Missão liberada: M0001 (inspeção read-only).
- Produto: desktop Rust + GPUI.
- Windows: 10 22H2 como alvo de compatibilidade escolhido; Windows 11 secundário.
- GitHub: privado; integração direta quando conectada/autorizada; branch por missão; PR; merge humano.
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

## Extensão opcional para agendamento de prompts
- **Agent Continue — Background Prompt Scheduler:** [instalação na Chrome Web Store](https://chromewebstore.google.com/detail/agent-continue-background/jgjoeiidbnpmgbbhhmphicehbcdgbhga).
- **Repositório Capri a usar nas retomadas:** [lmacrifilho-prog/Capri](https://github.com/lmacrifilho-prog/Capri). Não usar [macrifilho13-netizen/Capri](https://github.com/macrifilho13-netizen/Capri) como destino de continuação: esse repositório não contém as evidências de conclusão da M0012.
- **Referência com M0012 concluída:** branch `integration/M0012-browser-supply-chain` do repositório correto; M0012 está `DONE`, com 7/7 PASS exclusivamente para FR-014-MCP. Browser permanece fora desse aceite e é acompanhado separadamente em M0017A.
- **Estado de integração:** a PR #32 da branch de integração M0012 está Draft/aberta/não mesclada. A evidência de M0012 não deve ser descrita como integrada à `main`, nem essa referência autoriza merge automático. Confira o HEAD, branches e handoff antes de continuar.
- **Código-fonte upstream da extensão (endereço canônico):** [Spartina-Technology/agent-continue](https://github.com/Spartina-Technology/agent-continue). O endereço anterior [1235357/agent-continue](https://github.com/1235357/agent-continue) redireciona para esse repositório.
- Ferramenta de terceiros, opcional e independente do produto Capri; não é dependência de build nem componente da arquitetura Rust/GPUI.
- O projeto upstream descreve agendamento multi-aba para várias conversas/serviços de chat. Isso não deve ser tratado como garantia de criação automática de novas conversas do ChatGPT; o handoff oficial da Capri continua em `09_PROMPTS/NEXT_SESSION_PROMPT.md`.
- **Separar os dois componentes:** o agendador do navegador funciona sem o Windows Bridge. O Bridge é um runtime local separado, com superfícies para PowerShell, arquivos, SSH e, quando habilitado, controle da área de trabalho. Não instalar, parear nem habilitar o Bridge como parte da instalação básica da extensão.
- Não conceder permissões opcionais, acesso a arquivos/PowerShell, SSH, desktop ou aprovações automáticas sem revisão de segurança e autorização específica. A integração do Bridge não é uma sandbox e atua com os privilégios da conta Windows autorizada.
- Consultar a [política de privacidade](https://github.com/Spartina-Technology/agent-continue/blob/main/PRIVACY.md) e a [política de segurança](https://github.com/Spartina-Technology/agent-continue/blob/main/SECURITY.md) antes de ativar recursos além do agendador.
