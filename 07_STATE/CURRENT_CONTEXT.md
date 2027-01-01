# Snapshot complementar — M0007 / R5 — 2027-01-01

- Repositório de trabalho confirmado nesta continuação: `macrifilho13-netizen/Capri`; não usar o repositório antigo `lmacrifilho-prog/Capri` para esta linha.
- Branch: `mission/M0007-provider-lifecycle`. HEAD antes desta atualização documental: `e6434a1aba7fed72c3dc6bdaa5adc47542bdd67a`. PR #15 permanece Draft/open; main `0b805d71ac73e3bd6a1b22853a8bda08132be8f1` permanece inalterada.
- Missão ativa: M0007; M0001–M0006 DONE e não reabrir; M0008 BLOCKED.
- M0007: 4/6 AC PASS (01,04,05,06); AC-02/03 NOT_VERIFIED; 0 FAIL.
- CI #252 foi SUCCESS 3/3 no HEAD antigo `07c4f9b2...`, mas não exercitou R5. CI #255 terminou CANCELLED na tentativa 3; os resultados parciais de fmt/Clippy/testes descritos na evidência não equivalem a workflow verde; nenhum job executou a matriz R5.
- R5: o arquivo `provider_configuration_file.rs` continua baseado em operações por caminho. A pesquisa do candidato `bcode_confined_fs 0.0.1-alpha.1` encontrou operações relativas a handles, identidade e hard-link count, mas backend Windows usa `SHARE_ALL` incluindo `FILE_SHARE_DELETE`, não expõe share_mode exclusivo, classifica como links somente reparse tags name-surrogate e herda MPL-2.0. Não adotar como solução completa.
- A consulta estável `MetadataExt::file_attributes()` pode ser uma verificação complementar do atributo `FILE_ATTRIBUTE_REPARSE_POINT` no handle, mas deve ser provada em toda abertura; não é validação já executada.
- Nenhum código Rust/Cargo.toml/Cargo.lock foi alterado nesta sessão. Nenhum teste local ou teste Windows R5 foi executado. Working tree local do usuário: NOT_VERIFIED.
- Próximo passo: avaliar uma primitiva que permita abrir relativamente a handles com share mode que bloqueie delete/rename durante validação/uso, consultar identidade/link count e recusar todos os reparse points por metadados do handle; construir testes Windows de rename/remove/hardlink concorrente antes de adotar dependência.
- Preservar Rust + GPUI, `#![forbid(unsafe_code)]` nas crates Capri, Policy Engine único, deny-by-default e ausência de execução arbitrária de scripts. Não fazer merge, não alterar main e não promover ACs.

---

# Contexto atual da Capri — M0007 em andamento

**Atualizado:** 2027-01-01 (America/Sao_Paulo), após CI #252.
**Main observada no kickoff:** 0b805d71ac73e3bd6a1b22853a8bda08132be8f1 (não alterada).
**Missão ativa:** M0007 — Configuração e ciclo de vida dos provedores.
**Branch:** mission/M0007-provider-lifecycle.
**HEAD validado:** 07c4f9b2b1d21c4f11308bd542e07c7932569726.
**PR #15:** aberta e Draft; não integrada.
**M0006:** DONE — 6/6 AC PASS e integrada.
**M0007:** IN_PROGRESS — 4/6 PASS (01, 04, 05, 06); 2 NOT_VERIFIED (02, 03).
**M0008:** BLOCKED — não iniciar antes do encerramento formal de M0007.

## Decisões aprovadas e invariantes

- DEC-013: Ollama local + Qwen3.5:2b é o primeiro par provider/model; o adapter não pode ser hardcoded para um único modelo. Catálogo e troca devem aceitar modelos instalados disponíveis.
- A troca vale para novas requisições; requisições em andamento conservam snapshot imutável. Falha de validação/ativação preserva a seleção anterior.
- Não baixar modelos automaticamente. Não há aprovação para provider remoto, endpoint LAN/custom ou envio de conteúdo à cloud.
- DEC-014 / ADR-CAPRI-013: persistência explícita CRED_PERSIST_LOCAL_MACHINE; sem fallback implícito para SESSION/ENTERPRISE e sem segredo em config/log/export.
- Preservar Rust + GPUI, #![forbid(unsafe_code)], Policy Engine autoritativo, egress deny-by-default e ausência de execução arbitrária de scripts.
- M0001–M0006 permanecem encerradas; não reabrir.

## Estado validado pelo CI #252

Run #252 — pull_request, SUCCESS, 3/3 jobs, checkout exato do HEAD acima:
- Windows Server 2022 / x64: fmt, Clippy, testes de workspace, verificação de fronteiras/unsafe e lifecycle; Credential Manager dummy armazenada, recuperada em processo com novo token de logon do mesmo SID e removida.
- Windows 11 Enterprise / ARM64 host: build/test x64, smoke da janela GPUI, captura, navegação de foco e encerramento.
- Ollama live: runtime verificado, catálogo com dois modelos, capabilities de Qwen3.5:2b, troca para Qwen3.5:0.8b com snapshot imutável e inferência real via /api/chat.
- Relatório: 07_STATE/EVIDENCE/M0007/CI-RUN-252-2027-01-01.md.

## Bloqueio atual — M0007-R5

A persistência de configuração foi adicionada em LocalAppData, com JSON versionado, validação estrita e apenas referência opaca para credencial. A UI Providers carrega/salva/remove preferência de modelo; não cadastra/remove a credencial real.

A implementação do arquivo ainda usa verificações e operações por caminho (symlink_metadata, fs::read, OpenOptions, fs::rename, fs::remove_file). A revisão PR #15 review #6585542684 apontou que isso não demonstra bloqueio de todos os reparse points/junctions e deixa janela TOCTOU; hard links também exigem tratamento. A CI #252 passou, mas não testa esses vetores. AC-02 e AC-03 permanecem NOT_VERIFIED.

## Próxima etapa verificável (ainda M0007)

1. Revisar opções de I/O relativas a um handle de diretório fixo, abertura sem seguir reparse points e compartilhamento Windows que impeça troca/remoção durante o uso.
2. Validar metadados do handle efetivamente aberto: tipo, atributos reparse point, identidade e número de links; não usar uma checagem de caminho seguida por nova abertura.
3. Implementar e testar junction/reparse points, hard links, concorrência rename/remove e operações load/save/delete no Windows; manter zero unsafe no código Capri e dependências exatas revisadas.
4. Reexecutar CI completa; depois revisar config/log/export e ciclo UI de credenciais, atualizar ACs e DoD.

## Limites conhecidos

- Isolamento de outro SID, reinício completo, Windows 10 22H2 e hardware x64 físico ainda não foram comprovados.
- A sessão atual usou GitHub API/connector; working tree local do usuário não foi observada.
- CI #246 foi cancelada; CI #245 push passou; CI #252 é a validação PR completa do HEAD atual.
- Nenhuma alteração foi feita em main; PR #15 segue Draft; nenhum merge executado.
