# Quadro de missões — Capri

**Atualizado:** 2026-12-17  
**Commit de integração do código M0006:** `f1e99da59acdb3cb46e9afe0501bc54f61968aa8`  
**M0006:** DONE — merge commit `f1e99da`; PR #11 integrada.  
**PR #10:** fechada sem merge; SUPERSEDED.  
**Próxima missão:** M0007 — READY.

| ID | Fase | Estado | Progresso | Dependência | Observação |
|---|---|---|---:|---|---|
| M0001 | P00 | DONE | 100% (6/6) | — | Diagnóstico |
| M0002 | P00 | DONE | 100% (7/7) | M0001 | Baseline |
| M0003 | P00 | DONE | 100% (7/7 documental) | M0002 | Arquitetura/ADRs |
| M0004 | P01 | DONE | 100% (6/6) | M0003 | PR #8 |
| M0005 | P01 | DONE | 100% (6/6 PASS) | M0004 | PR #9 |
| **M0006** | P02 | **DONE** | **100% (6/6 AC PASS)** | M0005 | PR #11 merged; CI #169 pré-merge e #170 pós-merge SUCCESS |
| **M0007** | P02 | **READY** | **0%** | M0005, M0003 | Próxima missão; ainda não iniciada |
| M0008 | P02 | BLOCKED | 0% | M0006, M0007 | Aguarda M0007 |
| M0009–M0019 | P03–P06 | BLOCKED | 0% | Conforme missão | Não iniciar |

## Fechamento M0006

- PR #11: https://github.com/macrifilho13-netizen/Capri/pull/11 — merged.
- Commit de integração da implementação M0006: `f1e99da59acdb3cb46e9afe0501bc54f61968aa8`.
- PR #13 (documentação de fechamento): merged; registrou este quadro, as seis evidências e a liberação da M0007.
- PR #10: https://github.com/macrifilho13-netizen/Capri/pull/10 — closed sem merge, identificada como SUPERSEDED.
- Run #169: https://github.com/macrifilho13-netizen/Capri/actions/runs/50055526644 — pull_request SUCCESS, ambos os jobs; inclui smoke gráfico e seis arquivos de artefato inspecionados.
- Run #170: https://github.com/macrifilho13-netizen/Capri/actions/runs/50061108977 — push SUCCESS no merge commit; Windows x64 MSVC job aprovado. Job de desktop gráfico SKIPPED por condição de evento; smoke gráfico permanece comprovado pelo #169 no mesmo tree de código.
- ACs: 6/6 PASS. Relatório completo em `07_STATE/EVIDENCE/M0006/CLOSEOUT.md`.
- Limites de plataforma, DPI e método continuam registrados no risco; não foram convertidos em cobertura não testada.

## Seleção M0007

M0005 e M0003 estão DONE e são as dependências definidas para M0007. Pela regra de executar uma missão por vez e selecionar a menor ordem/ID READY, M0007 fica como próxima missão única. Nenhum trabalho de implementação M0007 começou neste commit documental.
