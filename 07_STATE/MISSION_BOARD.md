# Quadro de missões — Capri

**Atualizado:** 2026-12-16  
**Main:** `8727a235b442af404482c375938dcc27c04ea7e0`  
**Branch M0006:** `mission/M0006-shell-navigation-visual-structure`  
**HEAD documental:** `655ab9d17a4b6c1dfac8ae2a1d00b43cc6c60b2f` · **PR #11:** OPEN/Draft · **PR #10:** OPEN/Draft

| ID | Fase | Estado | Progresso | Dependência | Observação |
|---|---|---|---:|---|---|
| M0001 | P00 | DONE | 100% (6/6) | — | Diagnóstico |
| M0002 | P00 | DONE | 100% (7/7) | M0001 | Baseline |
| M0003 | P00 | DONE | 100% (7/7 documental) | M0002 | Arquitetura/ADRs |
| M0004 | P01 | DONE | 100% (6/6) | M0003 | PR #8 |
| M0005 | P01 | DONE | 100% (6/6 PASS) | M0004 | PR #9 |
| **M0006** | P02 | **IN_PROGRESS — gate final** | **6/6 AC PASS** | M0005 | Evidências completas; CI no HEAD documental e revisão da PR pendentes |
| M0007 | P02 | READY | 0% | M0005, M0003 | Não iniciar |
| M0008–M0019 | P02–P06 | BLOCKED | 0% | Conforme missão | Dependências pendentes |

## M0006
- Run #154 pull_request: https://github.com/macrifilho13-netizen/Capri/actions/runs/49822717531 — SUCCESS.
- Artefato gráfico completo baixado e inspecionado: cinco PNGs + métricas.
- ACs: 6 PASS; limites de runner ARM64/x64 emulado, 96 DPI e Win32 documentados.
- Merge: somente após CI verde no HEAD documental final e revisão final do diff. Autorização do usuário já concedida.
