# M0006 — Registro de início

- Data: 2026-12-15 (America/Sao_Paulo).
- Repositório: https://github.com/macrifilho13-netizen/Capri
- Branch: `mission/M0006-shell-navigation-visual-shell`.
- Base: `8727a235b442af404482c375938dcc27c04ea7e0`, merge commit da PR #9 à `main`.
- Dependência: M0005 DONE, 6/6 PASS, PR #9 MERGED.
- CI da PR #9: https://github.com/macrifilho13-netizen/Capri/actions/runs/49612669197 — SUCCESS; Windows x64/MSVC e Windows 11 Enterprise desktop smoke.
- CI do push do merge à main: https://github.com/macrifilho13-netizen/Capri/actions/runs/49616334250 — SUCCESS no job Windows x64/MSVC; job desktop foi SKIPPED pelo evento push.
- Working tree local original: NOT_VERIFIED.
- Estado M0006: IN_PROGRESS.
- Critérios AC-M0006-01..06: NOT_VERIFIED no início; nenhum PASS atribuído.
- Escopo: shell, rotas de apresentação, estados visuais, navegação e design tokens; sem serviços ou integrações de missões futuras.

## Repositório e referências
- PR #9 integrada: https://github.com/macrifilho13-netizen/Capri/pull/9
- Merge commit: 8727a235b442af404482c375938dcc27c04ea7e0
- Run #58 da PR #9: 49612669197
- Run #59 push da main: 49616334250

## Primeira validação automatizada
- Run #60: https://github.com/macrifilho13-netizen/Capri/actions/runs/49620607100 — FAIL em `cargo fmt --all -- --check`.
- O toolchain smoke test passou; o workflow interrompeu antes de Clippy, testes e build do workspace.
- Diferenças de formatação observadas no runner foram aplicadas em `apps/capri-desktop/src/lib.rs`, commit `30eeae46853c269afb5fa69ca7091e5d2bd6bc65`.
- A próxima execução deve confirmar formatação e então avançar para os testes reais do workspace.
