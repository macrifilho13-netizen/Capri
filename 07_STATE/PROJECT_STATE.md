# Estado persistente do projeto Capri

**Atualizado:** 2027-01-01 (America/Sao_Paulo)
**Estado operacional:** RECONCILIATION_REQUIRED — a sessão não tem acesso à worktree local que contém o avanço informado até M0012.
**Baseline funcional:** CAPRI-1.0-RB-0.1 — APPROVED por DEC-012.
**Arquitetura:** Rust + GPUI; modular monolith; Policy Engine e Effect Dispatcher únicos; deny-by-default.

## Fotografia remota observada

| Referência | Estado observado |
|---|---|
| Repositório | https://github.com/macrifilho13-netizen/Capri |
| Visibilidade | **Público** (`private: false`) em 2027-01-01; diverge da DEC-004 (privado). Tratar conteúdo como público. |
| `main` | `0b805d71ac73e3bd6a1b22853a8bda08132be8f1` — snapshot de 2026-12-17. |
| Branch M0007 | `mission/M0007-provider-lifecycle` — HEAD `07c4f9b2b1d21c4f11308bd542e07c7932569726` (últimos commits apenas documentais; código permanece em `6544d3e`). |
| PR #15 | Aberta, Draft, sem merge; M0007 IN_PROGRESS. |
| Branch documental | `docs/operational-capabilities-mission-refresh` — PR #16, aberta e Draft. |
| Worktree local | **NOT_VERIFIED** — não disponível nesta sessão. |

## Missões e reconciliação

- **M0001–M0006:** permanecem DONE conforme evidências persistentes existentes. Nenhum documento de missão concluída foi reaberto.
- **M0007:** o estado remoto verificável é IN_PROGRESS na PR #15. O trabalho acrescentou configuração tipada, repositório de preferência em arquivo local e controles de salvar/remover preferência na tela Providers. Não está encerrada.
- **M0008–M0012:** conversas recentes reportam avanço até M0012. A worktree/evidências correspondentes não foram disponibilizadas nesta sessão. Preservar os documentos e o histórico; não redefinir como pendentes nem reabrir. Estado de reconciliação: NOT_VERIFIED.
- **M0013–M0019:** não selecionar enquanto a saída de M0012 e a DAG efetiva não forem reconciliadas com o workspace atual.
- **M0020–M0023:** continuam propostas P07 pós-1.0. M0023 mantém Kaggle Notebooks como executor de jobs, sujeito aos gates e à Change Request de egress; sem upload, conexão ou execução operacional nesta sessão.

## M0007 — implementação e validação remota

PR #15 HEAD: `856f3bbd0928084800aff96de971b6b1daf30ce3`.

Implementação documentada na branch:
- seleção/catálogo de modelos Ollama e snapshots de requisição;
- SecretStore Windows com persistência Local explícita;
- DTO/serviço de configuração tipada e endpoint allowlist estrita (`http://127.0.0.1:11434`);
- arquivo versionado `%LOCALAPPDATA%\Capri\config\providers.json`, limitado, sem valor secreto e com referência opaca;
- UI Providers com carregar/salvar/remover preferência; salvar preferência não ativa o modelo.

