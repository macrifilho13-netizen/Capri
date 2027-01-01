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
