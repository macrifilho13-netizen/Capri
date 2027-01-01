# Registro de riscos vivo — Capri / auditoria documental 2027-01-01

| ID | Risco | Prob. | Impacto | Mitigação | Estado |
|---|---|---|---|---|---|
| R-001 | Working tree local do usuário não observável | Alta | Alto | Não afirmar estado local; obter fotografia antes de qualquer alteração local | OPEN |
| R-002 | Compatibilidade Windows 10 22H2 não demonstrada | Alta | Alto | Não declarar suporte Win10 sem executar matriz aprovada | OPEN |
| R-003 | GPUI pré-1.0 e APIs sujeitas a breaking changes | Média | Alto | Pins exatos, lockfile e CI | MITIGATED |
| R-004 | Prompt injection em provider/browser/Skill | Alta | Crítico | Separação instrução/dado e policy futura | OPEN |
| R-005 | Side effect não autorizado | Média | Crítico | Deny-by-default e aprovação backend | OPEN |
| R-006 | Exposição de credenciais/histórico | Média | Crítico | Secret storage e minimização | OPEN |
| R-007 | Computer Use atua no alvo errado | Média | Crítico | Resolver target, preview, aprovação e pós-condição | OPEN |
| R-008 | Storage/migração perde dados | Média | Alto | Transação, backup/restore e testes | OPEN |
| R-009 | Dependência/licença/supply chain incompatível | Média | Alto | Review, lockfile, audit e SBOM | OPEN |
| R-010 | Distribuição não confiável | Média | Alto | Provenance, hash/assinatura e rollback | OPEN |
| R-011 | Repositório remoto público apesar da DEC-004 aprovada para privado | Alta | Crítico | Tratar todo conteúdo como público; bloquear novos dados privados/secrets; executar secret scan completo do histórico Git, revogar/rotacionar qualquer credencial exposta e corrigir visibilidade por ação autorizada | OPEN |
| R-012 | Snapshot remoto da main e estado conversacional/local do projeto divergem (main aponta M0007 READY; PR #15 contém M0007 IN_PROGRESS; contexto recente do usuário relata avanço até M0012) | Alta | Alto | Reconciliar branch/worktree e ACs antes de escolher missão; ausência de PR/branch não prova ausência de trabalho local; preservar missões concluídas e não reabri-las | OPEN |
| **R-013** | **Dependência de Kaggle Notebooks para execução externa de jobs** | **Média** | **Alto** | **Tratar quota/accelerator como dinâmicos; validar termos, visibilidade e autenticação; limitar egress/inputs; verificar hashes e schema dos outputs; manter fallback local; não usar jobs persistentes ou controle remoto do PC** | **OPEN — M0023** |\n| **R-014** | **Persistência da preferência de provider pode aceitar reparse points/TOCTOU em Windows** | **Média** | **Alto** | **Substituir verificações por caminho por operações baseadas em diretório/handle, rejeitar reparse points não aprovados e testar junctions, reparse points, hard links e corrida entre inspeção/abertura/rename. Cap-std é candidato (Dir aberto + operações relativas), não solução já aprovada; verificar reparse tags Windows, junctions/mount points, hard links, race behavior, MSRV/licença/dependências e provar testes. Comentário #6585542684 na PR #15; risco detalhado como M0007-R5 no relatório da missão.** | **OPEN — M0007** |
| M0006-R1 | Compatibilidade fora do runner gráfico não comprovada | Média | Alto | Conclusão limitada ao Windows 11 ARM64 com app x64 emulado; Win10 e Windows 11 x64 nativo pendentes | OPEN |
| M0006-R2 | Evidência de foco não equivale a teclado físico | Média | Médio | Documentado: Win32 PostMessage, `ForegroundActivationGranted=False`; validação física/assistiva futura | OPEN |
| M0006-R3 | DPI físico limitado ao runner de 96 DPI | Média | Médio | Escala 1,5× coberta apenas por teste simulado | OPEN |
| M0006-R4 | CI pós-merge ainda precisa ser confirmado | Baixa | Alto | Resolvido: run #170 SUCCESS no merge commit `f1e99da59acdb3cb46e9afe0501bc54f61968aa8`; job Windows x64 MSVC concluído | RESOLVED |

M0006 foi encerrada com 6/6 critérios PASS. Riscos residuais de plataforma e método permanecem explicitamente abertos e não foram mascarados. A auditoria de 2027-01-01 mantém R-011/R-012/R-014 abertos. PR #15 M0007 está em f0c31c1; #239/#240 no HEAD anterior foram CANCELLED, #241/#242 pararam por rustfmt e #243 falhou por Clippy `new_without_default` em `provider_configuration_file.rs:47`; #244 estava em execução. A revisão estática observou risco reparse-point/TOCTOU no repositório de configuração. O workspace local continua NOT_VERIFIED; não selecionar missão posterior até reconciliar.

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
