# PROMPT DE CONTINUIDADE — CAPRI / RECONCILIAÇÃO DO WORKSPACE

Você está iniciando um chat novo. Não presuma acesso ao histórico anterior. A primeira tarefa é inspecionar o workspace real utilizado no desenvolvimento recente; não selecione outra missão antes disso.

## Objetivo e regras

- Produto: Capri desktop em **Rust + GPUI**; núcleo modular em Rust.
- Baseline CAPRI-1.0-RB-0.1 aprovada por DEC-012.
- Preservar Policy Engine autoritativo e único Effect Dispatcher, deny-by-default e todas as restrições de segurança.
- O usuário informou avanço até M0012 e não quer reabrir missões concluídas.
- Nunca reabrir/reexecutar M0001–M0006; nunca redefinir M0008–M0012 como pendentes sem evidência. Localize o workspace, handoffs e provas antes de alterar estado.
- Uma missão por vez; seguir DAG, evidência e protocolo do playbook.

## Repositório e fotografias remotas

Repo: https://github.com/macrifilho13-netizen/Capri
- Visibilidade observada em 2027-01-01: público (`private:false`), divergindo de DEC-004 (privado). Tratar conteúdo como público; não adicionar segredos/dados privados.
- `main`: `0b805d71ac73e3bd6a1b22853a8bda08132be8f1` (snapshot de 2026-12-17).
- PR #15 / M0007: aberta, Draft, branch `mission/M0007-provider-lifecycle`, HEAD `07c4f9b2b1d21c4f11308bd542e07c7932569726` (commits posteriores a `6544d3e` só de documentação; código testável permanece em `6544d3e`).
- PR #16 / documentação: aberta, Draft, branch `docs/operational-capabilities-mission-refresh`; esta revisão documental não está integrada em main.
- Checkout/worktree mais recente do usuário: NOT_VERIFIED nesta sessão.

## M0007 — estado remoto, não confundir com workspace local

A PR #15 contém:
- Provider/model catalog e seleção dinâmica Ollama;
- SecretStore Windows com CRED_PERSIST_LOCAL_MACHINE;
- configuração tipada, endpoint allowlist exclusivo `http://127.0.0.1:11434`;
- preferência versionada em `%LOCALAPPDATA%\Capri\config\providers.json`, com referência opaca e sem valor secreto;
- tela Providers com salvar/remover preferência, separada da ativação do modelo.

CI:
- Run #222 no SHA anterior `60afa4000f4c8c6853c9815bcb7792cc25d2241c`: SUCCESS 3/3; AC-01/04/05/06 PASS; AC-02/03 NOT_VERIFIED.
- Run #239 no SHA e08473d, evento push: CANCELLED; validação Windows x64 falhou/foi cancelada e Ollama/GUI skipped pelo evento.
- Run #240 no mesmo SHA: CANCELLED nos 3 jobs.
- Runs #241/#242 no SHA 36e1e366 foram interrompidos por rustfmt.
- O commit `f0c31c1` inclui o teste de preferência substituída/removida; o HEAD atual `6544d3e` acrescenta `Default` ao repositório. Run #243 (push), no HEAD anterior `f0c31c1`: FAILURE por Clippy `new_without_default` em `provider_configuration_file.rs:47`, exit code 101. O commit `6544d3e` implementa `Default`; os commits `b904205`, `1a3a35f` e `856f3bb` atualizaram missão/evidências, sem mudança de código Rust. Run #243 falhou por Clippy; #244, #246 e #247 foram CANCELLED. Run #245 (push, SHA 6544d3e) seguia IN_PROGRESS no job Windows x64 e omitiu Ollama/GUI. Run #248 (pull_request, HEAD 856f3bb) está IN_PROGRESS nos três jobs: Windows x64, Ollama live e GUI. Verificar os resultados finais antes de promover critérios.
- Testes locais nesta sessão: NÃO EXECUTADOS; clone falhou por DNS de `github.com` e não há `cargo`, `rustc` ou PowerShell disponíveis.

Revisão de segurança:
- Comentário de revisão #6585542684 na PR #15 identificou que `symlink_metadata/is_symlink` não prova bloqueio de todos os Windows reparse points e que a separação entre verificação por caminho e abertura/rename deixa uma janela TOCTOU. Corrigir com operações por handle adequadas ao Windows e testes para junctions/reparse points e corridas. Não afrouxar segurança. AC-02/03 não podem ser promovidos com base nos runs cancelados.

## Decisões vigentes

- DEC-013: Ollama + Qwen3.5:2b primeiro par, modelo substituível; sem download automático, egress cloud, provider remoto ou endpoint LAN/custom aprovados implicitamente.
- DEC-014: CRED_PERSIST_LOCAL_MACHINE explícito, sem fallback SESSION/ENTERPRISE/plaintext.
- Rust + GPUI; modular monolith; Policy Engine/Effect Dispatcher únicos; deny-by-default.
- Kaggle Notebooks é extensão P07 proposta M0023, não serviço always-on/remote PC/provider de chat; requer dependências e CR de egress.
- Sem merge, release, force-push ou mudança de visibilidade sem autorização humana específica.

## Primeiro passo obrigatório

Acessar o checkout/workspace do usuário usado nas sessões recentes. Antes de modificar qualquer coisa, executar em PowerShell:
```powershell
git status --short --branch
git rev-parse HEAD
git log --oneline -25
git branch -avv
git remote -v
```

Não executar checkout, reset, clean, rebase, cherry-pick, merge ou push durante o inventário. Depois localizar o encerramento de M0012 e as evidências das missões M0007–M0012. Confrontar com as PRs/branches remotas, sem alterar documentos de missões concluídas.

Após reconciliação, se M0007 for a missão atual, retomar nela e tratar primeiro o comentário #6585542684, confirmar status final de CI e executar validação Windows adequada. Se o workspace provar que M0007 foi superada/encerrada noutro fluxo, preservar esse encerramento e selecionar pela DAG a primeira missão ainda incompleta/liberada. Não presumir qual cenário ocorreu.

## Encerramento

Registrar comandos/testes efetivamente executados, distinguir PASS/FAIL/CANCELLED/NOT_EXECUTED/NOT_VERIFIED, atualizar PROJECT_STATE, CURRENT_CONTEXT, MISSION_BOARD, INDEX, RISK_REGISTER, handoff e NEXT_SESSION_PROMPT. Não declarar missão concluída sem ACs e evidências revisáveis.

O relatório M0007 e o registro de riscos da branch incluem M0007-R5: reparse points/junctions, hard links e TOCTOU. Cap-std é candidato de avaliação, não dependência aprovada. Não marcar AC-02/03 PASS nem iniciar outra missão até testes e reconciliação do workspace.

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
