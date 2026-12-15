# Estado persistente do projeto Capri

**Atualizado:** 2026-12-15  
**Fase:** P01 — Fundação  
**Missão ativa:** M0005 IN_PROGRESS — 5/6 PASS; AC-01 aguarda PNG visual válido.  
**Main:** 002bf160344361b6191f7e3f6bceed31eaa69f8c  
**Branch:** `mission/M0005-gpui-app-foundation`  
**HEAD de código/CI:** `f266e96b71525007386209dfd0b6c35ec16faf04`  
**PR:** #9 OPEN, DRAFT.

## Estado das missões

- M0001 DONE — 6/6.
- M0002 DONE — 7/7.
- M0003 DONE — 7/7 documental.
- M0004 DONE — PR #8 integrada.
- M0005 IN_PROGRESS — 5/6 PASS; captura visual em validação.
- M0006–M0019 BLOCKED; não iniciadas.

## Estado técnico

| Área | Estado |
|---|---|
| Workspace | Quatro crates |
| Domain/Application | Identidade e runtime bootstrap puros; testes aprovados |
| Infrastructure | Fronteira vazia, independente |
| Desktop | Entry point, root view, TestApp e HWND smoke |
| GPUI | 0.3.0 pareado; Cargo.lock v4 |
| CI baseline | #37/#38 SUCCESS; Clippy/test/build --locked |
| Windows 11 ARM64 | Build/test x64 e lifecycle passaram; screenshot #45 OOBE rejeitada; captura #51 falhou no foreground |
| CI atual | #52 push e #53 PR em execução; PrintWindow sem requisito de foreground |
| Funcionalidades futuras | Providers, conversa, tools, Skills, agentes, Browser/MCP, Computer Use e storage fora do escopo |

## Limites

Windows 11 Enterprise ARM64 com binário x64 emulado não é hardware x64 nativo. AC-01 exige PNG mostrando Capri, não apenas HWND. Working tree local NOT_VERIFIED.

## Histórico

2026-12-15 — M0004 DONE; M0005 em andamento; runs #37/#38 aprovados; run #45 screenshot OOBE rejeitado; run #51 foreground falhou; PrintWindow direto e run #53 em validação.
