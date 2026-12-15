# Quadro de missões — M0005 em andamento

**Atualizado:** 2026-12-15  
**Main:** `002bf160344361b6191f7e3f6bceed31eaa69f8c`  
**Branch ativa M0005:** `mission/M0005-gpui-app-foundation`  
**HEAD validado:** `3f817233858c7433676d4fc125fc7026423a1fbc` (limpeza pendente CI)  
**PR #9:** https://github.com/macrifilho13-netizen/Capri/pull/9 — DRAFT.

| ID | Fase | Estado | Progresso documental | Dependências | Observação |
|---|---|---|---:|---|---|
| M0001 | P00 | DONE | 100% (6/6) | — | Diagnóstico concluído |
| M0002 | P00 | DONE | 100% (7/7) | M0001 | Baseline aprovada |
| M0003 | P00 | DONE | 100% (7/7 documental) | M0002 | Arquitetura e ADRs |
| M0004 | P01 | DONE | 100% (6/6) | M0003 | PR #8 integrada em main |
| M0005 | P01 | IN_PROGRESS | 83% (5/6 PASS) | M0004 | CI aprovado; falta observação visual em Windows desktop |
| M0006 | P02 | BLOCKED | 0% | M0005 | Shell |
| M0007 | P02 | BLOCKED | 0% | M0005, M0003 | Providers |
| M0008 | P02 | BLOCKED | 0% | M0006, M0007 | Conversação |
| M0009 | P03 | BLOCKED | 0% | M0003, M0008 | Tools |
| M0010 | P03 | BLOCKED | 0% | M0009 | Skills |
| M0011 | P03 | BLOCKED | 0% | M0009, M0010 | Agents/tasks |
| M0012 | P03 | BLOCKED | 0% | M0009, M0011 | Browser/MCP |
| M0013 | P04 | BLOCKED | 0% | M0003, M0004, M0009 | Computer Use read-only |
| M0014 | P04 | BLOCKED | 0% | M0013, M0011 | Computer Use controlado |
| M0015 | P04 | BLOCKED | 0% | M0006, M0011, M0013 | Painel |
| M0016 | P05 | BLOCKED | 0% | M0002, M0007, M0008 | Voz/avatar |
| M0017 | P06 | BLOCKED | 0% | M0012, M0014, M0015, M0016 | QA/security |
| M0018 | P06 | BLOCKED | 0% | M0004, M0005, M0017 | Distribuição |
| M0019 | P06 | BLOCKED | 0% | M0018 | Release |

DONE exige critérios e entregáveis concluídos. Progresso documental não equivale a implementação funcional. READY não autoriza início automático; seguir a DAG e exigir instrução explícita. Não mesclar PR sem aprovação humana específica.
