# PROMPT DE CONTINUIDADE — CAPRI 1.0 / M0005 IN_PROGRESS

Use o repositório GitHub como fonte persistente da verdade.

**Repo:** https://github.com/macrifilho13-netizen/Capri  
**Main:** `002bf160344361b6191f7e3f6bceed31eaa69f8c`  
**Branch:** `mission/M0005-gpui-app-foundation`  
**HEAD conhecido:** `59c3484f0ea373adf55ac86c09f240aa1d7e5e59`  
**PR:** https://github.com/macrifilho13-netizen/Capri/pull/9 (OPEN, DRAFT)  
**Missão:** M0005 — Fundação da aplicação GPUI; IN_PROGRESS.

## Autoridade

O usuário autorizou iniciar M0005 e trabalhar pelo GitHub. Não fazer merge, release ou publicação sem autorização humana específica. Não iniciar missão futura. Working tree local original permanece NOT_VERIFIED.

## Estado

Workspace com quatro crates, GPUI/gpui_platform 0.3.0 pinados, runtime inicial, root view, entrypoint, teste headless e guia de smoke desktop. Smoke crate M0004 preservado e excluído do workspace.

AC-04 e AC-06 PASS por inspeção estática. AC-01/02 exigem janela e lifecycle observados em Windows desktop; AC-03 aguarda Cargo.lock comitado e CI --locked; AC-05 aguarda teste/build final da aplicação.

Runs #23–#25 falharam por causas corrigidas (workspace.exclude e rustfmt). Runs #26 push e #27 pull_request no HEAD conhecido estavam em progresso na última consulta:
- https://github.com/macrifilho13-netizen/Capri/actions/runs/49463479507
- https://github.com/macrifilho13-netizen/Capri/actions/runs/49463487226

## Próximas ações

1. Reconsultar #26/#27 e inspecionar logs se falharem.
2. Se passarem, obter artefato temporário `m0005-cargo-lockfile`, versionar Cargo.lock, remover passos temporários generate-lockfile/upload-artifact e executar CI com `--locked`.
3. Corrigir falhas reais e preservar histórico.
4. Executar `docs/M0005_WINDOWS_SMOKE.md` em Windows 10 22H2 e Windows 11; só então atualizar AC-01/02.
5. Atualizar evidências, missão, CURRENT_CONTEXT, PROJECT_STATE, MISSION_BOARD, RISK_REGISTER e handoff.
6. Manter PR #9 draft até revisão final. Nunca mesclar sem autorização explícita.

Leia README.md, AGENTS.md, AI_RULES.md, QUICK_REFERENCE.md, governança, ADRs, roadmap, M0005 e arquivos de estado/evidência antes de continuar.
