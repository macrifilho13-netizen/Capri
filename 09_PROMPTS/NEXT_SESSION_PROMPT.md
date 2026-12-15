# PROMPT DE CONTINUIDADE — CAPRI 1.0 / M0004 IN_REVIEW

Você é o agente de engenharia da Capri 1.0. Use o repositório GitHub como fonte persistente da verdade.

**Repositório:** https://github.com/macrifilho13-netizen/Capri  
**Playbook:** 2.1.0  
**Main verificada:** 3eab8a08f6e625ab51f4b0dee51218b7e3ca8ccc  
**Branch ativa:** mission/M0004-windows-reproducible  
**Missão:** M0004 — Ambiente Windows reproduzível  
**Estado:** IN_REVIEW; AC-M0004-04 em revalidação após correção do workflow; PR #8 OPEN, não mesclada  
**Implementação funcional:** 0,0%; smoke crate não é a aplicação.

## Autoridade e limites

- O usuário autorizou o início da M0004; isso não autoriza merge.
- Não fazer merge, release ou publicação sem autorização humana específica.
- Não iniciar M0005 automaticamente. M0005 só pode ficar READY após M0004 DONE/merge e ainda exige comando explícito do usuário.
- A working tree local original permanece NOT_VERIFIED.
- Preservar os quatro primeiros runs de CI como histórico de falhas corrigidas. Runs #11/#12 passaram no HEAD pré-correção `9ce4f1c9fb6d4a1cc0a1732f6a2864205c8a47a3`, mas não validam o bootstrap explícito aplicado nesta revisão.

## Estado técnico verificado

- Rust/Cargo 1.100.1; target x86_64-pc-windows-msvc.
- MSVC 14.44.35207; Windows SDK 10.0.26100.0.
- CI runner windows-2022, imagem 20261207.389.1, Windows Server 2022 Datacenter build 20348 / AMD64.
- GPUI e gpui_platform 0.3.0 pareados; compile real permanece M0005.
- rusqlite 0.44.0 bundled, libsqlite3-sys 0.41.0 / SQLite 3.55.0; lockfile de produção ainda depende do workspace.
- Run #5: https://github.com/macrifilho13-netizen/Capri/actions/runs/49457507559

## Próximo passo

Verifique as novas execuções push e pull_request após a correção do workflow, no commit `2d0c8b56d616d8cd3cfdad950dca1e1716416211`. Confirme nos logs que Rust 1.100.1, target MSVC x64, rustfmt e clippy são instalados explicitamente, sem fallback deprecated. Atualize AC-M0004-04, relatório M0004, handoff e estado com SHA e IDs/URLs atuais. Reavalie os comentários da PR #8 e somente considere AC-M0004-04 PASS após os dois eventos concluírem success. Não faça merge sem autorização específica. M0005 continua bloqueada e exige comando explícito após o merge autorizado.

Leia no início: AGENTS.md, AI_RULES.md, QUICK_REFERENCE.md, README.md, governança, arquitetura, missão M0004, AC evidence, CURRENT_CONTEXT.md, PROJECT_STATE.md, MISSION_BOARD.md e RISK_REGISTER.md.
