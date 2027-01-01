# M0007 — Configuração e ciclo de vida dos provedores

**Fase:** P02  
**Ordem:** 06  
**Estado:** `IN_PROGRESS` — 4/6 AC PASS (AC-01, 04, 05 e 06); 2/6 `NOT_VERIFIED` (AC-02 e AC-03). A CI #252 passou em 3/3 jobs no HEAD 07c4f9b; configuração persistente e UI agora têm cobertura de build/testes, mas M0007-R5 (reparse points, hard links e TOCTOU) ainda bloqueia a aprovação de AC-02/03 e o encerramento.  
**Dependências:** M0005 (`DONE`), M0003 (`DONE`); M0006 (`DONE`) confirmada como contexto de shell.  
**Branch:** `mission/M0007-provider-lifecycle`.  
**Base inicial da branch:** `0b805d71ac73e3bd6a1b22853a8bda08132be8f1`.  
**Início:** 2026-12-17.

## 1. Objetivo

Permitir configurar provedores/modelos com credenciais protegidas e contratos estáveis, incluindo selecionar e trocar o modelo ativo sem acoplamento a um modelo nominal.

## 2. Resultado esperado

Provider gateway com cadastro, validação, conectividade, erros, gerenciamento seguro de credenciais e catálogo/seleção/troca validada de modelos.

## 3. Por que esta missão existe

Esta missão transforma uma parte do roadmap em resultado verificável. Ela não autoriza executar trabalho de missões futuras. O foco é produzir a menor entrega completa que satisfaça os requisitos associados, mantenha a arquitetura e reduza os riscos descritos.

## 4. Entradas obrigatórias

- `AI_RULES.md` e `AGENTS.md`.
- `01_GOVERNANCE/OPERATING_CONTRACT.md`, `DEFINITION_OF_DONE.md`, `SECURITY_RULES.md`, `HUMAN_APPROVALS.md`.
- `01_GOVERNANCE/DECISION_LOG.md`.
- `02_PRODUCT/PRODUCT_VISION.md`, `V1_SCOPE.md`, `REQUIREMENTS.md`, `ACCEPTANCE_TRACEABILITY.md`, `OPEN_PRODUCT_DECISIONS.md`.
- `03_ARCHITECTURE/ARCHITECTURE_PRINCIPLES.md`, `PROVIDER_CONTRACT.md`, `CONFIGURATION_AND_FEATURE_FLAGS.md`, `STORAGE_AND_MIGRATIONS.md` e ADR-CAPRI-013 (Windows Credential Manager).
- ADR-CAPRI-010 (modular monolith) e ADR-CAPRI-011 (policy/egress).
- `04_ROADMAP/ROADMAP.md` e `PHASE_GATES.md`.
- `07_STATE/PROJECT_STATE.md`, `MISSION_BOARD.md`, `RISK_REGISTER.md`, `BACKLOG.md`, `DECISION_REGISTER.md`.
- Entregáveis/evidências das dependências M0005 e M0003, encerramento M0006 e estado remoto da `main`.

## 5. Tarefas detalhadas

1. Implementar e verificar o primeiro par aprovado (Ollama local + Qwen3.5:2b), sem codificar o ID do modelo no adapter; enumerar os modelos disponíveis e permitir trocar o modelo selecionado após validação.
2. Implementar configuração tipada e validação antes de persistir.
3. Integrar SecretStore Windows Credential Manager conforme ADR-CAPRI-013, passando explicitamente `CRED_PERSIST_LOCAL_MACHINE` em toda gravação; validar persistência, isolamento por usuário e falhas sem fallback.
4. Implementar provider adapter/gateway e capabilities efetivamente declaradas e verificadas.
5. Mapear erros de auth, authorization, quota/rate limit, rede, timeout, provider e endpoint.
6. Criar testes de contrato com fakes e integração real opt-in, sem depender de credencial real em CI.
7. Exibir status e ações de conectar/desconectar/remover sem expor segredo.

## 6. Limites e não objetivos

