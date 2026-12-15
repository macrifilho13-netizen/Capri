# PROMPT DE CONTINUIDADE — CAPRI 1.0 / M0005 IN_PROGRESS

Use o repositório GitHub como fonte persistente da verdade.

**Repo:** https://github.com/macrifilho13-netizen/Capri  
**Main:** `002bf160344361b6191f7e3f6bceed31eaa69f8c`  
**Branch:** `mission/M0005-gpui-app-foundation`  
**HEAD de evidência CI:** `3f817233858c7433676d4fc125fc7026423a1fbc`; commit posterior de limpeza aguarda CI.  
**PR:** https://github.com/macrifilho13-netizen/Capri/pull/9 (OPEN, DRAFT)  
**Missão:** M0005 — Fundação da aplicação GPUI; IN_PROGRESS.

## Autoridade

O usuário autorizou trabalhar pelo GitHub. Não fazer merge, release ou publicação sem autorização humana específica. Não iniciar missão futura. Working tree local original permanece NOT_VERIFIED.

## Estado comprovado

Workspace de quatro crates, GPUI/gpui_platform 0.3.0 pinados, Cargo.lock versionado, runtime inicial, root view, entrypoint, teste headless e guia de smoke desktop. Smoke crate M0004 preservado e excluído do workspace. Infrastructure permanece crate de fronteira sem dependência prematura pelo Desktop.

Runs #37 (push) e #38 (pull_request) SUCCESS no commit `3f817233858c7433676d4fc125fc7026423a1fbc`:
- `cargo clippy --workspace --all-targets --locked`
- `cargo test --workspace --all-targets --locked`
- `cargo build --workspace --release --locked`
- GPUI TestApp: 1 teste aprovado.
- Smoke nativo em Windows Server 2022: HWND visível detectado; WM_CLOSE; processo encerrou com ExitCode=0.

AC-02/03/04/05/06 PASS. AC-01 permanece NOT_VERIFIED até observação visual em Windows 10 22H2/Windows 11 desktop. Não inferir compatibilidade desktop do runner Server 2022.

## Trabalho imediatamente pendente

1. Verificar CI do commit de limpeza que remove `capri-infrastructure` não usada de `apps/capri-desktop/Cargo.toml`.
2. Se passar, atualizar o HEAD em toda documentação de estado e registrar o novo run.
3. Obter evidência visual da janela Capri em Windows desktop 10/11 seguindo `docs/M0005_WINDOWS_SMOKE.md`; não marcar AC-01 PASS antes disso.
4. Revisar PR #9 sem merge automático; manter DRAFT até decisão humana.
5. Não iniciar M0006 nem alterar o escopo M0005.

Não mesclar PR #9 sem autorização explícita.
