# Contexto atual da Capri — M0005 em andamento

**Atualizado:** 2026-12-15 (America/Sao_Paulo)  
**Missão ativa:** M0005 — Fundação GPUI (**IN_PROGRESS**)  
**M0004:** DONE — PR #8 integrada; commit 002bf160344361b6191f7e3f6bceed31eaa69f8c.  
**Main:** 002bf160344361b6191f7e3f6bceed31eaa69f8c  
**Branch:** `mission/M0005-gpui-app-foundation`  
**HEAD de código/CI:** `f266e96b71525007386209dfd0b6c35ec16faf04`  
**PR #9:** OPEN, DRAFT; sem merge.  
**Critérios:** AC-02/03/04/05/06 PASS; AC-01 NOT_VERIFIED.

## Estado das missões

- M0001 DONE — 6/6.
- M0002 DONE — 7/7.
- M0003 DONE — 7/7 documental.
- M0004 DONE — 6/6; PR #8 integrada.
- M0005 IN_PROGRESS — 5/6 PASS; falta PNG válido da janela Capri em Windows desktop.
- M0006–M0019 BLOCKED pela DAG.

## Entrega

Workspace de quatro crates. GPUI/gpui_platform 0.3.0 pinados; Cargo.lock v4 versionado. Domain/Application sem I/O; Infrastructure é fronteira vazia e independente; Desktop tem entrypoint, root view, TestApp e janela nativa. Smoke crate M0004 segue fora do workspace.

## CI e evidências

- Runs #37/#38 SUCCESS: fmt, cargo tree, Clippy, testes e build Release com --locked.
- Run #45: build/test x64 e lifecycle passaram em Windows 11 Enterprise ARM64; screenshot OOBE/privacidade rejeitada.
- Run #51: build/test passaram, mas captura falhou antes de PrintWindow porque o runner não permitiu foreground.
- Script agora continua e captura diretamente o HWND verificado com PrintWindow, sem exigir foreground.
- Run #52 push: Windows x64 Server em execução.
- Run #53 PR: Windows x64 Server e Windows 11 ARM64 em execução; setup/toolchain/linker passaram; build/test ativo; captura/PNG pendentes.
- Workflow read-only; Windows 11 visual PR-only; Markdown/docs-only ignorados.

## Próximo passo

Concluir #53, inspecionar PNG e aprovar AC-01 somente se mostrar Capri. Não mesclar PR #9 nem iniciar M0006 antes do fechamento formal. Working tree local permanece NOT_VERIFIED.
