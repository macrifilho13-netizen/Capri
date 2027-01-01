# Quadro de missões — Capri

**Atualizado:** 2027-01-01  
**Commit de integração do código M0006:** f1e99da59acdb3cb46e9afe0501bc54f61968aa8  
**M0006:** DONE — 6/6 AC PASS, PR #11 integrada.  
**Missão ativa:** M0007 — IN_PROGRESS; 4/6 AC PASS após CI #222, configuração persistente e integração UI ainda pendentes.

| ID | Fase | Estado | Progresso | Dependência | Observação |
|---|---|---|---:|---|---|
| M0001 | P00 | DONE | 100% (6/6) | — | Diagnóstico |
| M0002 | P00 | DONE | 100% (7/7) | M0001 | Baseline |
| M0003 | P00 | DONE | 100% (7/7 documental) | M0002 | Arquitetura/ADRs |
| M0004 | P01 | DONE | 100% (6/6) | M0003 | PR #8 |
| M0005 | P01 | DONE | 100% (6/6 PASS) | M0004 | PR #9 |
| M0006 | P02 | DONE | 100% (6/6 AC PASS) | M0005 | PR #11 merged |
| **M0007** | P02 | **IN_PROGRESS** | **4/6 AC PASS (2 NOT_VERIFIED)** | M0005, M0003 | CI #222 SUCCESS: Ollama live, testes de contrato, Credential Manager same-SID logon e GUI smoke; configuração persistente/UI pendentes |
| M0008 | P02 | BLOCKED | 0% | M0006, M0007 | Aguarda M0007 |
| M0009–M0019 | P03–P06 | BLOCKED | 0% | Conforme missão | Não iniciar |

## Estado da M0007

- Branch: mission/M0007-provider-lifecycle.
- Base no kickoff: 0b805d71ac73e3bd6a1b22853a8bda08132be8f1.
- PR #15: Draft, aberta, sem merge; implementação de backend e probes de validação adicionados.
- Par inicial aprovado em DEC-013: Ollama local + Qwen3.5:2b.
- Requisito adicional explícito: permitir enumerar e trocar modelos disponíveis sem hardcode do Qwen; validar a troca, preservar seleção anterior se falhar e não redirecionar requisições em curso.
- ACs após run #222: 4 PASS (01, 04, 05, 06), 0 FAIL e 2 NOT_VERIFIED (02, 03); fichas individuais atualizadas.
- Persistência selecionada em DEC-014: CRED_PERSIST_LOCAL_MACHINE; implementação backend existe, mas novos logons, isolamento entre usuários e restart permanecem sem prova.


## Atualização de evidência — 2027-01-01

- PR #15: HEAD `60afa4000f4c8c6853c9815bcb7792cc25d2241c`; run #222 SUCCESS, 3/3 jobs.
- M0007: AC-01, AC-04, AC-05 e AC-06 PASS; AC-02 e AC-03 NOT_VERIFIED; nenhum FAIL.
- A missão permanece IN_PROGRESS. Não iniciar M0008 antes do encerramento formal de M0007.
- Evidência detalhada: `07_STATE/EVIDENCE/M0007/CI-RUN-222-2026-12-17.md`.
