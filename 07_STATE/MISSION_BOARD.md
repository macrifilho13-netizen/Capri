# Quadro de missões — Capri

> **Atualização M0007-R5 — 2027-01-01:** a pesquisa de `bcode_confined_fs 0.0.1-alpha.1` encontrou handle-relative I/O e hard-link count, mas o backend Windows usa `SHARE_ALL` com `FILE_SHARE_DELETE`, não garante bloqueio de rename/remove concorrente e herda MPL-2.0. Não foi adotado. CI #255 terminou CANCELLED (tentativa 3); CI #252 passou 3/3 em HEAD anterior, sem testes R5. M0007 segue 4/6 PASS; AC-02/03 NOT_VERIFIED; M0008 BLOCKED. Nenhum código alterado.


**Atualizado:** 2027-01-01 — CI #252.
**Commit de integração do código M0006:** f1e99da59acdb3cb46e9afe0501bc54f61968aa8.
**M0006:** DONE — 6/6 AC PASS, PR #11 integrada.
**Missão ativa:** M0007 — IN_PROGRESS; 4/6 AC PASS; 2 NOT_VERIFIED (AC-02/03).

| ID | Fase | Estado | Progresso | Dependência | Observação |
|---|---|---|---:|---|---|
| M0001 | P00 | DONE | 100% (6/6) | — | Diagnóstico |
| M0002 | P00 | DONE | 100% (7/7) | M0001 | Baseline |
| M0003 | P00 | DONE | 100% (7/7 documental) | M0002 | Arquitetura/ADRs |
| M0004 | P01 | DONE | 100% (6/6) | M0003 | PR #8 |
| M0005 | P01 | DONE | 100% (6/6 PASS) | M0004 | PR #9 |
| M0006 | P02 | DONE | 100% (6/6 AC PASS) | M0005 | PR #11 integrada |
| **M0007** | P02 | **IN_PROGRESS** | **4/6 AC PASS (2 NOT_VERIFIED)** | M0005, M0003 | CI #252 SUCCESS 3/3: workspace, Credential Manager same-SID, GUI smoke Windows 11 ARM64/x64, Ollama live; R5 bloqueia AC-02/03 |
| M0008 | P02 | BLOCKED | 0% | M0006, M0007 | Aguarda encerramento formal de M0007 |
| M0009–M0019 | P03–P06 | BLOCKED | 0% | Conforme missão | Não iniciar |

## Estado da M0007

- Branch: mission/M0007-provider-lifecycle; HEAD validado: 07c4f9b2b1d21c4f11308bd542e07c7932569726.
- PR #15: Draft, aberta, sem merge.
- Par inicial aprovado em DEC-013: Ollama local + Qwen3.5:2b; troca de modelo continua genérica e validada.
- ACs: 01, 04, 05 e 06 PASS; 02 e 03 NOT_VERIFIED; 0 FAIL.
- Configuração versionada e UI de preferência estão implementadas; CI #252 passou os testes do workspace no HEAD atual.
- M0007-R5 permanece OPEN: reparse points/junctions, hard links e TOCTOU não estão cobertos pela implementação atual; bloqueia aprovação de AC-02/03.
- CI #252: https://github.com/macrifilho13-netizen/Capri/actions/runs/53188391594; evidência em 07_STATE/EVIDENCE/M0007/CI-RUN-252-2027-01-01.md.
- Não iniciar M0008; não alterar/reabrir missões concluídas; não fazer merge sem revisão/DoD e autorização aplicável.
