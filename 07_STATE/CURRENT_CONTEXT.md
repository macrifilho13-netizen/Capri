# Contexto atual da Capri — próxima missão M0007

**Atualizado:** 2026-12-17 (America/Sao_Paulo)  
**Commit de integração do código M0006:** `f1e99da59acdb3cb46e9afe0501bc54f61968aa8`  
**M0006:** DONE — 6/6 AC PASS, PR #11 integrada.  
**PR #11:** https://github.com/macrifilho13-netizen/Capri/pull/11 — merged.  
**PR #10:** https://github.com/macrifilho13-netizen/Capri/pull/10 — closed sem merge, SUPERSEDED.  
**PR #13:** documentação formal de fechamento integrada.
**Próxima missão:** M0007 — Configuração e ciclo de vida dos provedores (`READY`).

## Fechamento M0006

- Merge commit e HEAD da main: `f1e99da59acdb3cb46e9afe0501bc54f61968aa8`.
- Run #169 pré-merge: https://github.com/macrifilho13-netizen/Capri/actions/runs/50055526644 — SUCCESS nos jobs Windows x64 MSVC e Windows 11 Enterprise desktop; smoke gráfico completo.
- Artefato #169: `capri-windows11-desktop-50055526644`, cinco PNGs e métricas, baixados e inspecionados. SHA-256: `693eece58866514884c441cb1ade8ae855e1c022af7f33469c9152a106a4ec57`.
- Run #170 pós-merge: https://github.com/macrifilho13-netizen/Capri/actions/runs/50061108977 — SUCCESS no Windows x64 MSVC, mesmo merge commit. Job gráfico SKIPPED por filtro de evento push; GUI foi coberta pelo #169 na mesma árvore de código.
- Capturas/métricas: bounds 1040×759 inicial, 811×592 menor, 1019×744 maior; DPI 96→96; foco e rota ativa em Painel operacional; Enter ativou a rota.
- Limites: runner gráfico Windows 11 Enterprise ARM64 com binário x64 emulado; DPI físico só 96; `ForegroundActivationGranted=False`; mensagens Win32 não são teclado físico nem auditoria completa de leitor de tela.

## Estado das missões

M0001–M0006 DONE. M0007 READY e é a próxima missão única pela ordem. M0008 permanece BLOCKED até M0007. Consultar o quadro mestre em `07_STATE/MISSION_BOARD.md`.

## Próximo passo

Iniciar exclusivamente M0007 em branch própria após confirmar `main`, working tree e todos os documentos de entrada. Examinar `02_PRODUCT/OPEN_PRODUCT_DECISIONS.md`, `03_ARCHITECTURE/ADRS/ADR-CAPRI-013-WINDOWS-CREDENTIAL-MANAGER.md` e requisitos de segurança antes de selecionar providers/models ou tocar em segredos. Não implementar decisões de produto sem aprovação/registro.
