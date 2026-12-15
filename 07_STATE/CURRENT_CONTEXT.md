# Contexto atual da Capri — M0003 em revisão

**Atualizado em:** 2026-12-14 (America/Sao_Paulo)  
**Playbook:** 2.1.0  
**Tipo de transferência:** MISSION_IN_PROGRESS / IN_REVIEW  
**Missão ativa:** M0003 — Arquitetura de referência e decisões técnicas  
**Estado:** IN_REVIEW — AC-M0003-01..07: 7/7 PASS documental  
**Branch:** mission/M0003-architecture-reference  
**Base de main:** b7288368d53eeb72cc72c6b7be70b75e6a47ee80  
**Último commit de evidência anterior à sincronização de estado:** f4461495c8c5b95efbd6632ff42dfcb435faadf4  
**Implementação funcional confirmada:** 0,0%; M0003 não criou código.

## 1. Estado das missões

- M0001: DONE, 6/6 PASS.
- M0002: DONE, 7/7 PASS; PR #4 e #5 integradas.
- M0003: IN_REVIEW, 7/7 PASS documental; branch própria; PR em revisão/aguardando integração autorizada.
- M0004–M0019: permanecem bloqueadas pelas dependências.

## 2. Arquitetura entregue

Documento canônico: 03_ARCHITECTURE/REFERENCE_ARCHITECTURE_1_0.md.

Topologia de referência: modular monolith de quatro crates no mesmo processo:
- capri-domain: regras e invariantes puros;
- capri-application: use cases, ports, policy e contratos;
- capri-infrastructure: adapters concretos;
- capri-desktop: GPUI, Presentation e composition root.

Policy central e único Effect Dispatcher; provider egress com gate de dados separado. SQLite é a engine local de referência; Windows Credential Manager guarda credenciais de provider por referência opaca. UI Automation fica em worker COM MTA; GPUI não recebe ponteiros COM.

## 3. ADRs

- ADR-CAPRI-010..015: APPROVED no escopo técnico da missão.
- ADR-CAPRI-016: PROPOSED — criptografia adicional, retenção e backup aguardam decisão explícita do responsável de produto.

## 4. Evidências

07_STATE/EVIDENCE/M0003 contém AC-M0003-01.md até AC-M0003-07.md. Os sete critérios estão PASS no nível arquitetural/documental. Evidência 06 cita documentação oficial GPUI, Rust, Microsoft e SQLite.

Nenhum build, Cargo, lint, unit test, integration test ou teste de runtime foi executado. Não existem alegações de implementação concluída.

## 5. Decisões e riscos ainda abertos

- M0004 deve fixar Rust/MSVC/Windows SDK, versão pareada GPUI/gpui_platform, wrapper SQLite e versão embutida.
- M0005 deve criar workspace e validar build/janela em Windows real.
- M0009 implementará Policy/Dispatcher e testes de side effects.
- M0013/M0014 validarão Computer Use e UI Automation em ambiente real.
- Retenção temporal, backup recorrente, retention de backups e criptografia adicional de histórico permanecem decisão do responsável de produto em ADR-CAPRI-016/PD-M0002-02.
- Working tree local original permanece NOT_VERIFIED.
- Windows 10 22H2 mantém risco de lifecycle documentado em DEC-006.

## 6. Próximo passo e autoridade

Revisar a PR da branch mission/M0003-architecture-reference e confirmar que a PR baseia-se no HEAD esperado. Merge requer autorização humana específica; não inferir a partir das aprovações das PRs #4 ou #5.

M0004 permanece BLOCKED até M0003 ser integrada e formalmente DONE. Mesmo após isso, exigir instrução explícita do usuário para iniciar M0004. Não implementar código de missão futura neste handoff.
