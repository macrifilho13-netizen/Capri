# PROMPT DE CONTINUIDADE — CAPRI / M0006 IN_PROGRESS

Repo: https://github.com/macrifilho13-netizen/Capri  
Main integrada: `8727a235b442af404482c375938dcc27c04ea7e0`  
Branch ativa: `mission/M0006-shell-navigation-visual-structure`  
HEAD remoto observado: `682384fa2f814fb310e426a6e564690d724d75ef`  
PR #11: https://github.com/macrifilho13-netizen/Capri/pull/11 (OPEN, Draft, não mesclar).  
Working tree local: NOT_VERIFIED; não há workspace local observado nesta sessão.

## Estado confirmado

M0005 está DONE e integrada pela PR #9. M0006 continua IN_PROGRESS com 0/6 AC PASS e seis NOT_VERIFIED.

Commit mais recente desta sessão: `682384fa2f814fb310e426a6e564690d724d75ef`, mensagem `M0006: fix rustfmt spacing in visual layout tests`. Alteração de uma linha em `apps/capri-desktop/src/lib.rs`: remoção de linha em branco excedente antes de `assert_shell_regions_do_not_overlap`, causa identificada no log da CI.

Run #126 (HEAD `1cc6200`) falhou em `cargo fmt --all -- --check`, logo testes GPUI e smoke GUI foram bloqueados. Nova execução push #127: https://github.com/macrifilho13-netizen/Capri/actions/runs/49685298439; execução de PR: https://github.com/macrifilho13-netizen/Capri/actions/runs/49685306734. Ambas estavam IN_PROGRESS na última observação. Não presumir resultado.

## Primeira tarefa deste novo chat

1. Reconciliar HEAD da branch, PR #11 e estado dos runs #127 / PR no GitHub.
2. Abrir jobs e logs de ambos. Registrar resultados reais de fmt, Clippy, arquitetura, testes GPUI, build Release, lifecycle e GUI Windows 11.
3. Corrigir falhas reais dentro do escopo M0006, em commits pequenos. Nunca contornar gates ou marcar PASS por inferência.
4. Completar GUI smoke Windows 11; inspecionar artefatos de screenshot e métricas. Capturar inicial + geometrias redimensionadas; confirmar DPI e bounds. Se houver impedimento na inspeção do PNG via conector, documentar explicitamente e não atribuir aprovação visual.
5. Confirmar ACs 01–06 individualmente, com evidência vinculada ao mesmo HEAD. AC-05 permanece NOT_VERIFIED até screenshot(s), resize, DPI e revisão visual; AC-04 exige navegação e ativação teclado; AC-06 exige consistência entre tokens e documentação.
6. Atualizar arquivos persistentes, report e NEXT_SESSION_PROMPT seguindo o protocolo.

## Escopo e regras

- Executar somente M0006. Não iniciar M0007 nem implementar providers, conversas funcionais, tools, Skills, agents, Browser/MCP ou Computer Use.
- Preservar Domain/Application sem GPUI e sem lógica/policy/I/O nas views.
- Rust 1.100.1, GPUI/gpui_platform 0.3.0 fixados; Cargo.lock obrigatório.
- PR #11 continua Draft. Não fazer merge, release, alteração na main, force-push ou reescrita de histórico. Merge depende de aprovação humana explícita.
- Windows 11 ARM64 com app x64 emulado não prova Windows x64 nativo. Windows 10 22H2 ainda não foi exercitado.
- Working tree local permanece NOT_VERIFIED. Não declarar limpa.
- Diferenciar FEITO, TENTADO, FALHOU, NÃO EXECUTADO e BLOQUEADO. Não usar resultados de runs antigos como prova do HEAD atual.

## Critério terminal

Somente concluir M0006 com 6/6 AC PASS e evidências reproduzíveis no mesmo commit: CI verde, testes GPUI, limites arquiteturais, acessibilidade/teclado, renderização dos estados, capturas gráficas reais inspecionadas, resize/DPI/bounds e consistência de tokens/contraste. Caso contrário manter IN_PROGRESS e documentar os bloqueios.
