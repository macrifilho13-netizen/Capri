# Quadro de missões — Capri

**Atualizado:** 2026-12-17  
**Commit de integração do código M0006:** `f1e99da59acdb3cb46e9afe0501bc54f61968aa8`  
**M0006:** DONE — 6/6 AC PASS, PR #11 integrada.  
**Próxima missão ativa:** M0007 — IN_PROGRESS.

| ID | Fase | Estado | Progresso | Dependência | Observação |
|---|---|---|---:|---|---|
| M0001 | P00 | DONE | 100% (6/6) | — | Diagnóstico |
| M0002 | P00 | DONE | 100% (7/7) | M0001 | Baseline |
| M0003 | P00 | DONE | 100% (7/7 documental) | M0002 | Arquitetura/ADRs |
| M0004 | P01 | DONE | 100% (6/6) | M0003 | PR #8 |
| M0005 | P01 | DONE | 100% (6/6 PASS) | M0004 | PR #9 |
| M0006 | P02 | DONE | 100% (6/6 AC PASS) | M0005 | PR #11 merged |
| **M0007** | P02 | **IN_PROGRESS** | **0% AC PASS (6 NOT_VERIFIED)** | M0005, M0003 | Branch própria criada; decisões de provider/model e CredentialManager Persist abertas |
| M0008 | P02 | BLOCKED | 0% | M0006, M0007 | Aguarda M0007 |
| M0009–M0019 | P03–P06 | BLOCKED | 0% | Conforme missão | Não iniciar |

## Estado inicial da M0007

- Branch: `mission/M0007-provider-lifecycle`.
- Base: `0b805d71ac73e3bd6a1b22853a8bda08132be8f1`.
- Kickoff/documentação de início em `07_STATE/EVIDENCE/M0007/START.md`.
- Pesquisa de seleção em `07_STATE/EVIDENCE/M0007/PROVIDER_SELECTION_RESEARCH.md`.
- ACs: 0 PASS, 0 FAIL, 6 NOT_VERIFIED.
- Decisões necessárias antes de fixar implementação: PD-M0002-01 e ADR-CAPRI-013 / CREDENTIALW.Persist.
