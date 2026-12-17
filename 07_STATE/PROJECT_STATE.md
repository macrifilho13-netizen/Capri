# Estado persistente do projeto Capri

**Atualizado:** 2026-12-17  
**Fase:** P02 — configuração e ciclo de vida dos provedores.  
**Commit de integração do código M0006:** `f1e99da59acdb3cb46e9afe0501bc54f61968aa8`.  
**Registro documental de encerramento:** PR #13 integrada após a CI pós-merge.  
**M0005:** DONE — 6/6 PASS, PR #9 integrada.  
**M0006:** DONE — 6/6 critérios PASS, PR #11 integrada, PR #10 encerrada sem merge.  
**M0007:** READY — próxima missão, ainda não iniciada.

## Estado técnico

| Área | Estado/evidência |
|---|---|
| Shell | Oito áreas em quatro grupos; testes de catálogo e smoke visual aprovados |
| Arquitetura | Fronteiras verificadas; GPUI somente em Desktop; unsafe_code proibido nas raízes de crate |
| Estados | Empty/Loading/Error distintos; testes GPUI aprovados |
| Teclado | Testes GPUI e smoke Tab/Enter por mensagens Win32; sem prova de teclado físico |
| Resize | 1040×759 inicial; 811×592 menor; 1019×744 maior |
| DPI/escala | 96 DPI físico; 1,5× simulado nos testes |
| Contraste | Testes automatizados WCAG AA, limiar 4,5:1 |
| Windows 11 | Smoke gráfico em Enterprise ARM64 com app x64 emulado |
| Windows Server | CI pós-merge em Server 2022 Datacenter AMD64; workspace validado |
| Windows 10 22H2 | Não executado |
| Windows 11 x64 nativo | Não comprovado |

## CI e integração M0006

- PR #11 merged: https://github.com/macrifilho13-netizen/Capri/pull/11.
- Merge commit/main: `f1e99da59acdb3cb46e9afe0501bc54f61968aa8`.
- Run #169 pré-merge: https://github.com/macrifilho13-netizen/Capri/actions/runs/50055526644 — SUCCESS nos dois jobs, incluindo GUI smoke e artefato de seis arquivos.
- Run #170 pós-merge: https://github.com/macrifilho13-netizen/Capri/actions/runs/50061108977 — SUCCESS; job Windows x64 MSVC aprovado. O job gráfico foi pulado por ser evento push.
- PR #10 fechada sem merge e marcada SUPERSEDED.
- Evidências e limitações detalhadas em `07_STATE/EVIDENCE/M0006/CLOSEOUT.md`.

## Próxima execução

M0007 — Configuração e ciclo de vida dos provedores — está READY, com dependências M0005 e M0003 satisfeitas. Antes de criar branch/alterar código, confirmar estado remoto, working tree acessível e ler entradas obrigatórias da missão, incluindo ADR-CAPRI-013 e decisões de produto pendentes em `OPEN_PRODUCT_DECISIONS.md`. Não presumir provider/model nem credenciais autorizadas.
