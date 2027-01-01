## Snapshot de retomada — M0007/R5 — 2027-01-01

- Repositório: `macrifilho13-netizen/Capri`; branch `mission/M0007-provider-lifecycle`; HEAD pré-atualização documental `e6434a1aba7fed72c3dc6bdaa5adc47542bdd67a`.
- PR #15 Draft/open; main `0b805d71ac73e3bd6a1b22853a8bda08132be8f1` inalterada.
- M0007 IN_PROGRESS: 4/6 PASS; AC-02/03 NOT_VERIFIED; M0008 BLOCKED; M0001–M0006 DONE.
- CI #255 terminou CANCELLED na tentativa 3. Os testes parciais das tentativas anteriores não cobrem R5; CI #252 3/3 SUCCESS permanece evidência histórica e também não cobre R5.
- Pesquisa de `bcode_confined_fs 0.0.1-alpha.1`: API handle-relative e link_count são promissores, mas licença MPL-2.0, versão alpha, classificação restrita de reparse tags e `SHARE_ALL` com FILE_SHARE_DELETE impedem adoção como correção. Detalhes na avaliação R5.
- Nenhuma modificação de código ou teste foi executada nesta retomada. O risco M0007-R5 continua OPEN e AC-02/03 NOT_VERIFIED.

---

# Estado persistente do projeto Capri

**Atualizado:** 2027-01-01 — CI #252 (PR #15).
**Fase:** P02 — configuração e ciclo de vida dos provedores.
**Commit de integração do código M0006:** f1e99da59acdb3cb46e9afe0501bc54f61968aa8.
**M0005:** DONE — 6/6 PASS, PR #9 integrada.
**M0006:** DONE — 6/6 critérios PASS, PR #11 integrada.
**M0007:** IN_PROGRESS — 4/6 AC PASS (01, 04, 05, 06); 2 NOT_VERIFIED (02, 03). CI #252 SUCCESS em 3/3 jobs no HEAD 07c4f9b2b1d21c4f11308bd542e07c7932569726.

## Estado técnico

| Área | Estado/evidência |
|---|---|
| Shell | Oito áreas em quatro grupos; smoke visual GPUI e ciclo de vida da janela passaram no run #252 em Windows 11 Enterprise ARM64 com alvo x64. |
| Arquitetura | Fronteiras verificadas pela CI #252; GPUI somente em Desktop; unsafe_code proibido nas crates Capri. |
| M0007 provider gateway | Ollama live, seleção/troca e inferência real validadas no run #252; 4/6 AC PASS. |
| Par provider/model inicial | Ollama local + Qwen3.5:2b aprovado por DEC-013; runtime fixado, catálogo, /api/show, troca para qwen3.5:0.8b e inferência /api/chat passaram. |
| Troca posterior de modelo | Troca validada sem alterar snapshot de requisição em andamento; falhas continuam fail-closed. |
| SecretStore | CI #252 verificou persistência Local em processos distintos com novos tokens de logon do mesmo SID, leitura e exclusão. Isolamento entre SIDs e reinício completo ainda não demonstrados. |
| Configuração persistente | JSON versionado sob LocalAppData; validação estrita, endpoint loopback allowlisted, referência opaca e sem valor de segredo. Testes de round-trip, rejeição, substituição e remoção passaram. M0007-R5 ainda bloqueia AC-02. |
| UI Providers | Carrega preferência, pré-seleciona modelo instalado, salva/remove preferência separadamente da ativação. Cadastro/remoção de credencial real pela UI ainda ausente. |
| Segurança do filesystem | OPEN — acesso atual por caminho não prova rejeição de todos os reparse points/junctions nem cobre hard links e TOCTOU. Bloqueia AC-02/AC-03. |
| Windows 10 22H2 | Não executado para M0007. |
| Windows 11 x64 nativo | Não comprovado; run #252 usou host ARM64 com alvo x64. |

## Estado Git observado

- Main observada no kickoff de M0007: 0b805d71ac73e3bd6a1b22853a8bda08132be8f1; não alterada nesta continuação.
- Branch: mission/M0007-provider-lifecycle.
- HEAD validado pela CI #252: 07c4f9b2b1d21c4f11308bd542e07c7932569726.
- PR #15: aberta, Draft, sem merge.
- Working tree local do usuário: NOT_VERIFIED; esta sessão utilizou a integração GitHub, não um checkout local.
- PR #12, antiga correção M0006, permanece intocada.

## Próxima execução M0007

1. Corrigir M0007-R5: ancorar I/O em handles de diretório/arquivo; validar o objeto efetivamente aberto, atributos de reparse point, identidade e contagem de links; impedir corrida de troca/remoção do destino.
2. Adicionar testes Windows específicos para junctions e demais reparse points, hard links, troca concorrente, leitura, substituição e remoção. Não presumir que uma crate de capability filesystem cubra esses casos sem prova.
3. Executar CI completa em novo HEAD e revisar logs/artefatos.
4. Completar inspeção end-to-end de configuração, logs e export e implementar o ciclo de credenciais na UI sem expor conteúdo secreto.
5. Completar a matriz pendente do ADR-CAPRI-013 (outro SID, reinício e cenários de perfil/falha) e documentar limites de suporte de OS/hardware.

**Gate:** AC-02/03 permanecem NOT_VERIFIED até prova dos itens que os bloqueiam. M0008 permanece BLOCKED até M0007 chegar a DONE. Não reabrir M0001–M0006.