**Evidências de CI:**
- Run #222, SHA `60afa4000f4c8c6853c9815bcb7792cc25d2241c`: SUCCESS 3/3 jobs. AC-01, AC-04, AC-05 e AC-06 foram registrados PASS; AC-02 e AC-03 permaneceram NOT_VERIFIED. Esse resultado não valida os commits posteriores.
- Run #239, no SHA `e08473d`, evento push: **CANCELLED**; o job Windows x64 falhou na etapa de validação e foi cancelado; Ollama e GUI foram skipped pelo evento push.
- Run #240, no SHA `e08473d`, evento pull_request: **CANCELLED** nos três jobs; passos de validação/build foram cancelados.
- Run #241/#242, no SHA `36e1e366`, foram interrompidos por `rustfmt` na nova asserção de substituição/remoção.
- O commit `f0c31c194dba202d0ee9d4873cfa56c87049195a` acrescentou `valid_configuration_can_be_replaced_and_removed`. O commit `6544d3ea5a9e6ba95ef853fca59f18a0fe9fc183` adicionou `Default` após a falha Clippy `new_without_default` do run #243 (exit code 101). Os commits `b904205`, `1a3a35f` e `856f3bb` atualizaram a descrição da M0007 e as evidências AC-02/AC-03; não alteraram código Rust. Run #244 (pull_request, SHA f0c31c1) terminou CANCELLED. Run #245 (push, SHA 6544d3e) ainda estava IN_PROGRESS apenas no job Windows x64; Ollama e GUI foram SKIPPED pelo evento push. Run #246 (pull_request, SHA 6544d3e) terminou CANCELLED; run #247 (pull_request, SHA 1a3a35f) também terminou CANCELLED. Run #248 (pull_request, HEAD atual `856f3bb`) estava IN_PROGRESS nos três jobs: Windows x64, Ollama live e Windows 11 GUI smoke. Nenhum resultado final de #245 ou #248 foi presumido.
- Testes locais NÃO EXECUTADOS: o checkout não pôde ser clonado porque a resolução DNS de `github.com` falhou; o ambiente também não disponibiliza `cargo`, `rustc` ou PowerShell. A validação disponível é a CI remota, ainda pendente para o HEAD atual.

Matriz conservadora: AC-01/04/05/06 têm evidência PASS apenas no SHA antigo do run #222; commits posteriores ainda precisam de validação no HEAD atual. AC-02 e AC-03 seguem NOT_VERIFIED. M0007 permanece IN_PROGRESS; não promover critério com base em run cancelado.

## Revisão de segurança M0007

Foi observada revisão estática em `crates/capri-infrastructure/src/provider_configuration_file.rs`:
- a verificação por `symlink_metadata`/`is_symlink` não comprova a rejeição de todos os reparse points do Windows;
- a checagem por nome separada da abertura/leitura/substituição deixa uma janela TOCTOU;
- os testes consultados cobrem caminhos comuns e não comprovam junctions/reparse points, hard links ou concorrência/TOCTOU.

Comentário de revisão registrado na PR #15 (review id `6585542684`). É um bloqueio de revisão estática, não uma prova de exploit. A correção deve usar operações Windows baseadas em handle e testes específicos, preservando menor privilégio e sem relaxar a policy. AC-02/03 não devem ser considerados aprovados até a correção, os testes e a inspeção end-to-end de config/log/export.

## Decisões e riscos

- DEC-013: Ollama local + Qwen3.5:2b como primeiro par; seleção substituível; sem download automático, provider remoto, endpoint LAN/custom ou egress cloud.
- DEC-014: Windows Credential Manager com `CRED_PERSIST_LOCAL_MACHINE` explícito; sem fallback SESSION/ENTERPRISE ou plaintext.
- DEC-004: repositório aprovado como privado, mas observado público. Nenhuma alteração de visibilidade foi executada.
- Nenhum controle de segurança, baseline ou arquitetura foi alterado nesta sessão.
- R-011: visibilidade pública divergente; manter todo conteúdo como público e não inserir segredos.
- R-012: divergência entre snapshot remoto e progresso local reportado até M0012.
- R-014: persistência de configuração Windows requer proteção demonstrada contra reparse points/TOCTOU.

## Próxima etapa segura

1. Obter a fotografia do workspace real usado no trabalho mais recente: branch, HEAD, `git status --short --branch`, histórico e refs.
2. Preservar mudanças locais; não executar checkout/reset/clean/rebase/merge antes do inventário.
3. Reconciliar evidências de M0007–M0012, sem reabrir missões concluídas.
4. Retomar M0007 apenas no branch correto e tratar o comentário de segurança; conferir runs CI cancelados e iniciar novas validações após correção.
5. Só depois da reconciliação selecionar a primeira missão incompleta/liberada pela DAG.

**Não houve merge, mudança de visibilidade, alteração de código ou teste local nesta atualização.**


## Atualização remota — retomada 2027-01-01 (19:30 BRT)

