# PROMPT DE CONTINUIDADE — CAPRI / M0006

Repo: https://github.com/macrifilho13-netizen/Capri  
Main: `8727a235b442af404482c375938dcc27c04ea7e0`  
Branch: `mission/M0006-shell-navigation-visual-structure`  
HEAD documental: `655ab9d17a4b6c1dfac8ae2a1d00b43cc6c60b2f`  
PR #11: https://github.com/macrifilho13-netizen/Capri/pull/11 (OPEN/Draft).  
PR #10: https://github.com/macrifilho13-netizen/Capri/pull/10 (OPEN/Draft; não mesclar).  
M0006: 6/6 AC PASS; CI no HEAD documental final e revisão de diff pendentes.

## Evidência concluída
Run #154 SUCCESS nos jobs Windows x64 MSVC e Windows 11 Enterprise desktop. Artefato `capri-windows11-desktop-49822717531` contém cinco PNGs e `metrics.txt`, todos inspecionados. Bounds 1040×759, 811×592 e 1019×744; DPI 96. Capturas mostram shell inicial, resize, foco em Painel operacional e rota ativa após Enter.

## Limites
Runner Windows 11 Enterprise ARM64 com binário x64 emulado. Windows 10 22H2 e hardware x64 nativo não comprovados. DPI físico 96; 1,5× simulado. `ForegroundActivationGranted=False`; smoke usa mensagens Win32 ao HWND, não teclado físico ou auditoria completa com leitor de tela.

## Próximas ações
1. Verificar o run pull_request do HEAD documental atual. Se não houver run, disparar CI por atualização normal na branch #11.
2. Confirmar ambos os jobs verdes e que o SHA validado é o HEAD da PR.
3. Revisar diff completo, descrição da PR, branch base e evidências AC-01 a AC-06.
4. Se todos os gates permanecerem aprovados, tirar #11 de Draft e mesclar em main, conforme autorização explícita já concedida pelo usuário.
5. Confirmar CI pós-merge na main; só então fechar #10 sem merge.
6. Não iniciar M0007 até concluir a integração.

Não afirmar working tree local inspecionada. Não mascarar limitações. Se CI ou revisão falhar, manter PR aberta e corrigir o problema antes do merge.
