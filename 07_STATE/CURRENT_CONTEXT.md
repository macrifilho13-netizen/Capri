# Contexto atual da Capri — M0006 em andamento

**Atualizado:** 2026-12-15 (America/Sao_Paulo)  
**Main:** `8727a235b442af404482c375938dcc27c04ea7e0` (M0005 integrada).  
**Missão ativa:** M0006 — Shell, navegação e estrutura visual.  
**Branch:** `mission/M0006-shell-navigation-visual-structure`.  
**HEAD:** `f32e3d2d0ad5bc4671e1efa798396ba0c590943d`.  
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

Run #100: https://github.com/macrifilho13-netizen/Capri/actions/runs/49663159235  
HEAD `f32e3d2d0ad5bc4671e1efa798396ba0c590943d`. No último estado observado, Windows x64 estava em progresso; o job Windows 11 desktop foi ignorado por ser evento push. A PR sincronizada precisa executar o smoke gráfico no mesmo HEAD. Nenhum resultado positivo deve ser presumido.

## Próximos passos imediatos

1. Aguardar ou diagnosticar run #100.
2. Confirmar compilação GPUI, Clippy e testes; corrigir erros reais.
3. Confirmar o teste de teclado.
4. Sincronizar PR #11 com o HEAD validado para executar Windows 11 smoke.
5. Implementar captura/resizing/DPI; registrar screenshots e métricas.
6. Calcular razões de contraste e conferir tokens.
7. Só então atualizar ACs para PASS com links de evidência.

M0006 é a única missão ativa. Não iniciar M0007 ou qualquer funcionalidade de backend.
