# Estado persistente do projeto Capri

**Playbook:** 2.1.0  
**Atualizado:** 2026-12-15  
**Fase:** P01 — Fundação  
**Missão ativa:** M0005 IN_PROGRESS — 5/6 critérios PASS; AC-01 aguarda observação visual em Windows desktop.  
**Main:** `002bf160344361b6191f7e3f6bceed31eaa69f8c`  
**Branch ativa:** `mission/M0005-gpui-app-foundation`  
**HEAD validado:** `3f817233858c7433676d4fc125fc7026423a1fbc` (limpeza de manifest aguardando CI)  
**PR:** https://github.com/macrifilho13-netizen/Capri/pull/9 (OPEN, DRAFT).

## Estado das missões

- M0001 DONE — 6/6 PASS.
- M0002 DONE — 7/7 PASS.
- M0003 DONE — 7/7 PASS documental.
- M0004 DONE — PR #8 mesclada; commit `002bf160344361b6191f7e3f6bceed31eaa69f8c`.
- M0005 IN_PROGRESS — 5/6 critérios PASS; CI #37/#38 aprovado; limpeza de dependência em revalidação.
- M0006–M0019 BLOCKED; não iniciadas.

## Estado técnico remoto

| Área | Estado |
|---|---|
| Workspace Cargo | Quatro crates na branch M0005 |
| Domain | Identidade pura e teste unitário aprovado |
| Application | Runtime inicial sem efeitos externos e teste unitário aprovado |
| Infrastructure | Fronteira vazia, sem adapters/I/O; não ligada ao Desktop prematuramente |
| Desktop | Entry point, GPUI root view, TestApp e smoke HWND/lifecycle |
| GPUI pins | 0.3.0 pareados; Cargo.lock versionado |
| CI | Runs #37/#38 SUCCESS; fmt/tree/Clippy/test/build com --locked aprovados |
| Janela/lifecycle | HWND visível e fechamento limpo no runner Windows Server 2022; desktop Win10/11 ainda não observado |
| Providers, conversa, tools, Skills, agentes, Browser/MCP, Computer Use | Fora do escopo e não implementados |

## Riscos e limites

- Runner Windows Server 2022 não comprova compatibilidade visual em Windows 10 22H2/Windows 11 desktop.
- GPUI 0.3.0 é pré-1.0; manter pins e lockfile.
- Working tree local original NOT_VERIFIED.
- Decisões abertas de produto, retenção, criptografia e Credential Manager persist permanecem inalteradas.

## Histórico recente

| Data | Evento |
|---|---|
| 2026-12-15 | M0004 DONE; PR #8 integrada em main |
| 2026-12-15 | M0005 iniciada; branch e PR #9 DRAFT criadas |
| 2026-12-15 | Runs #37/#38 aprovados; lockfile e teste nativo de janela confirmados no runner Server 2022 |
| 2026-12-15 | Dependência Infrastructure removida do manifest Desktop por não ser consumida; CI da limpeza pendente |
