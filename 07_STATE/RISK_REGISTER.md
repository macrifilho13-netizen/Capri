# Registro de riscos vivo — Capri / M0006

| ID | Risco | Prob. | Impacto | Mitigação | Estado |
|---|---|---|---|---|---|
| R-001 | Working tree local original não observável | Alta | Alto | Preservar NOT_VERIFIED; obter snapshot antes de qualquer modificação local | OPEN |
| R-002 | Windows 10 22H2 fora do suporte geral para edições abrangidas | Alta | Alto | Registrar ESU/LTSC e política de release | OPEN |
| R-003 | GPUI pré-1.0 com breaking changes | Alta | Alto | Pins exatos, lockfile, build real, testes | MITIGATED |
| R-004 | Prompt injection via provider/browser/Skill | Alta | Crítico | Separação instrução/dado, policy e testes nas missões correspondentes | OPEN |
| R-005 | Side effect não autorizado | Média | Crítico | Deny-by-default e aprovação backend | OPEN |
| R-006 | Exposição de credenciais/histórico | Média | Crítico | Secret storage, minimização e masking | OPEN |
| R-007 | Computer Use atua no alvo errado | Média | Crítico | Resolver target, preview, aprovação e pós-condição | OPEN |
| R-008 | Storage/migração perde dados | Média | Alto | Transação, backup/restore e testes | OPEN |
| R-009 | Dependência/licença/supply chain incompatível | Média | Alto | Review, lockfile, audit e SBOM | OPEN |
| R-010 | Distribuição não confiável | Média | Alto | Provenance, hash/assinatura e rollback | OPEN |
| M0006-R1 | GPUI 0.3.0 API pode divergir | Alta | Alto | Build no Windows CI antes de qualquer PASS | OPEN |
| M0006-R2 | CI do workspace pode demorar ou travar | Média | Alto | Acompanhar logs/checks; não assumir sucesso | OPEN |
| M0006-R3 | Smoke atual não mede resize/DPI | Alta | Alto | Expandir script e capturar múltiplos tamanhos/DPI | OPEN |
| M0006-R4 | Windows 11 ARM64 usa binário x64 emulado | Alta | Médio | Delimitar evidência ao ambiente efetivo; não generalizar | OPEN |
| M0006-R5 | Windows 10 22H2 sem execução nesta missão | Alta | Alto | Não declarar suporte Win10 sem evidência real | OPEN |

M0005-R1/R4 fechados por Run #56 e PNG; M0005-R2 mitigado; M0005-R3 permanece como limitação de matriz. M0006 está IN_PROGRESS, 0/6 PASS; ACs não verificados não devem ser tratados como risco fechado.


## Atualização M0006 — 2026-12-16

A falha imediata de rustfmt no HEAD `1cc6200` foi corrigida por remoção de linha em branco excedente, commit `682384f`. Isso não fecha R-M0006-R1/R2: CI do novo HEAD ainda em andamento, build/tests GPUI e GUI smoke sem evidência final. Captura, resize/DPI e ativação por teclado ainda pendentes. Manter os riscos abertos até validação por logs e artefatos.
