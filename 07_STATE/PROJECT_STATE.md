# Estado persistente do projeto Capri

**Atualizado:** 2026-12-16  
**Fase:** P02 — Shell e navegação.  
**Main:** `8727a235b442af404482c375938dcc27c04ea7e0`.  
**M0005:** DONE — 6/6 PASS, PR #9 integrada.  
**M0006:** 6/6 AC PASS; gate final de CI e revisão da PR pendente.  
**Branch:** `mission/M0006-shell-navigation-visual-structure`; **HEAD documental:** `655ab9d17a4b6c1dfac8ae2a1d00b43cc6c60b2f`.  
**PR #11:** OPEN/Draft. **PR #10:** OPEN/Draft, substituída.

## Estado técnico
| Área | Evidência |
|---|---|
| Shell | Oito rotas em quatro grupos; run #154 e capturas inspecionadas |
| Arquitetura | Fronteiras verificadas; GPUI somente em Desktop; unsafe_code proibido |
| Estados | Empty/Loading/Error testados |
| Teclado | Testes GPUI e smoke Tab/Enter via mensagens Win32; sem prova de teclado físico |
| Resize | 1040×759 inicial; 811×592 menor; 1019×744 maior |
| DPI/escala | 96 DPI físico; 1,5× simulado nos testes |
| Contraste | Testes automatizados WCAG AA, 4,5:1 |
| Windows 11 | Enterprise ARM64 com app x64 emulado |
| Windows 10 22H2 | Não executado |
| Windows x64 nativo | Não comprovado |

## CI
Run #154: https://github.com/macrifilho13-netizen/Capri/actions/runs/49822717531 — SUCCESS nos dois jobs. As evidências foram atualizadas depois do run; portanto o HEAD documental final precisa de nova execução CI antes de merge.

## Integração
Após CI verde no HEAD documental e revisão do diff, tornar PR #11 pronta, mesclar conforme autorização prévia, verificar CI pós-merge e fechar PR #10 sem merge.
