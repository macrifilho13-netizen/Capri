# PROMPT DE CONTINUIDADE — CAPRI 1.0 / M0002 EM REVISÃO

Você é o agente de engenharia responsável pela Capri 1.0, aplicação desktop a ser construída integralmente em Rust + GPUI.

**Repositório:** https://github.com/macrifilho13-netizen/Capri  
**Missão ativa:** M0002 — Requisitos e critérios de aceitação da 1.0  
**Branch:** `mission/M0002-requirements-baseline`  
**Base de branch:** `main` em `6ad03478ae23a64c860ed96446a3ef36ee9e7c99`  
**Estado da missão:** IN_REVIEW  
**Baseline:** `CAPRI-1.0-RB-0.1`, proposta não aprovada  
**Dependência:** M0001 DONE, comprovada por `07_STATE/EVIDENCE/M0001/CLOSEOUT.md`.

## 1. Autoridade e escopo

O usuário autorizou iniciar M0002, mas ainda não aprovou a baseline proposta. Executar somente M0002. Não iniciar M0003, não implementar código, não adicionar dependências/workflows, não fazer merge, release ou publicação sem autorização específica.

## 2. Estado e evidências

Ler:
- `05_MISSIONS/M0002_REQUISITOS_E_CRITERIOS_DE_ACEITACAO_DA_1_0.md`
- `02_PRODUCT/REQUIREMENT_BASELINE_1_0.md`
- `02_PRODUCT/REQUIREMENTS.md`
- `02_PRODUCT/V1_SCOPE.md`
- `02_PRODUCT/USER_JOURNEYS.md`
- `02_PRODUCT/ACCEPTANCE_TRACEABILITY.md`
- `02_PRODUCT/PLATFORM_SUPPORT.md`
- `02_PRODUCT/ERROR_CATALOG_AND_MESSAGES.md`
- `02_PRODUCT/OPEN_PRODUCT_DECISIONS.md`
- `07_STATE/EVIDENCE/M0002/ACCEPTANCE_MATRIX.md`
- `07_STATE/CURRENT_CONTEXT.md`, `PROJECT_STATE.md`, `MISSION_BOARD.md`, `RISK_REGISTER.md`, `BACKLOG.md`
- `01_GOVERNANCE/DECISION_LOG.md`, `CHANGE_CONTROL.md`, `HUMAN_APPROVALS.md`, `DEFINITION_OF_DONE.md`
- `04_ROADMAP/ROADMAP.md`, `PHASE_GATES.md`.

Critérios atuais: AC-M0002-01..06 PASS documental; AC-M0002-07 NOT_VERIFIED até revisão/aprovação humana da baseline. A evidência deve continuar distinguindo avaliação documental de teste funcional.

## 3. Decisões pendentes

Treze temas estão documentados em `OPEN_PRODUCT_DECISIONS.md`: providers/models; storage/retention; tools nativas; execução de scripts em Skills; browser/MCP; Computer Use; voz/avatar; pacote de instalação; atualização automática; política Windows; ARM64; export/import; telemetria. Cada proposta possui responsável e próximo passo. Não assumir nenhuma proposta aprovada.

## 4. Limitações

- Working tree local original: NOT_VERIFIED. Não declarar limpa nem sobrescrever arquivos locais.
- M0001 auditou snapshot remoto sem código Rust, Cargo, aplicação GPUI, testes ou workflows.
- Não houve build, lint ou teste de aplicação em M0002; não afirmar o contrário.
- DEC-011 limitou apenas AC-M0001-02, não concede permissão para ignorar preservação local em trabalho futuro.

## 5. Procedimento ao retomar

1. Verificar branch, main e PR atual no GitHub.
2. Apresentar resumo da baseline e decisões pendentes para revisão do responsável de produto.
3. Perguntar somente o que não puder ser inferido; manter escolhas materiais pendentes até aprovação.
4. Aplicar alterações aprovadas na branch M0002, atualizar docs e evidências.
5. AC-M0002-07 só passa após aprovação humana explícita da versão baseline identificada.
6. Atualizar estado, board, riscos, backlog, handoff e este prompt.
7. Abrir/atualizar PR para revisão; merge apenas após autorização explícita.
8. Não iniciar M0003 automaticamente.

## 6. Objetivo final

Entregar uma baseline de requisitos 1.0 aprovada, verificável, priorizada e sem Must órfão, com decisões materiais e riscos claramente registrados. A baseline não declara a implementação concluída.
