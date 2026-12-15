# M0006 — Shell, navegação e estrutura visual

**Status persistente:** IN_PROGRESS.  
**Main:** `8727a235b442af404482c375938dcc27c04ea7e0`.  
**Branch:** `mission/M0006-shell-navigation-visual-structure`.  
**HEAD:** `f32e3d2d0ad5bc4671e1efa798396ba0c590943d`.  
**PR #11:** Draft.

## ACs

Todos os critérios permanecem NOT_VERIFIED até CI e evidências de ambiente real:

| AC | Status |
|---|---|
| 01 Shell/rotas | NOT_VERIFIED |
| 02 Fronteira de apresentação | NOT_VERIFIED |
| 03 Empty/Loading/Error | NOT_VERIFIED |
| 04 Teclado/foco | NOT_VERIFIED |
| 05 Resize/DPI/contraste | NOT_VERIFIED |
| 06 Design tokens/documentação | NOT_VERIFIED |

## Trabalhos implementados

- Shell GPUI com seis destinos, navegação lateral, conteúdo e contexto.
- Roles/labels de acessibilidade, tab stops, FocusHandles, foco inicial e indicador visual.
- Tab/Shift+Tab bindings e teste GPUI para a movimentação real do foco.
- `ApplicationRuntime` criado em composition root e injetado na view.
- Estados de apresentação separados e tokens visuais documentados em `docs/UI_DESIGN_SYSTEM.md`.
- Testes unitários de rotas/labels, estados e dimensões.

## CI

- Runs #95–#97: falhas iniciais por rustfmt anterior à compilação.
- Runs #98/#99: execução prolongada no commit f91b992; não produziram evidência válida de PASS.
- Run #100, HEAD f32e3d2: em andamento na última consulta; job Windows 11 foi ignorado por ser push.
- PR #11 deve disparar validação Windows 11 no mesmo HEAD.

## Bloqueios

- Build e testes do HEAD atual ainda não aprovados.
- Screenshot real do shell M0006 ainda não capturado/inspecionado.
- Smoke precisa exercitar resize e obter DPI efetivo.
- Ativação Enter/Space ainda requer validação.
- Windows 10 22H2 não foi exercitado.

**Resultado atual: 0/6 PASS; 6 NOT_VERIFIED; estado IN_PROGRESS.**
