# Registro de riscos vivo — Capri / estado após M0006

| ID | Risco | Prob. | Impacto | Mitigação | Estado |
|---|---|---|---|---|---|
| R-001 | Working tree local do usuário não observável | Alta | Alto | Não afirmar estado local; obter fotografia antes de qualquer alteração local | OPEN |
| R-002 | Compatibilidade Windows 10 22H2 não demonstrada | Alta | Alto | Não declarar suporte Win10 sem executar matriz aprovada | OPEN |
| R-003 | GPUI pré-1.0 e APIs sujeitas a breaking changes | Média | Alto | Pins exatos, lockfile e CI | MITIGATED |
| R-004 | Prompt injection em provider/browser/Skill | Alta | Crítico | Separação instrução/dado e policy futura | OPEN |
| R-005 | Side effect não autorizado | Média | Crítico | Deny-by-default e aprovação backend | OPEN |
| R-006 | Exposição de credenciais/histórico | Média | Crítico | Secret storage e minimização | OPEN |
| R-007 | Computer Use atua no alvo errado | Média | Crítico | Resolver target, preview, aprovação e pós-condição | OPEN |
| R-008 | Storage/migração perde dados | Média | Alto | Transação, backup/restore e testes | OPEN |
| R-009 | Dependência/licença/supply chain incompatível | Média | Alto | Review, lockfile, audit e SBOM | OPEN |
| R-010 | Distribuição não confiável | Média | Alto | Provenance, hash/assinatura e rollback | OPEN |
| M0006-R1 | Compatibilidade fora do runner gráfico não comprovada | Média | Alto | Conclusão limitada ao Windows 11 ARM64 com app x64 emulado; Win10 e Windows 11 x64 nativo pendentes | OPEN |
| M0006-R2 | Evidência de foco não equivale a teclado físico | Média | Médio | Documentado: Win32 PostMessage, `ForegroundActivationGranted=False`; validação física/assistiva futura | OPEN |
| M0006-R3 | DPI físico limitado ao runner de 96 DPI | Média | Médio | Escala 1,5× coberta apenas por teste simulado | OPEN |
| M0006-R4 | CI pós-merge ainda precisa ser confirmado | Baixa | Alto | Resolvido: run #170 SUCCESS no merge commit `f1e99da59acdb3cb46e9afe0501bc54f61968aa8`; job Windows x64 MSVC concluído | RESOLVED |

M0006 foi encerrada com 6/6 critérios PASS. Riscos residuais de plataforma e método permanecem explicitamente abertos e não foram mascarados. Riscos de providers/segredos continuam pertinentes à M0007 e devem ser reavaliados durante essa missão.
