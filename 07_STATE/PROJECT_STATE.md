# Estado persistente do projeto Capri

**Playbook:** 2.1.0  
**Atualizado:** 2026-12-15  
**Fase:** P01 — Fundação  
**Missão ativa:** M0005 IN_PROGRESS — PR #9 DRAFT; AC-04 e AC-06 PASS por inspeção estática; AC-01/02/03/05 NOT_VERIFIED.  
**Main:** `002bf160344361b6191f7e3f6bceed31eaa69f8c`  
**Branch ativa:** `mission/M0005-gpui-app-foundation`  
**HEAD conhecido:** `59c3484f0ea373adf55ac86c09f240aa1d7e5e59`  
**PR:** https://github.com/macrifilho13-netizen/Capri/pull/9 (OPEN, DRAFT).

## Estado das missões

- M0001 DONE — 6/6 PASS.
- M0002 DONE — 7/7 PASS.
- M0003 DONE — 7/7 PASS documental.
- M0004 DONE — PR #8 mesclada; commit `002bf160344361b6191f7e3f6bceed31eaa69f8c`.
- M0005 IN_PROGRESS — workspace e shell GPUI inicial; 2/6 AC PASS por inspeção estática; CI em andamento.
- M0006–M0019 BLOCKED; não iniciadas.

## Estado técnico remoto

| Área | Estado |
|---|---|
| Workspace Cargo | Quatro crates criados na branch M0005 |
| Domain | Identidade de produto pura e teste unitário |
| Application | Runtime inicial sem efeitos externos e teste unitário |
| Infrastructure | Fronteira criada, sem adapters/I/O |
| Desktop | Entry point, GPUI root view e teste TestApp |
| GPUI pins | 0.3.0 pareados; Cargo.lock raiz aguardando incorporação |
| Smoke M0004 | Preservado e excluído do workspace |
| Janela/lifecycle Win10/Win11 | NOT_VERIFIED |
| Providers, conversa, tools, Skills, agentes, Browser/MCP, Computer Use | Fora do escopo e não implementados |

## Riscos e limites

- Runner Windows Server 2022 não comprova compatibilidade desktop de Windows 10 22H2/Windows 11.
- GPUI 0.3.0 é pré-1.0; compile/lockfile e runtime são gates M0005.
- TestApp headless não prova janela nativa.
- Working tree local original NOT_VERIFIED.
- Decisões abertas de produto, retenção, criptografia e Credential Manager persist permanecem inalteradas.

## Histórico recente

| Data | Evento |
|---|---|
| 2026-12-15 | M0004 DONE; PR #8 integrada no commit `002bf160344361b6191f7e3f6bceed31eaa69f8c` |
| 2026-12-15 | M0005 iniciada; branch e PR #9 DRAFT criadas |
| 2026-12-15 | Runs #23–#25 encontraram falhas corrigidas (workspace exclude e rustfmt); #26/#27 em andamento na última consulta |
