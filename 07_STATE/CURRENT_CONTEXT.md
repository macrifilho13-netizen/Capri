# Contexto atual da Capri — M0006

**Atualizado:** 2026-12-16 (America/Sao_Paulo)  
**Main:** `8727a235b442af404482c375938dcc27c04ea7e0`  
**Branch:** `mission/M0006-shell-navigation-visual-structure`  
**HEAD documental:** `655ab9d17a4b6c1dfac8ae2a1d00b43cc6c60b2f`  
**PR #11:** OPEN/Draft, candidata definitiva. **PR #10:** OPEN/Draft, não mesclada.  
**M0006:** 6/6 AC PASS com evidência versionada; CI precisa ser confirmado novamente no HEAD documental.

## Evidência
- Run #154: https://github.com/macrifilho13-netizen/Capri/actions/runs/49822717531 — SUCCESS nos dois jobs.
- Artefato: `capri-windows11-desktop-49822717531`; cinco PNGs e `metrics.txt` baixados e inspecionados.
- Bounds: 1040×759 inicial, 811×592 menor, 1019×744 maior; DPI 96→96.
- Captura focus: foco visual em Painel operacional; captura selected: Painel operacional ativa após Enter.
- Métricas: `ForegroundActivationGranted=False`; mensagens Win32 ao HWND, não teclado físico.
- AC-01, AC-04 e AC-05 evidenciados no HEAD de código `a9ffd4f7d52ed1f1711e0bf23390d6910f1e1502`; AC-02/03/06 também passaram nos testes do workflow.
- Commit documental `655ab9d17a4b6c1dfac8ae2a1d00b43cc6c60b2f` versiona as três evidências visuais.

## Limitações e riscos residuais
Runner gráfico Windows 11 Enterprise ARM64 com binário x64 emulado; Windows x64 nativo e Windows 10 22H2 não comprovados. DPI físico 96 apenas; escala 1,5× simulada. Mensagens Win32 não equivalem a teclado físico/leitor de tela. Não iniciar missões futuras.

## Próximos passos
1. Confirmar CI pull_request verde no HEAD documental final.
2. Revisar diff completo da PR #11 e sincronizar descrição.
3. Se CI e revisão permanecerem aprovados, tornar #11 Ready e mesclar conforme autorização prévia.
4. Confirmar CI pós-merge na main; só então encerrar #10 sem merge.


**CI final:** a documentação de estado e evidências foi sincronizada neste HEAD; o workflow pull_request do HEAD final deve ser confirmado antes da integração. As evidências AC-01/04/05 foram preservadas no tree final.
