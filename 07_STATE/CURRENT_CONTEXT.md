# Contexto atual da Capri — M0006 em andamento

**Atualizado:** 2026-12-15 (America/Sao_Paulo)  
**Main:** `8727a235b442af404482c375938dcc27c04ea7e0` (M0005 integrada).  
**Missão ativa:** M0006 — Shell, navegação e estrutura visual.  
**Branch:** `mission/M0006-shell-navigation-visual-structure`.  
**HEAD:** `682384fa2f814fb310e426a6e564690d724d75ef`.  
**PR #11:** https://github.com/macrifilho13-netizen/Capri/pull/11 (Draft).

## Dependência resolvida

M0005 foi integrada pela PR #9. Merge commit `8727a235b442af404482c375938dcc27c04ea7e0`. Run #58 final SUCCESS, ambos os jobs Windows. M0006 está liberada.

## Implementação parcial

- Shell GPUI com navegação de seis destinos.
- Regiões Navigation/Main/Complementary.
- Estados Empty/Loading/Error.
- FocusHandle inicial e por destino, Tab/Shift+Tab, rótulos acessíveis.
- Composition root cria ApplicationRuntime fora da view.
- Teste GPUI de avanço/retorno do foco.
- Documentação inicial dos design tokens e evidência por AC.

## CI atual

- Run #126 (push/PR, HEAD `1cc6200`): FAILURE por `cargo fmt --check`, em linha em branco excedente antes da função `assert_shell_regions_do_not_overlap`.
- Correção aplicada em commit `682384fa2f814fb310e426a6e564690d724d75ef`.
- Run #127 push: https://github.com/macrifilho13-netizen/Capri/actions/runs/49685298439 — IN_PROGRESS na última observação.
- Run PR: https://github.com/macrifilho13-netizen/Capri/actions/runs/49685306734 — IN_PROGRESS na última observação.
- O job GUI Windows 11 ARM64 somente roda no evento pull_request; ainda não produziu captura nova.

## Próximos passos imediatos

1. Acompanhar runs #127 e PR no commit `682384f`; localizar e corrigir falhas reais.
2. Confirmar testes completos GPUI, Clippy, arquitetura e build Release; não limitar a validação ao smoke crate.
3. Confirmar teste de navegação por teclado, ativação Enter/Space, estados e árvore AccessKit.
4. Fazer a PR #11 completar o job Windows 11 GUI no mesmo HEAD validado.
5. Inspecionar capturas inicial/resize e métricas DPI/bounds; obter evidência visual não uniforme e revisão manual.
6. Auditar consistência dos tokens e contraste WCAG.
7. Atualizar ACs individualmente somente com evidência vinculada ao mesmo commit.

M0006 é a única missão ativa. Não iniciar M0007 ou qualquer funcionalidade de backend.