- PR #15 permanece aberta/Draft e não foi mesclada. HEAD da branch: `eaf3fb73d345f1750a8847555c0e816acf296237`.
- Os dois commits mais recentes da M0007 branch (`04d1939` e `eaf3fb7`) alteram somente Markdown: adicionam risco específico M0007-R5 ao relatório da missão e ao registro de riscos. Código Rust permanece no SHA `6544d3ea5a9e6ba95ef853fca59f18a0fe9fc183`.
- Run #245 (push, code SHA `6544d3e`) continuava IN_PROGRESS no job Windows x64; Ollama e GUI foram SKIPPED pelo evento push.
- Run #248 (PR, SHA `856f3bb`) foi cancelado na tentativa 1. A tentativa 2 foi parcialmente aceita: Ollama live está em execução; Windows x64 e Windows 11 GUI continuam CANCELLED. Não há matriz completa aprovada.
- AC-01/04/05/06 têm PASS somente no SHA antigo do run #222. AC-02/03 seguem NOT_VERIFIED.
- O risco M0007-R5 descreve reparse points/junctions, hard links e TOCTOU no repositório de configuração; permanece OPEN e bloqueia AC-02/03.
- Cap-std 4.0.3 é apenas uma alternativa técnica a avaliar: fornece operações filesystem relativas a um `Dir` aberto e documenta suporte Windows, mas ainda requer revisão de dependências/MSRV/licença e testes específicos; não foi adicionada ao Cargo.toml nem validada nesta sessão.
- A worktree local permanece NOT_VERIFIED; não foram executados cargo fmt/clippy/test/build locais.


## Atualização de CI M0007 — 2027-01-01, 19:33 BRT

- PR #15 permanece aberta/Draft. HEAD documental atual: `07c4f9b2b1d21c4f11308bd542e07c7932569726`. Os commits recentes atualizam somente Markdown/evidências; o código de produção permanece no SHA `6544d3ea5a9e6ba95ef853fca59f18a0fe9fc183`.
- Run #245 (push, SHA 6544d3e) segue com status API `IN_PROGRESS` no job Windows x64, sem atualização desde 19:22:40 e sem arquivo de log disponível. Não classificar como PASS nem FAIL.
- Run #248 (PR, SHA 856f3bb) terminou `CANCELLED` nas tentativas 1 e 2. Na tentativa 2, os jobs Windows x64, Ollama live e Windows 11 GUI foram todos CANCELLED.
- O relatório M0007 e AC-02/AC-03 foram atualizados na branch da missão para apontar M0007-R5 e o estado cancelado do CI. AC-02/03 permanecem `NOT_VERIFIED`; M0007 `IN_PROGRESS`.
- M0007-R5 continua OPEN: persistência por caminho não demonstrou proteção contra reparse points/junctions, hard links e TOCTOU. Cap-std é candidato de estudo, não foi adicionado nem validado.
- Sem checkout local, `cargo fmt`, `cargo clippy`, `cargo test`, `cargo build` e PowerShell não foram executados nesta sessão.

## Atualização de execução — CI #254 (2027-01-01, 16:56 BRT)

- PR #15 / M0007 permanece aberta e Draft; branch `mission/M0007-provider-lifecycle`, HEAD de CI `86d3a461219178de348f48ec088d61b76a4e9ab6`.
- GitHub Actions run #254 (`53190971443`), evento `pull_request`, foi observado como `in_progress`; a API retornou 3 jobs também `in_progress`: Windows x64 MSVC/Rust 1.100.1, Ollama live/Qwen3.5 e Windows 11 Enterprise GUI smoke. Passos de setup/checkout/toolchain (e runtime Ollama) terminaram com sucesso, mas as etapas de validação/build/teste ainda estavam em execução. Nenhum resultado final foi observado nesta sessão.
- PR #16 (auditoria documental) permanece aberta/Draft; nenhum merge foi executado.
- M0007 continua IN_PROGRESS: 4/6 AC PASS registrados no run #252/HEAD `07c4f9b`; AC-02 e AC-03 permanecem NOT_VERIFIED devido a M0007-R5 e gaps de inspeção end-to-end/UI de credenciais.
- M0007-R5 permanece OPEN: reparse points/junctions, hard links e TOCTOU no armazenamento de preferência. Não houve alteração de Rust nesta sessão.
- A worktree do usuário não está acessível nesta sessão. Nenhum comando local `cargo fmt`, `cargo clippy`, `cargo test`, `cargo build` ou PowerShell foi executado.
- A execução atual usou apenas leitura da API GitHub; não houve edição de código, push, merge, mudança de visibilidade, alteração de permissões ou execução Kaggle.
- Próximo passo: consultar novamente o resultado final de #254 e recuperar o checkout/workspace que contém o avanço reportado até M0012; reconciliar sem reabrir M0001–M0006 nem alterar M0008–M0012 sem evidência.


