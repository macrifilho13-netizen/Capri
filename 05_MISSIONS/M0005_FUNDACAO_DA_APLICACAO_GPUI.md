# M0005 — Fundação da aplicação GPUI

**Fase:** P01 | **Ordem:** 04  
**Estado:** IN_PROGRESS — 5/6 critérios PASS; AC-01 aguarda captura visual válida.  
**Branch:** `mission/M0005-gpui-app-foundation`  
**HEAD de código/CI:** `f266e96b71525007386209dfd0b6c35ec16faf04`  
**PR:** https://github.com/macrifilho13-netizen/Capri/pull/9 (OPEN, DRAFT; sem merge)

## Resultado técnico

Workspace Cargo de quatro crates: Domain, Application, Infrastructure e Desktop. GPUI/gpui_platform estão pinados em 0.3.0, Cargo.lock v4 versionado. Domain e Application são puros; Infrastructure é fronteira independente; Desktop contém entrypoint, root view, TestApp e janela nativa Capri. Smoke crate M0004 segue excluído do workspace. A dependência Infrastructure não usada foi removida do manifest Desktop.

Workflow com permissões read-only, Windows 11 visual apenas em pull_request e paths-ignore para Markdown/docs. Não implementar providers, conversa, tools, Skills, agentes, Browser/MCP, Computer Use, storage ou painel nesta missão. Não mesclar sem autorização humana.

## Critérios

- [ ] **AC-M0005-01 — NOT_VERIFIED:** run #45 encontrou HWND Capri no Windows 11 Enterprise ARM64 com binário x64 emulado, mas o PNG mostrou OOBE/privacidade do Windows, não Capri; imagem rejeitada. Run #51 falhou ao tentar foreground (sem chamar PrintWindow). Código agora permite PrintWindow direto do HWND verificado. Run #53 está validando a correção; não há PNG novo inspecionado.
- [x] **AC-M0005-02 — PASS:** HWND encontrado, WM_CLOSE enviado e processo terminou com ExitCode 0 nos smokes Windows #37/#38 e #45.
- [x] **AC-M0005-03 — PASS:** pins GPUI 0.3.0, Cargo.lock v4 e Clippy/test/build com --locked aprovados nas execuções anteriores.
- [x] **AC-M0005-04 — PASS:** root view somente projeta identidade, sem I/O/operações longas.
- [x] **AC-M0005-05 — PASS:** TestApp, testes de workspace e build Release aprovados em #37/#38 e #45; #52/#53 revalidam.
- [x] **AC-M0005-06 — PASS:** fronteiras de quatro crates seguem ADR-CAPRI-010/014; GPUI somente em Desktop.

## Evidência CI

- #37 push: https://github.com/macrifilho13-netizen/Capri/actions/runs/49465201199 — SUCCESS.
- #38 PR: https://github.com/macrifilho13-netizen/Capri/actions/runs/49465206358 — SUCCESS.
- #45 PR: https://github.com/macrifilho13-netizen/Capri/actions/runs/49586213252 — build/test x64 e lifecycle Windows 11 ARM64 passaram; screenshot OOBE rejeitada.
- #51 PR: https://github.com/macrifilho13-netizen/Capri/actions/runs/49592052493 — Windows Server passou; Windows 11 build/test passou; captura falhou porque o runner bloqueou foreground activation.
- #52 push: https://github.com/macrifilho13-netizen/Capri/actions/runs/49596232191 — Windows x64 Server em execução.
- #53 PR: https://github.com/macrifilho13-netizen/Capri/actions/runs/49596252038 — Windows x64 Server e Windows 11 ARM64 em execução; setup/toolchain/linker passaram; build/test em andamento; captura/PNG pendentes.

## Limites

Windows 11 Enterprise ARM64 executando o binário x64 sob emulação não representa hardware x64 nativo nem Windows 10 22H2. Working tree local original permanece NOT_VERIFIED. GPUI 0.3.0 é pré-1.0.

## Próximo passo

Concluir #53; inspecionar logs e PNG. Só aprovar AC-01 se a imagem mostrar a interface Capri. M0005 permanece IN_PROGRESS; não mesclar PR #9 nem iniciar M0006 antes do fechamento e revisão humana.
