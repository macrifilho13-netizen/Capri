# Contexto atual da Capri — M0005 em andamento

**Atualizado em:** 2026-12-15 (America/Sao_Paulo)  
**Playbook:** 2.1.0  
**Missão ativa:** M0005 — Fundação da aplicação GPUI (**IN_PROGRESS**)  
**M0004:** DONE — PR #8 mesclada em 2026-12-15; commit `002bf160344361b6191f7e3f6bceed31eaa69f8c`.  
**Main verificada:** `002bf160344361b6191f7e3f6bceed31eaa69f8c`  
**Branch ativa:** `mission/M0005-gpui-app-foundation`  
**HEAD conhecido:** `59c3484f0ea373adf55ac86c09f240aa1d7e5e59`  
**PR #9:** https://github.com/macrifilho13-netizen/Capri/pull/9 (OPEN, DRAFT; sem merge).  
**Critérios:** AC-04 e AC-06 PASS por inspeção estática; AC-01/02/03/05 NOT_VERIFIED.

## Estado das missões

- M0001 DONE — 6/6 PASS.
- M0002 DONE — 7/7 PASS.
- M0003 DONE — 7/7 PASS documental.
- M0004 DONE — 6/6 PASS; PR #8 integrada.
- M0005 IN_PROGRESS — workspace inicial e shell GPUI criados; PR #9 DRAFT; CI atual em validação.
- M0006–M0019 BLOCKED pelas dependências da DAG.

## Entrega M0005

Workspace Cargo de quatro crates: `capri-domain`, `capri-application`, `capri-infrastructure`, `capri-desktop`. GPUI/gpui_platform estão pinados em 0.3.0. Domain tem identidade pura; Application fornece bootstrap sem efeitos externos; Infrastructure é fronteira vazia, sem I/O prematuro; Desktop contém entrypoint, root view e teste GPUI TestApp. O smoke crate M0004 continua independente via `workspace.exclude`. O guia de smoke manual está em `docs/M0005_WINDOWS_SMOKE.md`.

## CI e histórico

- Runs #23 falhou porque o smoke crate M0004 não estava excluído do workspace; corrigido.
- Runs #24/#25 falharam no `cargo fmt` por duas diferenças de formatação; corrigidas.
- Runs #26 (push) e #27 (pull_request), no HEAD `59c3484f0ea373adf55ac86c09f240aa1d7e5e59`, estavam IN_PROGRESS na última consulta.
- Checkout, instalação Rust 1.100.1 e geração do Cargo.lock passaram em ambos; a etapa de validação do workspace ainda estava rodando.
- Cargo.lock raiz ainda não foi incorporado; workflow está temporariamente configurado para gerar e enviar o artefato após validação.

## Critérios

- AC-01 NOT_VERIFIED — janela nativa não observada em Win10 22H2/Win11 desktop.
- AC-02 NOT_VERIFIED — fechar janela e confirmar encerramento do processo pendente.
- AC-03 NOT_VERIFIED — pins 0.3.0 no manifest; Cargo.lock ainda pendente de commit e CI final --locked.
- AC-04 PASS — root view só projeta identidade; sem rede/disco/SQL/operações longas.
- AC-05 NOT_VERIFIED — teste GPUI headless escrito; execução final CI pendente.
- AC-06 PASS — quatro crates e fronteiras aprovadas em ADR-CAPRI-010/014.

## Próximo passo

Reconsultar runs #26/#27. Se passarem, obter artefato Cargo.lock, incorporá-lo, remover geração/upload temporários e reexecutar CI com --locked. Se falharem, corrigir pela evidência dos logs. Depois executar `docs/M0005_WINDOWS_SMOKE.md` em Windows 10 22H2 e Windows 11. Não mesclar PR #9 sem autorização específica.

A working tree local original permanece NOT_VERIFIED.
