# Estado persistente do projeto Capri

**Atualizado:** 2026-12-15 (America/Sao_Paulo)  
**Fase:** P02 — Shell e navegação.  
**Main:** `8727a235b442af404482c375938dcc27c04ea7e0`.  
**M0005:** DONE — seis ACs aprovados e integrados.  
**M0006:** IN_PROGRESS — seis ACs ainda NOT_VERIFIED.  
**Branch:** `mission/M0006-shell-navigation-visual-structure`.  
**HEAD:** `682384fa2f814fb310e426a6e564690d724d75ef`.  
**PR:** #11 Draft.

## Estado das missões

- M0001 DONE — 6/6.
- M0002 DONE — 7/7.
- M0003 DONE — 7/7 documental.
- M0004 DONE — PR #8 integrada.
- M0005 DONE — 6/6 PASS; PR #9 integrada.
- M0006 IN_PROGRESS — 0/6 PASS; CI e evidências pendentes.
- M0007 READY — não iniciar em paralelo.
- M0008–M0019 BLOCKED pelas dependências restantes.

## Estado técnico conhecido

| Área | Estado |
|---|---|
| Workspace | Quatro crates: Domain, Application, Infrastructure e Desktop |
| GPUI | 0.3.0 pareado; Cargo.lock v4 |
| Application | Runtime puro, sem I/O no bootstrap |
| Presentation | Shell inicial, seis rotas e regiões semânticas |
| Teclado | Tab/Shift+Tab e foco dedicado; novo teste automatizado ainda não aprovado |
| Estados | Empty/Loading/Error definidos; Empty exibido nos placeholders |
| Design | Tokens iniciais e documentação criada nesta revisão |
| CI M0006 | Run #126 falhou em rustfmt; correção em `682384f`; runs #127 push/PR em andamento |
| Screenshot M0006 | Ainda não capturado no HEAD atual |
| Resize/DPI | Ainda não testado |

## Limites

Windows 11 Enterprise ARM64 com binário x64 emulado não é hardware x64 nativo. Windows 10 22H2 não foi exercitado nesta validação. Não declarar compatibilidade dessas matrizes sem evidência própria. GPUI 0.3.0 continua pré-1.0.

## Histórico

2026-12-15: PR #9 integrada (merge commit `8727a23`), liberando M0006. PR #11 Draft criada. Implementação inicial e teste teclado registrados na branch da missão.
2026-12-16: Run #126 falhou em `cargo fmt --check` por espaçamento excedente antes de `assert_shell_regions_do_not_overlap`. Corrigido sem mudança funcional no commit `682384fa2f814fb310e426a6e564690d724d75ef`. Runs #127 push (#49685298439) e PR (#49685306734) estavam em andamento na última observação. Estado permanece IN_PROGRESS até 6/6 AC PASS.
