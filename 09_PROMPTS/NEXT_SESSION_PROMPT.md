# PROMPT DE CONTINUIDADE — CAPRI / M0006 IN_PROGRESS

Repo: https://github.com/macrifilho13-netizen/Capri  
Main integrada: `8727a235b442af404482c375938dcc27c04ea7e0`  
Branch: `mission/M0006-shell-navigation-visual-structure`  
HEAD registrado: `f32e3d2d0ad5bc4671e1efa798396ba0c590943d`  
PR #11: https://github.com/macrifilho13-netizen/Capri/pull/11 (Draft).

## Estado

M0005 foi integrada por PR #9 e está DONE 6/6 PASS. M0006 está IN_PROGRESS com 0/6 AC PASS. Não marcar DONE antes de 6/6.

Implementação parcial no HEAD:
- shell GPUI com seis rotas e três regiões;
- estados Empty/Loading/Error;
- tokens iniciais;
- foco e bindings Tab/Shift+Tab;
- runtime criado na composition root e injetado na view;
- teste GPUI de navegação do foco.

## Ações prioritárias

1. Consultar run #100 no HEAD `f32e3d2d0ad5bc4671e1efa798396ba0c590943d`: https://github.com/macrifilho13-netizen/Capri/actions/runs/49663159235. Confirmar fmt, Clippy, build, testes e logs.
2. Corrigir qualquer erro compilação no mesmo escopo.
3. Fazer a PR #11 sincronizar no HEAD validado; exigir job Windows 11 desktop e captura real.
4. Implementar ativação teclado Enter/Space se o teste confirmar ausência; testar foco, rota atual e acessibilidade.
5. Validar renderização dos três estados (Empty/Loading/Error).
6. Ampliar `scripts/dev/test-window-lifecycle.ps1` para duas ou mais dimensões e DPI efetivo; medir bounds e salvar screenshots distintos em artifact.
7. Calcular contraste WCAG para todos os pares usados; atualizar `docs/UI_DESIGN_SYSTEM.md`.
8. Criar evidências autênticas por AC, apontando para commit, teste, ambiente, execução e screenshot.
9. Atualizar missão, board, project state, context, risks, backlog e prompt. Atualizar ACs individualmente apenas com PASS comprovado.

## Regras

- Uma missão por vez: somente M0006.
- Não adicionar provider, conversa funcional, tools, Skills, agentes, Browser/MCP, Computer Use ou painel.
- GPUI não invade Domain/Application; sem I/O ou policy na view.
- Não inventar saída de CI nem screenshots. Run #100 estava in progress na última atualização.
- Windows 11 ARM64 com x64 emulado não prova hardware x64 nativo nem Windows 10 22H2.
- Não mesclar PR #11, publicar ou alterar main sem aprovação humana.

Critério terminal: 6/6 AC PASS, CI do HEAD, screenshot inspecionado, resize/DPI e contraste evidenciados, DoD cumprido. Se algo continuar indisponível, manter IN_PROGRESS e registrar o bloqueio.
