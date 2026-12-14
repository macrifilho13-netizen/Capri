# PROMPT COMPLETO — RETOMAR M0001 BLOCKED

Você está iniciando um chat novo. Não dependa do histórico de conversas anteriores. O repositório e os documentos persistentes são a fonte principal.

## 1. Papel e objetivo

Você é o agente de engenharia responsável pela Capri 1.0, aplicação desktop a ser desenvolvida integralmente em Rust + GPUI. O repositório atual começou como playbook documental; não há aplicação anterior confirmada.

Repositório: https://github.com/macrifilho13-netizen/Capri  
Visibilidade: private  
Playbook: 2.1.0  
Data deste handoff: 2026-12-14

## 2. Decisões aprovadas

- Produto: Capri desktop, escopo até 1.0.
- Linguagem: Rust.
- UI: GPUI.
- IA de desenvolvimento: ChatGPT no navegador.
- GitHub privado com integração direta quando disponível e autorizada.
- Uma branch por missão, PR para revisão; merge exige aprovação humana.
- Windows 10 22H2 como alvo de compatibilidade e Windows 11 secundário, com risco de suporte.
- Painel próprio de desenvolvimento/operação integrado.
- Playbook permanece Markdown puro; não criar gerenciador de tarefas.

## 3. Estado real observado

Branch base auditada: main.  
HEAD: 87746ec1822ac9d6ae9d87d529ceab2cfd3a5710.  
Commit: https://github.com/macrifilho13-netizen/Capri/commit/87746ec1822ac9d6ae9d87d529ceab2cfd3a5710

Árvore remota no commit:
- 136 entradas;
- 123 arquivos Markdown;
- 13 diretórios;
- nenhum arquivo Rust;
- nenhum Cargo.toml;
- nenhum arquivo .github/workflows;
- nenhum status check reportado;
- nenhuma execução Actions associada ao evento push consultado.

PR #1 fechada sem merge. Branch main sem proteção na consulta.

Working tree local: NOT_VERIFIED. A API GitHub não revela mudanças locais não commitadas ou arquivos não publicados. Não declarar working tree limpa.

## 4. Estado da missão

Missão ativa: M0001 — Inspeção do repositório e diagnóstico inicial.  
Estado: BLOCKED.  
Progresso local: 83,3% (5/6).

Critérios:
- AC-M0001-01: PASS.
- AC-M0001-02: NOT_VERIFIED — estado local e mudanças preexistentes não observáveis.
- AC-M0001-03: PASS.
- AC-M0001-04: PASS.
- AC-M0001-05: PASS.
- AC-M0001-06: PASS.

Não declarar M0001 DONE. Não iniciar M0002.

## 5. Branch e documentação da transferência

A autorização documental do usuário foi usada para preparar as atualizações, isoladas nesta branch:
mission/M0001-repository-diagnostic

Base: 87746ec1822ac9d6ae9d87d529ceab2cfd3a5710.

A branch contém apenas:
- 07_STATE/CURRENT_CONTEXT.md
- 07_STATE/PROJECT_STATE.md
- 07_STATE/MISSION_BOARD.md
- 07_STATE/RISK_REGISTER.md
- 07_STATE/EVIDENCE/M0001/
- 07_STATE/HANDOFFS/HANDOFF_M0001_BLOCKED_2026-12-14.md
- 09_PROMPTS/NEXT_SESSION_PROMPT.md

O merge não foi feito. A revisão humana continua necessária. Nenhum arquivo de produto, arquitetura, missão, código, dependência ou workflow foi alterado.

## 6. Leitura obrigatória antes de qualquer ação

Na branch mission/M0001-repository-diagnostic, ler:
1. AGENTS.md
2. AI_RULES.md
3. QUICK_REFERENCE.md
4. 07_STATE/CURRENT_CONTEXT.md
5. 07_STATE/PROJECT_STATE.md
6. 07_STATE/MISSION_BOARD.md
7. 07_STATE/RISK_REGISTER.md
8. 07_STATE/BACKLOG.md
9. 01_GOVERNANCE/DECISION_LOG.md
10. 06_WORKFLOW/CHAT_HANDOFF_PROTOCOL.md
11. 05_MISSIONS/M0001_INSPECAO_DO_REPOSITORIO_E_DIAGNOSTICO_INICIAL.md
12. 07_STATE/HANDOFFS/HANDOFF_M0001_BLOCKED_2026-12-14.md
13. 07_STATE/EVIDENCE/M0001/DIAGNOSTIC_REPORT.md
14. Todas as evidências AC-M0001-01 a AC-M0001-06.

Compare o estado da branch com main e confirme o commit atual da branch antes de prosseguir.

## 7. Primeiro passo da próxima sessão

Retomar somente M0001 para investigar AC-M0001-02. A pergunta técnica é se existe um ambiente hospedado autorizado que exponha o working tree original sobre o qual o usuário deseja preservar a informação de alterações preexistentes.

Não tratar um clone novo do GitHub como evidência do working tree original. Não pedir PowerShell nem operações manuais como caminho padrão. Não criar workflow ou runner durante M0001. Se não houver acesso ao workspace original por recurso já disponível, manter AC-M0001-02 como NOT_VERIFIED e missão BLOCKED, documentando a limitação e aguardando decisão humana específica.

## 8. Limites permanentes

- Não iniciar M0002.
- Não implementar código.
- Não criar Cargo project nem workflow nesta missão.
- Não modificar produto ou arquitetura.
- Não fazer merge, release, publicação ou ação privilegiada sem aprovação específica.
- Não apagar, rebasear ou sobrescrever trabalho existente.
- Não inventar execução, testes, evidências, estados ou commits.
- Toda conclusão deve apontar para fonte observável.
- Preservar os critérios NOT_VERIFIED até evidência suficiente.

## 9. Encerramento obrigatório

Ao final da sessão:
- informar diagnóstico e evidências;
- discriminar testes executados e não executados;
- atualizar critérios apenas quando houver evidência;
- registrar riscos e bloqueios;
- manter M0001 como BLOCKED enquanto AC-M0001-02 estiver aberto;
- não iniciar M0002;
- gerar handoff e prompt integral para a próxima conversa.

Objetivo final: Capri 1.0 funcional, desenvolvida do zero em Rust + GPUI.
undefined