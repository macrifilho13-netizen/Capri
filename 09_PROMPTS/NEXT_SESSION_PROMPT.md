# PROMPT DE CONTINUIDADE — CAPRI / M0005 IN_PROGRESS

Use o repositório GitHub como fonte persistente da verdade.

**Repo:** https://github.com/macrifilho13-netizen/Capri  
**Main:** 002bf160344361b6191f7e3f6bceed31eaa69f8c  
**Branch:** mission/M0005-gpui-app-foundation  
**HEAD de código/CI:** `f266e96b71525007386209dfd0b6c35ec16faf04`  
**PR:** https://github.com/macrifilho13-netizen/Capri/pull/9 (OPEN, DRAFT)  
**Missão:** M0005 — Fundação da aplicação GPUI; IN_PROGRESS.

## Autoridade

O usuário autorizou trabalho pelo GitHub. Não fazer merge, release ou publicação sem autorização humana específica. Não iniciar M0006. Working tree local original permanece NOT_VERIFIED.

## Estado comprovado

Workspace de quatro crates, GPUI/gpui_platform 0.3.0 pinados, Cargo.lock v4 versionado, runtime inicial, root view, entrypoint, TestApp e smoke HWND/lifecycle. Infrastructure é fronteira independente, sem dependência prematura no Desktop. Runs #37/#38 SUCCESS com fmt/tree/Clippy/test/build --locked.

Run #45 passou build/test x64 e ciclo de janela no Windows 11 Enterprise ARM64, mas a captura era tela OOBE/privacidade e foi rejeitada. Run #51 passou build/test e lifecycle, mas a captura falhou antes de PrintWindow porque o runner não concedeu foreground. Código atual avisa e captura diretamente o HWND verificado com PrintWindow, sem exigir foreground.

AC-02/03/04/05/06 PASS. AC-01 NOT_VERIFIED até inspeção de PNG que mostre Capri.

## CI atual

- Run #52 push: https://github.com/macrifilho13-netizen/Capri/actions/runs/49596232191 — Windows x64 Server em andamento; job visual pulado.
- Run #53 PR: https://github.com/macrifilho13-netizen/Capri/actions/runs/49596252038 — Windows x64 Server e Windows 11 ARM64 em andamento. Setup/toolchain/linker passaram; build/test ativo; captura/artefato pendentes.
- Workflow: visual Windows 11 somente em PR; Markdown/docs-only ignorados; permissões read-only.

## Próximas ações

1. Concluir run #53 e examinar logs de ambos os jobs.
2. Se o PNG for produzido, baixar artifact e inspecionar visualmente. Só aprovar AC-01 se a interface Capri estiver visível.
3. Se PrintWindow falhar ou PNG estiver preto/OOBE/outra janela, corrigir com base no erro real e reexecutar.
4. Atualizar evidências e documentação após resultado definitivo.
5. Manter PR #9 DRAFT; não mesclar sem autorização.
6. Não iniciar M0006 antes de M0005 estar formalmente fechada e aprovada.

Não mesclar PR #9 sem autorização explícita.