## Retomada técnica — 2027-01-01, 17:05 BRT

- Repositório e owner confirmados: `macrifilho13-netizen/Capri`; nenhum acesso ao checkout local/worktree do usuário nesta sessão.
- PR #15 permanece aberta/Draft, sem merge. Branch `mission/M0007-provider-lifecycle` avançou para `fd997687c3166de7d865526249cf7d1e8e47cc07`. Os dois commits desde `88cc43f79cac970b6e51b71963788f87313c17eb` alteraram somente Markdown: adicionaram `07_STATE/EVIDENCE/M0007/M0007-R5-TECHNICAL-ASSESSMENT-2027-01-01.md` e link no relatório M0007. Nenhum código Rust foi alterado.
- CI #255, tentativa 1, no SHA `88cc43f79cac970b6e51b71963788f87313c17eb`: job Ollama live terminou SUCCESS. Os logs confirmam `/api/tags` com dois modelos, `/api/show` para Qwen3.5:2b, troca para Qwen3.5:0.8b preservando snapshot em voo e inferência real `/api/chat`. Artefato `capri-ollama-live-53191412108`, ID `18422896636`, SHA-256 `ae2e904a0c788fe17c26f24ab6bacb1a333f16c3b84522dd8ac6e3014af9891a`.
- Na mesma tentativa 1, os jobs Windows x64 e Windows 11 GUI terminaram CANCELLED. Logs mostram `The operation was canceled` durante a compilação de dependências, sem erro de compilador/teste identificado antes do cancelamento. O job GUI não chegou à captura; nenhum artefato gráfico foi produzido.
- Uma nova tentativa foi observada na API como `run_attempt=2`, status `in_progress`, conclusão `null`, sem jobs retornados na primeira leitura. A chamada para reexecutar manualmente recebeu 403 informando que o workflow já estava em execução; não repetir enquanto estiver ativo. Consultar novamente a tentativa 2 antes de concluir.
- Avaliação R5 está registrada na evidência acima. `cap-std 4.0.3` pode auxiliar com diretórios abertos/operações relativas, mas não prova hard-link count; `MetadataExt::number_of_links` permanece API unstable/nightly na documentação consultada. Nenhuma dependência foi adicionada. R5 continua OPEN; AC-02 e AC-03 permanecem NOT_VERIFIED.
- Validação desta sessão: inspeção estática do arquivo de persistência e logs GitHub Actions; **não executados** cargo fmt/clippy/test/build locais nem testes R5 de junction/reparse point, hard link ou TOCTOU. Não houve alteração em `main`, merge, mudança de visibilidade ou permissões.
- Progresso reportado até M0012 continua NOT_VERIFIED por ausência da worktree. Preservar M0001–M0006 DONE e não reabrir nem alterar M0008–M0012. Não selecionar missão posterior até reconciliar o workspace mais recente.


## Estado incremental da CI #255 — tentativa 2 (2027-01-01, 17:06 BRT)

- Run #255 continua `in_progress`, tentativa 2, no SHA `88cc43f79cac970b6e51b71963788f87313c17eb`.
- Job `Windows x64 MSVC / Rust 1.100.1` (job `164720210680`) está `in_progress` no passo de validação do workspace/janela; os passos de Credential Manager e finalização ainda não começaram.
- Job `Windows 11 Enterprise desktop / native GUI smoke` (job `164720211901`) terminou `cancelled` durante o passo de build/teste. A captura de janela foi `skipped`; não há screenshot/artefato gráfico.
- Job `Ollama live integration / Qwen3.5` (job `164720246157`) terminou `success` novamente e completou os checks live e upload do artefato.
- A tentativa 2 não está concluída; não atribuir motivo ao cancelamento além do estado retornado e da linha de log `The operation was canceled`. Não houve evidência de falha de compilação/teste anterior ao cancelamento nos logs consultados.
- M0007 permanece IN_PROGRESS: 4/6 PASS da CI #252; AC-02/03 NOT_VERIFIED; R5 OPEN. A CI #255 não inclui testes de junction/reparse points, hard links ou TOCTOU.