- Não implementar escopo pertencente a outra missão.
- Não alterar baseline, arquitetura, permissões ou dependências críticas sem registrar decisão/CR.
- Não presumir que API, versão, modelo ou serviço funciona sem verificar fonte oficial e testar.
- Não descartar alteração preexistente do usuário.
- Não transformar protótipo, mock ou stub em alegação de funcionalidade pronta.
- Não armazenar credenciais em config, SQLite, logs, clipboard, prompts, export ou crash payload.
- Não aceitar defaults silenciosos de endpoint customizado ou persistência de credencial.
- Operações externas, destrutivas, privilegiadas, push, merge e publicação seguem `HUMAN_APPROVALS.md`.
- Se o estado real contradisser o plano, documentar a divergência e solicitar decisão apenas se irreversível/material.

## 7. Entregáveis

- Provider gateway funcional para o conjunto explicitamente aprovado.
- Configuração tipada e validação antes de persistir/ativar.
- SecretStore Windows seguro, com referência opaca e política de persistência aprovada.
- Provider adapters e mapa de capabilities verificadas, por modelo/endpoint/data.
- Testes de contrato, unidade, negativos e integração opt-in.
- Evidência por critério em `07_STATE/EVIDENCE/M0007/`.
- Relatório de execução atualizado neste arquivo.
- Atualização do estado, board, riscos, backlog, decisões e handoff.

## 8. Critérios de aceitação

- [x] **AC-M0007-01:** O par inicial está enumerado/versionado e o adapter não é fixado a um único modelo; a seleção de outro modelo disponível pode ser validada e ativada para novas requisições sem redirecionar requisições em andamento.
  - Evidência: `07_STATE/EVIDENCE/M0007/AC-M0007-01.md`.
  - Estado: `PASS`.
- [ ] **AC-M0007-02:** Configuração inválida não é salva/ativada silenciosamente; uma troca inválida não substitui o modelo ativo anterior.
  - Evidência: `07_STATE/EVIDENCE/M0007/AC-M0007-02.md`.
  - Estado: `NOT_VERIFIED`.
- [ ] **AC-M0007-03:** Credencial não aparece em logs, export ou config texto puro.
  - Evidência: `07_STATE/EVIDENCE/M0007/AC-M0007-03.md`.
  - Estado: `NOT_VERIFIED`.
- [x] **AC-M0007-04:** Falhas comuns são classificadas com mensagem acionável.
  - Evidência: `07_STATE/EVIDENCE/M0007/AC-M0007-04.md`.
  - Estado: `PASS`.
- [x] **AC-M0007-05:** Capabilities do provider não são presumidas nem inventadas.
  - Evidência: `07_STATE/EVIDENCE/M0007/AC-M0007-05.md`.
  - Estado: `PASS`.
- [x] **AC-M0007-06:** Testes de contrato cobrem sucesso, erro, timeout e cancelamento quando suportado.
  - Evidência: `07_STATE/EVIDENCE/M0007/AC-M0007-06.md`.
  - Estado: `PASS`.

## 9. Plano de validação

- Validar cada entregável contra critério associado.
- Executar testes pertinentes em ambiente identificado; não substituir teste real por afirmação.
- Cobrir fluxo positivo, negativo, limites, timeout/cancelamento e regressão quando aplicável.
- Registrar comandos exatos, exit code, SHA e resumo de saída; sanitizar dados.
- Separar testes fake determinísticos de integração real opt-in.
- Se o recurso depender de serviço/credencial indisponível, registrar `NOT_VERIFIED` e impacto.
- Verificar a matriz Windows aprovada; não extrapolar resultados do runner para hardware/OS não testados.

## 10. Riscos e bloqueios específicos

