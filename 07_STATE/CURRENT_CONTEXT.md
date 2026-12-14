# Contexto atual da Capri — fotografia inicial

**Esta é uma fotografia baseline do playbook, não um relatório de execução de software.** Deve ser atualizada após cada missão/sessão e lida no início de todo chat novo.

## Identificação
- Produto: Capri, aplicação desktop de IA e automação assistida.
- Release-alvo: Capri 1.0.
- Playbook: 2.1.0.
- Tipo de transferência: `BASELINE_INITIAL`.
- Data da fotografia: 2026-12-14.
- Missão autorizada: M0001 — Inspeção do repositório e diagnóstico inicial.
- Estado M0001: `READY`; nenhuma execução foi registrada neste pacote.

## Resumo executivo
O playbook orienta a construção da Capri a partir do estado real do repositório. O produto deve ser implementado em Rust + GPUI. O usuário trabalha com a IA pelo ChatGPT no navegador e abre um novo chat após cada missão. Portanto, cada missão termina com um handoff documental e um prompt integral, pronto para a próxima conversa. A conversa anterior não é memória oficial.

## Decisões vigentes
| Tema | Decisão | Fonte |
|---|---|---|
| Escopo | Exclusivo para Capri até 1.0 | `README.md`, `DECISION_LOG.md` |
| Produto | Aplicação desktop de IA/automação assistida | `02_PRODUCT/PRODUCT_VISION.md` |
| Linguagem | Rust | `DECISION_LOG.md` |
| UI | GPUI | `DECISION_LOG.md` |
| Chat de desenvolvimento | ChatGPT no navegador | `DECISION_LOG.md` |
| Repositório | Privado no GitHub | `DECISION_LOG.md`; repo específico não confirmado |
| Git | Branch por missão, PR, merge humano | `01_GOVERNANCE/GIT_WORKFLOW.md` |
| SO-base | Windows 10 22H2 como alvo de compatibilidade escolhido; Windows 11 secundário | `02_PRODUCT/PLATFORM_SUPPORT.md` |
| Painel | Painel próprio integrado à Capri | `DECISION_LOG.md` |
| Forma do playbook | Somente Markdown; sem software gestor | `README.md` |
| Mudança de chat | Um chat por missão; prompt de handoff obrigatório | `06_WORKFLOW/CHAT_HANDOFF_PROTOCOL.md` |

## Estado real do produto/repositório
| Informação | Estado |
|---|---|
| URL/identificador do repo | `NOT_VERIFIED` |
| Acesso GitHub nesta conversa | `NOT_VERIFIED` |
| Branch e commit | `NOT_VERIFIED` |
| Working tree | `NOT_VERIFIED` |
| Implementação GPUI | `NOT_VERIFIED` |
| Build/testes/CI | `NOT_VERIFIED` |
| Ferramentas, Skills e agentes | `NOT_VERIFIED` |
| Computer Use | `NOT_VERIFIED` |
| Painel Capri | Requisito aprovado; implementação `NOT_VERIFIED` |
| Implementação funcional confirmada | 0,0% por ausência de evidência neste baseline |

## Missões
- Nenhuma missão foi confirmada como concluída pelo baseline do playbook.
- M0001 é a única missão `READY`.
- Todas as demais missões permanecem bloqueadas pelas dependências descritas em `05_MISSIONS/INDEX.md` e `07_STATE/MISSION_BOARD.md`.

## Riscos que o primeiro chat deve conhecer
1. O repositório real ainda precisa ser identificado e inspecionado.
2. Windows 10 22H2 perdeu o suporte regular geral em 14/10/2025; compatibilidade e suporte de segurança não são equivalentes.
3. GPUI é pré-1.0 e requer revisão/versão fixada e verificação de API.
4. Requisitos detalhados precisam ser confirmados em M0002 após o diagnóstico.
5. Integrações e permissões devem ser verificadas novamente em cada chat novo.

## Próximo passo único
Abrir um novo chat no ChatGPT, colar integralmente `09_PROMPTS/NEXT_SESSION_PROMPT.md` e garantir que a IA tenha acesso autorizado ao repositório/arquivos. O novo chat executará somente M0001 em modo de inspeção read-only.

## Regra de atualização
Ao final de cada missão, substituir esta fotografia por uma versão atualizada baseada em fatos, mantendo desconhecidos como `NOT_VERIFIED`. Registrar a transição na pasta `07_STATE/HANDOFFS/` e regenerar `09_PROMPTS/NEXT_SESSION_PROMPT.md`.
