# M0005 — Fundação da aplicação GPUI

**Fase:** P01 | **Ordem:** 04  
**Estado:** IN_PROGRESS — PR #9 DRAFT; CI do workspace em validação.  
**Dependência:** M0004 DONE — PR #8 mesclada.  
**Branch:** `mission/M0005-gpui-app-foundation`  
**HEAD conhecido:** `59c3484f0ea373adf55ac86c09f240aa1d7e5e59`  
**PR:** https://github.com/macrifilho13-netizen/Capri/pull/9

## Objetivo

Estabelecer o menor aplicativo GPUI real, compilável e executável, preservando a arquitetura aprovada.

## Resultado desta execução

- Workspace Cargo com quatro crates: Domain, Application, Infrastructure e Desktop.
- GPUI `=0.3.0` e gpui_platform `=0.3.0` pinados e pareados.
- Domain: identidade pura e teste unitário.
- Application: bootstrap `ApplicationRuntime::start()` sem efeitos externos e teste unitário.
- Infrastructure: fronteira criada, sem I/O ou adapters prematuros.
- Desktop: entrypoint, GPUI Application, root view e teste TestApp headless.
- Smoke crate M0004 mantido independente por `workspace.exclude`.
- Workflow/validador Windows estendidos; documentação `docs/M0005_WINDOWS_SMOKE.md` criada.

## Limites

Não implementar providers, conversa, tools, Skills, agentes, Browser/MCP, Computer Use, storage ou painel. Não fazer merge sem autorização humana específica. Runner Windows Server 2022 e teste headless não substituem a validação de janela/lifecycle em Windows 10/11 desktop. Working tree local original permanece NOT_VERIFIED.

## Critérios

- [ ] **AC-M0005-01 — NOT_VERIFIED:** janela GPUI observada em ambiente desktop Windows. Ainda não testada em Win10 22H2 ou Win11.
- [ ] **AC-M0005-02 — NOT_VERIFIED:** ciclo abre/fecha sem crash. QuitMode está configurado; encerramento do processo ainda não observado.
- [ ] **AC-M0005-03 — NOT_VERIFIED:** versão GPUI reproduzível. Pins exatos no manifest; Cargo.lock raiz ainda aguarda commit e CI --locked final.
- [x] **AC-M0005-04 — PASS:** UI sem operações de rede/disco longas; root view somente projeta identidade.
- [ ] **AC-M0005-05 — NOT_VERIFIED:** teste GPUI headless existe; execução final da aplicação ainda pendente em CI.
- [x] **AC-M0005-06 — PASS:** quatro crates e fronteiras seguem ADR-CAPRI-010/014; GPUI fica em Desktop.

## Histórico CI

- Run #23 falhou pelo smoke crate não estar excluído do workspace; corrigido.
- Runs #24/#25 falharam em cargo fmt; rustfmt aplicado no HEAD atual.
- Runs #26 (push) e #27 (pull_request) no commit `59c3484f0ea373adf55ac86c09f240aa1d7e5e59` estavam IN_PROGRESS na última consulta. Checkout, instalação Rust 1.100.1 e geração Cargo.lock passaram; validador ainda executava.

## Riscos específicos

| ID | Risco | Estado |
|---|---|---|
| M0005-R1 | Janela/lifecycle Win10/Win11 não verificados | OPEN |
| M0005-R2 | GPUI pré-1.0 e lockfile/build final pendentes | OPEN |
| M0005-R3 | CI Server 2022 não equivale a desktop Windows | OPEN |
| M0005-R4 | Evidência incompleta | OPEN |

## Relatório

- Data: 2026-12-15; execução remota via GitHub Actions Windows.
- Branch/HEAD: `mission/M0005-gpui-app-foundation` / `59c3484f0ea373adf55ac86c09f240aa1d7e5e59`.
- PR: #9 DRAFT, não mesclada.
- CI: #23–#25 falhas de iteração corrigidas; #26/#27 em andamento na última consulta.
- Critérios PASS: 2/6 (AC-04, AC-06 por inspeção estática); NOT_VERIFIED: 4/6; reprovados: 0.
- Pendente: lockfile comitado, CI final com `--locked`, teste de janela e lifecycle em Win10/Win11.
- Estado final proposto: IN_PROGRESS, nunca DONE com estes itens abertos.

## Próximo passo

Consultar #26/#27. Se passarem, incorporar artefato Cargo.lock, retirar os passos temporários generate/upload do workflow e validar com --locked. Se falharem, analisar logs e corrigir. Executar o smoke desktop em Win10 22H2 e Win11. Só depois atualizar ACs; não mesclar PR #9 sem autorização humana específica.
