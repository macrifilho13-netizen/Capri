# Registro de riscos vivo — M0005 em andamento

| ID | Risco | Prob. | Impacto | Mitigação | Dono | Estado |
|---|---|---|---|---|---|---|
| R-001 | Working tree local não observável | Alta | Alto | Manter NOT_VERIFIED | Engenharia/usuário | OPEN |
| R-002 | Windows 10 22H2 sem suporte regular geral para edições abrangidas | Alta | Alto | Documentar ESU/LTSC e política de release | Produto | OPEN |
| R-003 | GPUI pré-1.0 com breaking changes | Alta | Alto | Pins exatos, lockfile, CI e testes | Arquitetura | OPEN |
| R-004 | Prompt injection via provider/browser/Skill | Alta | Crítico | Separação instrução/dado, tool policy e testes | Segurança | OPEN |
| R-005 | Side effect não autorizado | Média | Crítico | Deny-by-default e aprovação backend | Segurança | OPEN |
| R-006 | Exposição de credenciais/histórico | Média | Crítico | Secret storage, minimização e masking | Segurança | OPEN |
| R-007 | Computer Use atua no alvo errado | Média | Crítico | Resolver target, preview, aprovação e pós-condição | Computer Use | OPEN |
| R-008 | Storage/migração perde dados | Média | Alto | Transação, backup/restore e testes | Dados | OPEN |
| R-009 | Dependência/licença/supply chain incompatível | Média | Alto | Review, lockfile, audit e SBOM | Engenharia | OPEN |
| R-010 | Distribuição não confiável ou bloqueada | Média | Alto | Provenance, hash/assinatura e rollback | Release | OPEN |
| M0005-R1 | Captura visual válida da janela Capri ausente | Média | Alto | HWND verificado + PrintWindow e inspeção PNG | Engenharia | OPEN |
| M0005-R2 | GPUI 0.3.0 pré-1.0 pode divergir | Média | Alto | Pins, Cargo.lock v4 e CI --locked aprovadas | Engenharia | MITIGATED |
| M0005-R3 | Windows 11 ARM64 não é hardware x64 nativo | Média | Alto | Registrar x64 emulado; validar hardware nativo se requerido | Engenharia | OPEN |
| M0005-R4 | Evidência incompleta | Média | Alto | AC-02/03/04/05/06 comprovados; AC-01 sem PNG válido | Engenharia | OPEN |

M0005 segue IN_PROGRESS pelo gate visual AC-01 e revisão final. Riscos herdados permanecem.