## CI #255 — resultados detalhados e tentativa 3 (2027-01-01, 17:10 BRT)

- Tentativa 1, job Windows 11 Enterprise ARM64 host / x64 target: `cargo fmt --check`, Clippy do workspace e `cargo test --workspace --all-targets` terminaram sem erros reportados. Quatro suites mostraram 19, 14, 3 e 17 testes aprovados; suites vazias também retornaram sucesso. O job foi CANCELLED durante a compilação seguinte; não houve screenshot nem smoke gráfico.
- Tentativa 2, job Windows x64: format check, smoke do toolchain (1/1), build/run do smoke, verificações arquiteturais e Clippy do workspace com `-D warnings` terminaram sem erro. `cargo test --workspace --all-targets` começou e foi cancelado antes de resultados; Credential Manager não foi executado. Job GUI cancelado antes da captura. Ollama live SUCCESS.
- Tentativa 3: rerun isolado do job Windows x64 aceito pelo GitHub. Última leitura: Windows x64 `in_progress` durante instalação do toolchain; Windows 11 GUI `cancelled` antes da captura; Ollama live `success`. Sem conclusão final da tentativa.
- Os resultados acima pertencem ao HEAD de CI `88cc43f79cac970b6e51b71963788f87313c17eb`. Commits posteriores da branch M0007 alteram apenas documentação/evidências; nenhum código Rust mudou.
- M0007 continua IN_PROGRESS, 4/6 AC PASS com base em evidência anterior; AC-02/03 NOT_VERIFIED e M0007-R5 OPEN. Nenhuma tentativa executou testes de junction/reparse point, hard link ou TOCTOU. Sem testes locais nesta sessão.
- Worktree do usuário segue NOT_VERIFIED. Não reabrir M0001–M0006 nem M0008–M0012; não escolher M0013 até reconciliar o workspace que contém o progresso reportado até M0012.



## Estado final da CI #255 — tentativa 3 concluída (2027-01-01, 17:11 BRT)

- Workflow #255 foi concluído como CANCELLED, tentativa 3, HEAD de CI `88cc43f79cac970b6e51b71963788f87313c17eb`.
- Windows x64 MSVC job `164721806918`: CANCELLED durante instalação do toolchain; a etapa de validação workspace foi SKIPPED, sem build/teste completo/Credential Manager nesta tentativa.
- Windows 11 GUI job `164721808403`: CANCELLED durante build/teste; captura SKIPPED e sem screenshot.
- Ollama live job `164721808967`: SUCCESS novamente com integração real.
- Não serão iniciados retries repetidos desta CI nesta retomada.
- Resultados reutilizáveis: tentativa 1 GUI concluiu `fmt`, Clippy e testes do workspace sem falhas reportadas (suites de 19, 14, 3 e 17 testes); o job foi cancelado posteriormente durante compilação e não fez smoke gráfico. Tentativa 2 x64 concluiu `fmt`, smoke de toolchain 1/1, verificações arquiteturais e Clippy completo com `-D warnings`; teste completo foi cancelado ao iniciar.
- Nenhuma das três tentativas testou junctions/reparse points, hard links ou TOCTOU. M0007-R5 continua OPEN; AC-M0007-02/03 NOT_VERIFIED; M0007 IN_PROGRESS.
- A branch M0007 contém somente alterações documentais desde o HEAD de CI `88cc43f`; o código Rust permanece inalterado.
- Worktree local do usuário permanece NOT_VERIFIED; não reabrir M0001–M0006 ou M0008–M0012. A missão posterior não está selecionada antes da reconciliação das evidências de M0012.
