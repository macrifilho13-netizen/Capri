# Contexto atual da Capri — M0005 em andamento

**Atualizado em:** 2026-12-15 (America/Sao_Paulo)  
**Playbook:** 2.1.0  
**Missão ativa:** M0005 — Fundação da aplicação GPUI (**IN_PROGRESS**)  
**M0004:** DONE — PR #8 mesclada em 2026-12-15; commit `002bf160344361b6191f7e3f6bceed31eaa69f8c`.  
**Main verificada:** `002bf160344361b6191f7e3f6bceed31eaa69f8c`  
**Branch ativa:** `mission/M0005-gpui-app-foundation`  
**HEAD validado:** `3f817233858c7433676d4fc125fc7026423a1fbc` (limpeza subsequente aguarda CI)  
**PR #9:** https://github.com/macrifilho13-netizen/Capri/pull/9 (OPEN, DRAFT; sem merge).  
**Critérios:** AC-02/03/04/05/06 PASS; AC-01 NOT_VERIFIED (falta observação visual em desktop Windows).

## Estado das missões

- M0001 DONE — 6/6 PASS.
- M0002 DONE — 7/7 PASS.
- M0003 DONE — 7/7 PASS documental.
- M0004 DONE — 6/6 PASS; PR #8 integrada.
- M0005 IN_PROGRESS — 5/6 critérios PASS; CI #37/#38 aprovado no HEAD informado; limpeza de dependência não usada em revisão.
- M0006–M0019 BLOCKED pelas dependências da DAG.

## Entrega M0005

Workspace Cargo de quatro crates: `capri-domain`, `capri-application`, `capri-infrastructure`, `capri-desktop`. GPUI/gpui_platform 0.3.0 estão pinados e Cargo.lock versionado. Domain contém identidade pura; Application fornece bootstrap sem efeitos externos; Infrastructure é fronteira vazia e não é dependência do Desktop enquanto não houver consumo; Desktop contém entrypoint, root view, TestApp e ciclo nativo de janela. O smoke crate M0004 continua independente via `workspace.exclude`. Guia manual: `docs/M0005_WINDOWS_SMOKE.md`.

## CI e histórico

- Runs #23–#25 encontraram falhas de iteração corrigidas (workspace exclude e rustfmt).
- Run #37 push e #38 pull_request, no commit `3f817233858c7433676d4fc125fc7026423a1fbc`: SUCCESS.
- Cargo.lock persistido no branch; `cargo clippy`, `cargo test` e `cargo build --release` passaram com `--locked`.
- Teste GPUI headless: 1 aprovado.
- Smoke nativo no runner Windows Server 2022: HWND visível encontrado; WM_CLOSE; processo terminou com ExitCode=0.
- Limpeza pendente de revalidação: remover dependência não usada `capri-infrastructure` do manifest Desktop.

## Critérios

- AC-01 NOT_VERIFIED — falta observação visual em Windows 10 22H2/Windows 11 desktop; Server 2022 não substitui.
- AC-02 PASS — smoke nativo no Server 2022 confirmou HWND, WM_CLOSE e ExitCode=0.
- AC-03 PASS — pins 0.3.0, Cargo.lock versionado e CI --locked.
- AC-04 PASS — root view só projeta identidade.
- AC-05 PASS — TestApp headless, testes workspace e build release aprovados.
- AC-06 PASS — fronteiras de quatro crates e GPUI somente em Desktop.

## Próximo passo

Reexecutar CI após a limpeza do manifest. Em seguida, executar observação visual em Windows 10 22H2 e Windows 11 conforme `docs/M0005_WINDOWS_SMOKE.md`. Não mesclar PR #9 sem autorização específica. Working tree local original permanece NOT_VERIFIED.