| ID | Risco | Impacto | Mitigação/evidência | Estado |
|---|---|---|---|---|
| M0007-R1 | Adapter ou fluxo de seleção pode ficar acoplado ao Qwen3.5:2b e impedir troca futura | O produto ficaria limitado ao primeiro modelo aprovado | Adapter genérico por provider; model ID como configuração; catálogo, validação e troca com preservação da seleção anterior; testes com pelo menos dois modelos de fixture quando viável | OPEN |
| M0007-R2 | Persistência local selecionada pode não ser aplicada ou persistir incorretamente em todos os cenários Windows aprovados | Credenciais podem desaparecer, ficar acessíveis fora do escopo ou falhar sem diagnóstico | DEC-014 define CRED_PERSIST_LOCAL_MACHINE; CI #252 confirmou gravação, leitura em novo token de logon do mesmo SID e exclusão. Isolamento entre SIDs, reinício completo, perfil ausente e demais cenários ADR continuam pendentes; falhar fechado. | MITIGATED — matriz incompleta |
| M0007-R3 | Endpoint não confiável ou egress fora do escopo selecionado | Exposição de contexto a host indevido | Loopback para provider local; HTTPS/origem verificados para remoto; sem endpoint custom permissivo | OPEN |
| M0007-R4 | Capabilities, rate limit e cancelamento diferem por modelo/versão | Falsa promessa ou estado inconsistente | Descobrir/testar por provider/model/endpoint e registrar data; desconhecido = unsupported | OPEN |
| M0007-R5 | Repositório de configuração pode seguir reparse points/junctions ou sofrer troca de caminho entre verificação e uso (TOCTOU); hard links também precisam ser tratados | Leitura/gravação fora do objeto de configuração pretendido e corrupção de dados | Usar diretório aberto por handle e operações relativas ao handle; provar comportamento Windows para junctions/reparse points e hard links; validar identidade/link count do arquivo aberto; testar substituição concorrente e rename/remove com diretório fixado. Avaliar cap-std como candidato, sem presumir que resolve todos os casos antes dos testes. | OPEN — bloqueia AC-02/AC-03 |

## 11. Relatório de execução

- Data: 2026-12-17.
- Repo: `macrifilho13-netizen/Capri`.
- Main/base da PR #15: `0b805d71ac73e3bd6a1b22853a8bda08132be8f1`.
- Branch: `mission/M0007-provider-lifecycle`.
- PR #15: Draft, aberta, sem merge; integração apenas após DoD e autorização humana separada.
- Working tree local do usuário: `NOT_VERIFIED`; esta execução usou a integração GitHub, sem acesso a um checkout local.
- Código de backend adicionado na branch: tipos de provider/model/capabilities; `ModelSelectionService` com validação de disponibilidade, capabilities, preservação do modelo anterior e snapshots imutáveis; adapter Ollama loopback-only para catálogo e metadados; adapter Windows Credential Manager com persistência Local explícita, leitura de volta da metadata e limite de blob.
- Probes adicionados: binário de integração Ollama, binário de credencial dummy e script para testar dois processos autenticados com tokens de logon novos do mesmo usuário.
- Testes associados: seleção/troca/snapshot; catálogo e capabilities; classes de erro HTTP/transporte; redaction de `SecretValue` e `SecretReference`; round-trip/update/delete e metadata Local em Windows.
- Implementação adicional no HEAD `6544d3e`: configuração tipada (`ProviderConfigurationService`), persistência versionada em `%LOCALAPPDATA%/Capri/config/providers.json` sem valor de segredo, e ações da UI Providers para carregar/salvar/remover preferência. Salvar preferência não ativa modelo; ativação continua ação separada. Novo teste `valid_configuration_can_be_replaced_and_removed` cobre substituição e remoção. A credencial real continua fora da UI; somente uma referência opaca pode ser persistida. A integração end-to-end de logs/export não está demonstrada.
- CI anterior: run #191 no SHA `e70e34b76a2923ca05be5c57e5b79c27087aac99` terminou com os dois jobs Windows em sucesso e forneceu cinco capturas do smoke gráfico; não testou Ollama live nem novo logon.
- CI do HEAD `39b6f01b660d1468b3d19bbc472878781c05f681`: run #195 (push) passou por fmt/Clippy/testes/build e smoke nativo da janela, mas falhou ao preparar o usuário temporário para o teste de credenciais: o nome gerado tinha 26 caracteres e o Windows limita o nome local a 20. O erro ocorreu antes da criação da conta e antes de qualquer gravação de credencial; o nome foi encurtado para `CapriP_<10 hex chars>`.
- Run #196 (PR) compilou com sucesso o binário do probe Ollama, mas o passo PowerShell terminou antes de iniciar o servidor porque invocava `ollama version` em vez do argumento CLI `--version`. O job não provou catálogo, troca ou inferência. Os jobs Windows x64 e Windows 11 estavam em andamento no momento da inspeção; a execução de persistência do job x64 estava sujeita ao mesmo problema de nome.
- Correções preparadas para a próxima revisão: encurtar o nome da conta temporária; remover a chamada CLI de versão e não duplicar inferência; o binário Rust será a fonte única do teste `/api/generate`. Testes adicionais de timeout, classificação e mensagens acionáveis também foram preparados.
- Evidências individuais: `07_STATE/EVIDENCE/M0007/AC-M0007-01.md` a `AC-M0007-06.md`. Após CI #222: AC-01/04/05/06 `PASS`; AC-02/03 `NOT_VERIFIED`. A execução #222 supersede a pendência operacional registrada em #196 para o probe live; o ZIP do artefato foi registrado no log como enviado, mas não foi recuperado pela API nesta revisão.
- Critérios aprovados: 4/6 (AC-01, AC-04, AC-05, AC-06), conforme CI #222.
- Critérios reprovados: 0.
- Critérios não verificados: 2 (AC-02 e AC-03).
- Estado: `IN_PROGRESS`.

