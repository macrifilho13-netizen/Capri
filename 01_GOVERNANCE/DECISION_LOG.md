# Registro de decisões — Capri

Este documento preserva decisões do usuário e decisões técnicas futuras. Não sobrescrever decisão histórica: marcar SUPERSEDED e referenciar a nova.

| ID | Tema | Decisão vigente | Estado |
|---|---|---|---|
| DEC-001 | Produto | Capri será uma aplicação desktop própria | APPROVED |
| DEC-002 | Stack | Rust como linguagem principal e GPUI como framework de UI | APPROVED |
| DEC-003 | IA de desenvolvimento | ChatGPT no navegador conduz o trabalho com arquivos persistentes | APPROVED |
| DEC-004 | Repositório | Repositório do produto privado no GitHub | APPROVED |
| DEC-005 | Git | Branch por missão, Pull Request e merge com aprovação humana | APPROVED |
| DEC-006 | Plataforma | Windows 10 22H2 é a matriz-base solicitada; Windows 11 secundário | APPROVED WITH RISK |
| DEC-007 | Painel | Capri terá painel próprio de desenvolvimento/operação integrado | APPROVED |
| DEC-008 | Playbook | Guia exclusivo em Markdown, sem software gerenciador | APPROVED |
| DEC-009 | Escopo | Conduzir desenvolvimento até Capri 1.0 | APPROVED |
| DEC-010 | Acesso GitHub | Integração direta com GitHub, quando conectada/autorizada, em vez de fluxo manual como padrão | APPROVED WITH ACCESS CHECK |

## Contexto especial: DEC-006

A decisão de testar compatibilidade com Windows 10 22H2 é preservada. A decisão não declara que o sistema mantém suporte de segurança regular. A Microsoft indica fim do suporte geral em 14/10/2025 para as edições listadas; políticas LTSC/ESU são separadas. M0002/M0004/M0017 devem decidir posicionamento de release e registrar risco residual. Qualquer mudança para Windows 11 como plataforma mínima requer Change Request e aprovação.

## Contexto GPUI

Rust + GPUI é decisão aprovada. A versão/tag/commit concreta de GPUI ainda é decisão técnica a ser fixada em M0003/M0004, após conferir upstream. Não usar wildcard nem presumir estabilidade pré-1.0.

## Template para decisão futura

Registrar: ID, data, solicitante, contexto, opções, trade-offs, decisão, consequências, segurança, privacidade, compatibilidade, evidências, aprovador e gatilho de revisão. Use `08_TEMPLATES/ADR_TEMPLATE.md`.
