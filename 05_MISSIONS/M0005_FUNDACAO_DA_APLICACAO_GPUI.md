# M0005 — Fundação da aplicação GPUI

**Fase:** P01 | **Ordem:** 04  
**Estado:** IN_PROGRESS — 5/6 critérios PASS; AC-01 aguarda validação visual em Windows desktop.  
**Dependência:** M0004 DONE — PR #8 mesclada.  
**Branch:** `mission/M0005-gpui-app-foundation`  
**HEAD validado:** `3f817233858c7433676d4fc125fc7026423a1fbc`  
**PR:** https://github.com/macrifilho13-netizen/Capri/pull/9

## Objetivo

Estabelecer o menor aplicativo GPUI real, compilável e executável, preservando a arquitetura aprovada.

## Resultado desta execução

- Workspace Cargo com quatro crates: Domain, Application, Infrastructure e Desktop.
- GPUI `=0.3.0` e gpui_platform `=0.3.0` pinados e pareados; `Cargo.lock` versionado.
- Domain: identidade pura e teste unitário.
- Application: bootstrap `ApplicationRuntime::start()` sem efeitos externos e teste unitário.
- Infrastructure: fronteira criada, sem I/O ou adapters prematuros; não é dependência de Desktop até ser consumida.
- Desktop: entrypoint, GPUI Application, root view, teste TestApp headless e janela nativa com título Capri.
- Smoke crate M0004 mantido independente por `workspace.exclude`.
- Workflow/validador Windows executou fmt, tree, Clippy, testes, build release e smoke de HWND/lifecycle.

## Limites

Não implementar providers, conversa, tools, Skills, agentes, Browser/MCP, Computer Use, storage ou painel. Não fazer merge sem autorização humana específica. O runner Windows Server 2022 comprova execução nativa nesse ambiente, mas não substitui a validação visual em Windows 10/11 desktop. Working tree local original permanece NOT_VERIFIED.

## Critérios

- [ ] **AC-M0005-01 — NOT_VERIFIED:** janela GPUI observada visualmente em Windows 10 22H2 ou Windows 11 desktop. O runner Server 2022 detectou HWND visível, mas não é sessão desktop-alvo.
- [x] **AC-M0005-02 — PASS:** no Windows Server 2022, o smoke iniciou Capri, encontrou HWND visível, enviou WM_CLOSE e confirmou processo encerrado com ExitCode 0.
- [x] **AC-M0005-03 — PASS:** GPUI e gpui_platform pinados em 0.3.0; Cargo.lock raiz commitado; CI passou com `--locked`.
- [x] **AC-M0005-04 — PASS:** UI sem operações de rede/disco longas; root view somente projeta identidade.
- [x] **AC-M0005-05 — PASS:** teste GPUI headless passou; testes workspace e build release passaram no Windows x64 MSVC.
- [x] **AC-M0005-06 — PASS:** quatro crates e fronteiras seguem ADR-CAPRI-010/014; GPUI fica em Desktop.

## Evidência CI

- Run #37 (push): https://github.com/macrifilho13-netizen/Capri/actions/runs/49465201199 — SUCCESS.
- Run #38 (pull_request): https://github.com/macrifilho13-netizen/Capri/actions/runs/49465206358 — SUCCESS.
- Commit validado: `3f817233858c7433676d4fc125fc7026423a1fbc`.
- Toolchain: Rust 1.100.1, target x86_64-pc-windows-msvc, runner Windows Server 2022.
- `cargo clippy --workspace --all-targets --locked`, `cargo test --workspace --all-targets --locked` e `cargo build --workspace --release --locked`: sucesso.
- GPUI headless: 1 teste aprovado; Domain e Application também passaram.
- Smoke nativo: `PASS: visible native HWND found`; `PASS: window closed and process exited cleanly`; ExitCode=0.
- O build release apresentou aviso de dependência `capri-infrastructure` não usada; removida do manifest Desktop nesta revisão para manter a fronteira sem dependência prematura. A alteração será revalidada por novo CI.

## Riscos específicos

| ID | Risco | Estado |
|---|---|---|
| M0005-R1 | Janela não observada visualmente em Win10/Win11 desktop | OPEN |
| M0005-R2 | GPUI pré-1.0 e lockfile | MITIGATED — pins/lockfile/CI aprovados; manter vigilância |
| M0005-R3 | CI Server 2022 não equivale a desktop Windows | OPEN |
| M0005-R4 | Evidência incompleta para AC-01 | OPEN |

## Relatório

- Data: 2026-12-15; execução remota via GitHub Actions Windows.
- PR: #9 OPEN, DRAFT, não mesclada.
- Critérios: 5/6 PASS; 1/6 NOT_VERIFIED; nenhum critério reprovado.
- Próximo gate: revalidar o commit de limpeza e realizar observação visual em Windows desktop 10/11.
- Estado da missão permanece IN_PROGRESS até AC-01 ser verificado e a revisão final aprovada.

## Próximo passo

Reexecutar CI após remover a dependência não utilizada. Depois realizar o smoke visual em Windows 10 22H2 e Windows 11, atualizar AC-01 conforme evidência e preparar revisão final. Não mesclar PR #9 sem autorização humana específica.