## 12. Encerramento

Aplicar DoD. Só alterar estado para `DONE` após todos os AC obrigatórios estarem `PASS` ou `N/A_APPROVED`, entregáveis revisados e riscos críticos resolvidos/aceitos. Se houver critério em aberto, estado permanece `IN_PROGRESS`, `IN_REVIEW` ou `BLOCKED`. Atualizar `07_STATE/PROJECT_STATE.md`, `MISSION_BOARD.md`, `RISK_REGISTER.md`, `BACKLOG.md` e `DECISION_REGISTER.md` quando aplicável.

## 13. Prompt de execução

> ## Prompt autocontido para executar M0007
>
> Você é o agente de desenvolvimento da Capri. Leia as entradas obrigatórias listadas nesta missão integralmente. Confirme o HEAD atual da `main`, PRs abertas, branch, SHA e working tree disponível (ou `NOT_VERIFIED`). Execute exclusivamente M0007.
>
> DEC-013 já aprovou Ollama local + Qwen3.5:2b como primeiro par, com requisito obrigatório de catálogo e troca posterior de modelo sem hardcode. Não tratar Qwen como modelo único. Aplicar a política já aprovada em DEC-014: CRED_PERSIST_LOCAL_MACHINE explícito, sem default/fallback; validar todos os cenários do ADR-CAPRI-013. Não peça nem grave segredo real no chat. Em seguida, implemente configuração tipada, SecretStore, provider adapter/gateway, capacidades verificadas, classificação de erros e testes de contrato, incluindo troca validada e snapshot de modelo por requisição. Siga limites da baseline, ADR-CAPRI-013, PROVIDER_CONTRACT e SECURITY_RULES. Não enviar dados para serviços externos sem aprovação específica. Não fazer merge/publicação sem autorização. Ao terminar, valide cada AC, atualize estado/board/risco/backlog/decisões, preencha o relatório e prepare handoff/prompt completo. Se bloqueado, mantenha critérios NOT_VERIFIED e registre a decisão exata necessária.


## Addendum de execução — CI #222 (revisão em 2027-01-01)

A execução #222, no SHA `60afa4000f4c8c6853c9815bcb7792cc25d2241c`, terminou SUCCESS em 3/3 jobs: Ollama live, Windows x64 MSVC e Windows 11 GUI smoke. Relatório: `07_STATE/EVIDENCE/M0007/CI-RUN-222-2026-12-17.md`.

**Estado atualizado:** 4/6 AC PASS (01, 04, 05, 06), 0 FAIL e 2 NOT_VERIFIED (02, 03). M0007 continua IN_PROGRESS. Gaps: configuração tipada/persistente, integração da UI Providers e inspeção end-to-end de logs/export/configuração. A matriz de logon confirmou apenas processos com novos tokens do mesmo SID; não confirmou isolamento entre usuários diferentes nem reboot completo.

