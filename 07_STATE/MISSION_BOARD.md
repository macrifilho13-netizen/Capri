# Quadro de missões — M0006 em andamento

**Atualizado:** 2026-12-15 (America/Sao_Paulo)  
**Main:** `8727a235b442af404482c375938dcc27c04ea7e0` — PR #9 integrada.  
**Branch ativa:** `mission/M0006-shell-navigation-visual-structure`  
**HEAD da atualização:** `682384fa2f814fb310e426a6e564690d724d75ef`  
**PR #11:** Draft; revisão humana e merge pendentes.

| ID | Fase | Estado | Progresso | Dependências | Observação |
|---|---|---|---:|---|---|
| M0001 | P00 | DONE | 100% (6/6) | — | Diagnóstico |
| M0002 | P00 | DONE | 100% (7/7) | M0001 | Baseline |
| M0003 | P00 | DONE | 100% (7/7 documental) | M0002 | Arquitetura/ADRs |
| M0004 | P01 | DONE | 100% (6/6) | M0003 | PR #8 integrada |
| M0005 | P01 | DONE | 100% (6/6 PASS) | M0004 | PR #9 integrada; run #58 aprovado |
| **M0006** | P02 | **IN_PROGRESS** | **implementação inicial; 0/6 PASS** | M0005 | PR #11 Draft; CI do HEAD atual em execução após correção de rustfmt |
| M0007 | P02 | READY | 0% | M0005, M0003 | Não iniciar em paralelo |
| M0008–M0019 | P02–P06 | BLOCKED | 0% | Conforme missão | Não iniciar antes das dependências |

## Evidência M0005 integrada

- PR #9: https://github.com/macrifilho13-netizen/Capri/pull/9
- Merge commit: `8727a235b442af404482c375938dcc27c04ea7e0`.
- Run #58: https://github.com/macrifilho13-netizen/Capri/actions/runs/49602334877 — ambos os jobs aprovados.

## M0006

- Run #126: falhou no `cargo fmt --check` (HEAD `1cc6200`); falha corrigida em `682384f`.
- Run #127 (push): https://github.com/macrifilho13-netizen/Capri/actions/runs/49685298439 — IN_PROGRESS na última consulta.
- Run PR: https://github.com/macrifilho13-netizen/Capri/actions/runs/49685306734 — IN_PROGRESS na última consulta.
- PR #11: https://github.com/macrifilho13-netizen/Capri/pull/11 — Draft.
- ACs: 0/6 PASS; 6 NOT_VERIFIED.

Não mesclar PR #11 sem aprovação humana explícita.