Não houve build ou teste local nesta revisão; os resultados são exclusivamente do GitHub Actions. PR #15 continua Draft, sem merge.


## Addendum — configuração persistente, UI e validação pendente (2027-01-01)

HEAD remoto observado: 6544d3ea5a9e6ba95ef853fca59f18a0fe9fc183.

- A camada Application contém ProviderConfigurationService, DTO de entrada e validação fechada do provider ollama, endpoint http://127.0.0.1:11434, ModelId e referência opaca.
- Infrastructure contém FileProviderConfigurationRepository, arquivo versionado sob LocalAppData, limite de 16 KiB, desserialização estrita, revalidação do endpoint ao carregar e escrita em arquivo temporário seguida de sync/rename.
- O arquivo guarda somente provider ID, endpoint allowlisted, model ID, estado enabled e referência opaca. Não contém o valor da credencial.
- A tela Providers carrega preferência, salva preferência para um modelo instalado e remove a configuração salva. Salvar não ativa o modelo.
- O commit 6544d3e acrescentou Default para FileProviderConfigurationRepository, corrigindo o Clippy new_without_default observado no run #243 no SHA anterior.
- O run #245 (push) e o run #246 (pull_request) foram iniciados para o SHA 6544d3e. Ambos estavam IN_PROGRESS na última consulta. Nenhum resultado final foi declarado.
- O run #243, no SHA f0c31c1, falhou em Clippy por new_without_default; não validar o HEAD mais recente com esse resultado anterior. Os runs #239/#240 em SHA anterior foram CANCELLED e #241/#242 foram interrompidos por rustfmt.
- Não houve execução local de cargo fmt/clippy/test/build nesta sessão.

### Revisão de segurança ainda aberta

A revisão estática de provider_configuration_file.rs apontou que symlink_metadata/is_symlink não comprova a rejeição de todos os reparse points do Windows e que operações por caminho deixam uma janela de substituição entre verificação e uso. O comentário #6585542684 foi registrado na PR #15 quando o HEAD era e08473d; o código de persistência observado em 6544d3e ainda mantém a mesma abordagem por caminho. Risco M0007-R5 permanece OPEN. É necessário adotar operações por handle com proteção de diretório e arquivo, testar junctions/reparse points e concorrência, e então repetir CI.

**Matriz conservadora:** AC-01/04/05/06 têm PASS apenas no SHA 60afa400 (run #222); AC-02 e AC-03 seguem NOT_VERIFIED; nenhum critério é promovido com base em runs cancelados, falhos ou ainda em execução. M0007 permanece IN_PROGRESS.


## Addendum — CI após M0007-R5 (2027-01-01, 19:32 BRT)

- HEAD da branch documental da missão antes deste addendum: `4142356025855a84359a57c7a3397c58980d3b99`; o código de produção permanece no SHA `6544d3ea5a9e6ba95ef853fca59f18a0fe9fc183`.
- Run #245 (push, code SHA `6544d3e`) continua retornando `IN_PROGRESS` para o job Windows x64; `updated_at` não avançou desde 19:22:40 e o endpoint de logs ainda não forneceu arquivo. Não declarar PASS/FAIL.
- Run #248 (PR, SHA `856f3bb`) terminou `CANCELLED` na tentativa 1 e também na tentativa 2. Na tentativa 2, os jobs Ollama live, Windows x64 e Windows 11 GUI terminaram CANCELLED.
- O HEAD `4142356` e os commits documentais seguintes não alteram Rust. A ausência de execução dos testes no novo código é mantida como pendência de evidência, não como falha de teste.
- AC-02/AC-03 continuam `NOT_VERIFIED`; M0007 continua `IN_PROGRESS`.

## Addendum de continuidade — CI #252 e estado de segurança (2027-01-01)

- HEAD validado: 07c4f9b2b1d21c4f11308bd542e07c7932569726; branch mission/M0007-provider-lifecycle; PR #15 permanece aberta e Draft.
- GitHub Actions run #252 (53188391594), evento pull_request, conclusão SUCCESS, 3/3 jobs. Relatório: 07_STATE/EVIDENCE/M0007/CI-RUN-252-2027-01-01.md.
- Windows Server 2022 / x64: cargo fmt --all -- --check, Clippy de workspace com -D warnings, testes de workspace e validação de fronteiras arquiteturais passaram. O teste do Credential Manager gravou uma credencial dummy, recuperou-a em processo separado com novo token de logon do mesmo SID e a apagou.
- Windows 11 Enterprise em host ARM64: compilação/teste do alvo x64, abertura e encerramento da janela GPUI, capturas e probes de foco/teclado passaram. Isso não é validação em hardware x64 nativo.
- Integração Ollama live: runtime fixado e verificado; catálogo retornou dois modelos, /api/show validou capabilities de qwen3.5:2b, a troca para qwen3.5:0.8b preservou o snapshot anterior e /api/chat concluiu inferência real.
- A configuração tipada/versionada em LocalAppData, as validações fail-closed, a UI de preferência e os testes de substituição/remoção passaram no workspace. A UI salva/remove preferência de modelo; não implementa ainda o ciclo completo de cadastrar/remover credencial real.
- **Não promover AC-02 nem AC-03.** A revisão estática #6585542684 identificou que o acesso ao arquivo continua baseado em caminho, sem prova de rejeição de todos os reparse points/junctions, de hard links e de mitigação da corrida TOCTOU. M0007-R5 permanece OPEN e bloqueia ambos os critérios.
- Limites restantes: corrigir a fronteira de filesystem usando handle/identidade do objeto e operações relativas ao diretório fixado; testes Windows para junction/reparse point, hard link e substituição/remoção concorrente; inspeção end-to-end de config/log/export; fluxo UI de credenciais; isolamento entre usuários e reinício completo; Windows 10 22H2 e hardware x64 físico.
- O run #246 no código anterior foi cancelado; o run #245 push foi bem-sucedido, e o run #252 é a validação PR completa do HEAD 07c4f9b.
- Estado: 4/6 AC PASS, 0 FAIL, 2 NOT_VERIFIED; M0007 IN_PROGRESS. M0008 continua BLOCKED. Nenhuma missão concluída foi reaberta, nenhum merge foi executado e main não foi alterada.


## 14. Avaliação técnica do bloqueio M0007-R5 — 2027-01-01

Foi adicionada a evidência `07_STATE/EVIDENCE/M0007/M0007-R5-TECHNICAL-ASSESSMENT-2027-01-01.md`. A inspeção confirma que o código atual ainda usa operações por caminho. A documentação de `cap-std 4.0.3` sustenta o uso de diretório aberto para operações relativas e registra a condição Windows de não compartilhar delete no handle de diretório, mas não comprova o controle de hard links exigido por R5. A API estável Rust consultada também não expõe `MetadataExt::number_of_links` no toolchain estável fixado.

**Decisão:** não adicionar dependência nem alterar código até existir uma interface auditada que valide atributos, identidade e link count no handle efetivamente usado. Manter R5 OPEN e AC-02/03 NOT_VERIFIED. Nenhum `unsafe` foi introduzido.

Na CI #255 (HEAD documental `88cc43f79cac970b6e51b71963788f87313c17eb`), o job Ollama live terminou SUCCESS; Windows x64 e Windows 11 GUI ainda estavam IN_PROGRESS na última consulta. Não foram executados testes locais nem testes R5.


## 15. Candidato adicional para R5 — 2027-01-01

A avaliação técnica também examinou `arcforge-platform-fs 0.1.0` (MIT; Rust 1.100.1). A crate oferece funções Windows que trabalham com handles, identificam objetos e detectam reparse points. Contudo, a fonte `src/windows/filesystem.rs` consultada não apresenta verificação/exposição de `NumberOfLinks`; portanto, a identidade de arquivo não prova ausência de hard links. Sua abertura inicial de diretório por caminho também requer avaliação adicional. Não foi adicionada como dependência nem considerada solução completa para M0007-R5. Detalhamento na evidência `07_STATE/EVIDENCE/M0007/M0007-R5-TECHNICAL-ASSESSMENT-2027-01-01.md`.

R5 permanece OPEN; AC-M0007-02/03 permanecem NOT_VERIFIED. Nenhuma alteração Rust, build/teste R5 ou promoção de AC nesta atualização.



## 16. Atualização detalhada da CI #255 — 2027-01-01

A evidência detalhada está em `07_STATE/EVIDENCE/M0007/M0007-R5-TECHNICAL-ASSESSMENT-2027-01-01.md`.

- Tentativa 1: no job Windows 11 Enterprise ARM64 host / x64 target, `cargo fmt --check`, Clippy do workspace e `cargo test --workspace --all-targets` concluíram sem falhas registradas. Quatro suites reportaram 19, 14, 3 e 17 testes aprovados; as demais registraram 0 testes e sucesso. O job foi CANCELLED durante a compilação seguinte, antes da captura gráfica. Não houve smoke visual.
- Tentativa 2: Windows x64 concluiu `cargo fmt --check`, o smoke de toolchain (1/1), verificações arquiteturais e Clippy do workspace com `-D warnings`; `cargo test --workspace --all-targets` começou, mas foi CANCELLED antes de produzir resultado. O job não chegou ao teste Credential Manager. Windows 11 GUI também foi CANCELLED antes da captura. Ollama live SUCCESS.
- Tentativa 3: foi solicitado rerun isolado do job Windows x64. Na leitura mais recente, Windows x64 estava `in_progress` durante instalação da toolchain; Windows 11 GUI terminou CANCELLED e Ollama live terminou SUCCESS. A tentativa 3 não tinha resultado final.
- Estes jobs executaram em HEAD documental `88cc43f79cac970b6e51b71963788f87313c17eb`. Desde ele, os commits na branch M0007 modificam somente Markdown/evidências; código Rust permanece inalterado.
- Nenhum dos resultados executa a matriz de segurança R5. R5 continua OPEN; AC-M0007-02 e AC-M0007-03 permanecem NOT_VERIFIED. M0007 permanece IN_PROGRESS.



## 17. Encerramento da CI #255 — tentativa 3 (2027-01-01)

A tentativa 3 terminou CANCELLED. O job Windows x64 foi interrompido durante instalação da toolchain, antes do passo de validação; o job Windows 11 GUI foi cancelado durante o passo de build/teste e não capturou a janela. Ollama live concluiu SUCCESS com teste real. A evidência consolidada está em `07_STATE/EVIDENCE/M0007/M0007-R5-TECHNICAL-ASSESSMENT-2027-01-01.md`.

Não iniciar retries repetidos nesta retomada. Nenhuma das três tentativas cobre a matriz R5 (junction/reparse point, hard link e corrida TOCTOU). M0007 permanece IN_PROGRESS; R5 OPEN; AC-02 e AC-03 NOT_VERIFIED. Não fazer merge.



## 18. Avaliação adicional de filesystem — bcode_confined_fs — 2027-01-01

Foi inspecionada a API e a implementação Windows de `bcode_confined_fs 0.0.1-alpha.1`, do repositório BSteffaniak/bcode. A API oferece diretórios retidos por handle, operações relativas, identidade de arquivo e `Metadata::link_count()`; por isso é um candidato para prototipagem. O backend Windows, entretanto, usa `SHARE_ALL`, que inclui `FILE_SHARE_DELETE`, e a API pública não expõe modo de compartilhamento exclusivo. Sua classificação de reparse points também cobre explicitamente name-surrogate; tags adicionais exigem inspeção da flag `FILE_ATTRIBUTE_REPARSE_POINT` no handle real.

O pacote herda MPL-2.0 e é alpha. Não foi adicionado ao projeto. O uso de `FILE_SHARE_DELETE` e a falta de prova contra rename/remove concorrente impedem considerá-lo solução R5. A avaliação detalhada e a matriz de testes pendentes estão em `07_STATE/EVIDENCE/M0007/M0007-R5-TECHNICAL-ASSESSMENT-2027-01-01.md`.

**Resultado:** somente pesquisa estática; nenhum código/manifesto/lockfile alterado e nenhum teste R5 executado. M0007 segue IN_PROGRESS (4/6 PASS), R5 OPEN e AC-02/03 NOT_VERIFIED.
