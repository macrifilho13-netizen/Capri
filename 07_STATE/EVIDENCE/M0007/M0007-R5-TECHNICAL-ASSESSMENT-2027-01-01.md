# Avaliação técnica do bloqueio M0007-R5

**Data:** 2027-01-01 (America/Sao_Paulo)  
**Branch inspecionada:** `mission/M0007-provider-lifecycle`  
**HEAD inspecionado:** `88cc43f79cac970b6e51b71963788f87313c17eb`  
**Código de produção inspecionado:** `6544d3ea5a9e6ba95ef853fca59f18a0fe9fc183`  
**Resultado:** investigação estática concluída; implementação e testes R5 não executados.  
**Estado do risco:** OPEN — AC-M0007-02/03 permanecem NOT_VERIFIED.

## 1. Escopo observado

A inspeção do `crates/capri-infrastructure/src/provider_configuration_file.rs` confirmou que o repositório atual ainda resolve e usa caminhos absolutos em operações de filesystem:

- `canonicalize` e `create_dir_all` para preparar diretórios;
- `symlink_metadata` seguido de `metadata`/abertura por caminho para validar e ler;
- `OpenOptions::create_new` para criar o temporário por caminho;
- `fs::rename` e `fs::remove_file` para substituir/remover por caminho.

A função `reject_reparse_or_non_file` rejeita symlink detectado por `file_type().is_symlink()` e objetos que não sejam arquivos regulares. A sequência não demonstra, no handle efetivamente usado, a rejeição de toda classe de reparse point, a identidade do objeto validado, nem a contagem de hard links. Há também uma janela entre a inspeção do caminho e a operação subsequente. Esta avaliação identifica uma lacuna de prova; não afirma que um exploit tenha sido executado.

## 2. Avaliação de cap-std 4.0.3

A documentação do `cap-std` descreve `Dir` como uma referência a diretório aberto e oferece operações relativas a esse diretório, incluindo abertura, remoção e rename. A documentação também registra uma condição relevante para Windows: o arquivo usado em `Dir::from_std_file` deve ser aberto sem `FILE_SHARE_DELETE` para evitar condições de corrida. A mesma documentação alerta que a remoção não é necessariamente atômica em relação a um rename concorrente do diretório.

Conclusão: `cap-std` é candidato para ancorar operações em um diretório aberto; **não é, isoladamente, prova suficiente para fechar M0007-R5**. A API consultada não estabelece, por si só, o controle de hard links exigido pelo comentário de revisão. É necessário demonstrar, por uma interface auditada, os atributos, identidade e número de links do objeto aberto e testar a semântica real no Windows.

A versão 4.0.3 é a versão mínima a considerar em eventual avaliação: o advisory GHSA-hp8f-xmx4-4qrg informa que versões até 4.0.2 tinham um problema de resolução de symlink corrigido em 4.0.3. Isso não equivale a uma aprovação automática da dependência.

## 3. Restrição do toolchain

A documentação estável consultada para `std::os::windows::fs::MetadataExt` marca `number_of_links`, `file_index` e `volume_serial_number` como APIs experimentais/nightly (`windows_by_handle`). O projeto fixa Rust estável 1.100.1 no workflow. Portanto, não se deve escrever a solução assumindo que esses métodos estejam disponíveis no toolchain fixado.

`OpenOptionsExt` oferece opções estáveis de Windows, inclusive `custom_flags` e `share_mode`, mas isso não substitui a obtenção/validação da identidade e contagem de links no handle.

## 4. Condições para uma correção aceitável

Antes de alterar o armazenamento:

1. Obter uma capability para o diretório raiz conhecido e percorrer os componentes fixos por operações relativas a handles; não voltar a compor caminhos absolutos após estabelecer a capability.
2. Abrir diretórios sem compartilhamento de delete quando exigido pela implementação Windows e documentar a semântica dos handles.
3. Abrir o arquivo final sem seguir reparse points e validar, no objeto aberto, tipo/atributos e identidade.
4. Rejeitar falha ou ausência de evidência sobre a contagem de links; aceitar somente o caso previsto pelo modelo de segurança. Não usar metadados obtidos de um caminho distinto do handle efetivamente usado.
5. Fazer save/delete relativos ao diretório ancorado e demonstrar que substituição concorrente do destino não redireciona a operação. Se a primitiva escolhida não garantir isso, redesenhar o protocolo de persistência em vez de enfraquecer o teste.
6. Não introduzir `unsafe` nas crates Capri. Qualquer wrapper seguro de terceiros que encapsule chamadas Windows deve passar por revisão de licença, manutenção, dependências, MSRV, API e comportamento; a adoção não é aprovada por esta nota.

## 5. Matriz de testes Windows obrigatória

A correção deve adicionar e executar testes que cubram:

- arquivo regular recém-criado e round-trip;
- arquivo final que seja symlink/reparse point;
- diretórios pai substituídos por junction/reparse point;
- hard link para o arquivo de configuração;
- destino trocado por rename/remove concorrente entre preparação e uso;
- diretório pai renomeado/removido enquanto a operação está em curso;
- colisão do nome temporário e arquivo temporário preexistente;
- load/save/delete com comportamento fail-closed em cada condição não suportada.

Os testes devem afirmar que nenhuma leitura, gravação ou remoção escapa do diretório autorizado e que uma falha não sobrescreve uma configuração válida anterior.

## 6. Decisão desta avaliação

- Não adicionar `cap-std` ou outra dependência nesta etapa.
- Não implementar um fallback baseado em inspeção por caminho.
- Não usar API nightly nem introduzir código `unsafe` nas crates Capri.
- Manter M0007-R5 OPEN e AC-M0007-02/03 NOT_VERIFIED até a solução e a matriz Windows serem executadas e inspecionadas.

## 7. Validação realmente executada

- Inspeção estática da fonte da implementação na branch indicada.
- Consulta à documentação de `cap-std 4.0.3`, Rust `MetadataExt`/`OpenOptionsExt` e advisory GHSA-hp8f-xmx4-4qrg.
- **Não executado:** `cargo fmt`, `cargo clippy`, `cargo test`, build local, teste Windows de reparse point/junction, teste de hard link ou teste de corrida TOCTOU.
- CI #255 no HEAD documental `88cc43f`: na última consulta, o job Ollama live terminou SUCCESS; os jobs Windows x64 e Windows 11 GUI permaneciam IN_PROGRESS. Esse run não exercita nem fecha M0007-R5.

## Referências técnicas

- cap-std 4.0.3 — `Dir`: https://docs.rs/cap-std/4.0.3/cap_std/fs/struct.Dir.html
- cap-std 4.0.3 — `OpenOptions`: https://docs.rs/cap-std/4.0.3/cap_std/fs/struct.OpenOptions.html
- Rust — `MetadataExt` Windows: https://doc.rust-lang.org/std/os/windows/fs/trait.MetadataExt.html
- Rust — `OpenOptionsExt` Windows: https://doc.rust-lang.org/std/os/windows/fs/trait.OpenOptionsExt.html
- Advisory GHSA-hp8f-xmx4-4qrg: https://github.com/bytecodealliance/cap-std/security/advisories/GHSA-hp8f-xmx4-4qrg


## 8. Candidato adicional avaliado — arcforge-platform-fs 0.1.0

Foi inspecionada a crate pública `arcforge-platform-fs 0.1.0` (MIT; MSRV declarado Rust 1.100.1), cujo código Windows implementa operações relativas a handles de arquivo/diretório. A API pública inclui identidade de arquivo por handle (`FileIdentity`), detecção de reparse point via `FILE_ATTRIBUTE_TAG_INFO` (`opened_link`), abertura sem seguir o reparse point final (`FILE_FLAG_OPEN_REPARSE_POINT`) e rename relativo ao handle do diretório (`replace_open_file`), encapsulando chamadas nativas em módulo Windows privado com `#[allow(unsafe_code)]`.

**Limitação para M0007-R5:** a inspeção do módulo Windows `filesystem.rs` não encontrou verificação nem exposição de `NumberOfLinks/nNumberOfLinks`. A identidade de arquivo ajuda a confirmar o objeto, mas não substitui a prova de que o objeto não possui hard links adicionais. Também não foi demonstrado que a abertura inicial do diretório de configuração realize toda a caminhada de componentes a partir de uma raiz confiável sob handles fixos; `open_directory_security(path)` recebe um caminho e apenas abre o objeto final sem seguir reparse point.

**Decisão:** não adotar `arcforge-platform-fs` como solução completa nem como dependência nesta etapa. É recém-publicada (0.1.0), tem uma grande superfície nativa para este uso estreito e não fecha hard links por evidência. Poderá servir como referência de implementação para uma futura revisão independente, com auditoria de licença, API, dependências, chamadas unsafe encapsuladas, limites de confiança e testes específicos. O requisito Capri de não introduzir `unsafe` nas próprias crates permanece.

Referências públicas: https://crates.io/crates/arcforge-platform-fs/0.1.0 ; https://github.com/stokaro/arcforge/blob/main/crates/platform-fs/src/windows/filesystem.rs .

## 9. Resultados detalhados da CI #255 — tentativas 1 e 2

O workflow executado no HEAD 88cc43f79cac970b6e51b71963788f87313c17eb recebeu duas tentativas. A branch atual contém apenas alterações documentais desde esse SHA; nenhum código Rust foi alterado nos commits de continuação.

### Tentativa 1 — job Windows 11 Enterprise GUI (host ARM64, alvo x64)

O log do job 164717481956 mostra que cargo +1.100.1 fmt --all -- --check, cargo +1.100.1 clippy --workspace --all-targets --locked --target x86_64-pc-windows-msvc -- -D warnings e cargo +1.100.1 test --workspace --all-targets --locked --target x86_64-pc-windows-msvc avançaram sem erros. As suites registraram:

- capri-application: 19 testes aprovados;
- capri-desktop: 14 testes aprovados;
- crate(s) domain/provider: 3 testes aprovados;
- capri-infrastructure: 17 testes aprovados.

As suites sem testes também retornaram ok (0 testes). Não houve teste falho nos resultados registrados. O job foi posteriormente CANCELLED durante a compilação seguinte; a etapa de captura GUI não ocorreu. Portanto, os resultados de format/lint/testes são úteis para os comandos concluídos, mas não constituem sucesso do job completo nem evidência de smoke visual.

### Tentativa 2 — job Windows x64 MSVC / Rust 1.100.1

O log do job 164720210680 mostra:

- cargo fmt --all -- --check: concluído sem erro;
- Clippy do crate smoke e teste (1/1): PASS;
- build e execução do smoke de toolchain: PASS;
- verificações da direção de dependências e da arquitetura: PASS, incluindo a asserção de que todos os crates Capri proíbem unsafe_code;
- cargo clippy --workspace --all-targets --locked --target x86_64-pc-windows-msvc -- -D warnings: concluiu (Finished dev profile) sem erro;
- cargo test --workspace --all-targets --locked --target x86_64-pc-windows-msvc: começou, mas o processo foi CANCELLED cerca de 1,7 s depois, antes de emitir resultados de testes.

O job não chegou ao passo de Credential Manager fresh-logon; não há resultado dessa etapa nesta tentativa.

### Tentativa 2 — job Windows 11 GUI

O job terminou CANCELLED durante o passo de build/teste; captura da janela foi SKIPPED e nenhum screenshot gráfico foi publicado.

### Ollama live

O job Ollama live terminou SUCCESS nas duas tentativas. O log confirma dois modelos em /api/tags, capabilities via /api/show, troca Qwen3.5:2b para Qwen3.5:0.8b com snapshot em voo preservado e inferência real via /api/chat. Artefato disponível: capri-ollama-live-53191412108, ID 18422896636, SHA-256 ae2e904a0c788fe17c26f24ab6bacb1a333f16c3b84522dd8ac6e3014af9891a.

### Tentativa 3

Após a tentativa 2 ser concluída CANCELLED, foi solicitada reexecução isolada do job Windows x64. A API aceitou a solicitação (success: true); na primeira leitura subsequente, a tentativa 3 estava pending, sem jobs publicados. Resultado ainda não verificado.

**Limites:** nenhuma dessas tentativas executou testes específicos para junctions/reparse points, hard links ou TOCTOU. M0007-R5 permanece OPEN; AC-02 e AC-03 permanecem NOT_VERIFIED. Não houve teste local nesta sessão.



## 10. Resultado final da CI #255 — tentativa 3

- Job Windows x64 MSVC / Rust 1.100.1 (ID 164721806918): CANCELLED durante a etapa de instalação do toolchain; etapa de validação do workspace foi SKIPPED. Nenhum build, teste completo ou Credential Manager foi executado nesta tentativa.
- Job Windows 11 Enterprise GUI (ID 164721808403): CANCELLED durante o passo de build/teste; captura da janela SKIPPED.
- Job Ollama live / Qwen3.5 (ID 164721808967): SUCCESS, incluindo build do probe, catálogo, metadados/capabilities, model switch com snapshot imutável, inferência real e upload do artefato.
- Resultado geral da tentativa 3: workflow CANCELLED. Não foram iniciados novos retries automáticos depois desta tentativa.

**Síntese:** os testes de workspace que terminaram na tentativa 1 permanecem PASS para as suites executadas (19, 14, 3 e 17 testes; nenhuma falha reportada). A tentativa 2 também concluiu Clippy completo do workspace e verificações arquiteturais, mas não concluiu o teste completo do workspace. A tentativa 3 não avançou para validações de código no job Windows x64. Nenhuma tentativa executou a matriz R5.



## 11. Candidato adicional avaliado — bcode_confined_fs 0.0.1-alpha.1 (2027-01-01)

**Upstream:** `BSteffaniak/bcode`, `packages/confined-fs`.  
**Versão do workspace:** `0.0.1-alpha.1`.  
**Licença declarada pelo workspace:** MPL-2.0. O manifesto do pacote herda `license` e `version` do workspace; a revisão de licença e obrigações de distribuição ainda seria necessária antes de qualquer adoção.  
**Decisão:** candidato de pesquisa; não adotado e não adicionado ao Cargo.toml/Cargo.lock.

### Superfície que ajuda

- `Dir::open_strict` caminha os componentes do diretório por handles e recusa links name-surrogate; `Dir::open_dir` e `Dir::open_file` trabalham relativamente ao handle retido.
- `Dir::metadata`, `metadata_at` e `File` aberto expõem identidade do objeto; `Metadata::link_count()` retorna a contagem de hard links obtida no handle.
- A API oferece `rename`, `remove_file`, `hard_link` e `as_file()`; o código Windows consulta `FILE_ID_INFO` e `BY_HANDLE_FILE_INFORMATION`.
- O código de sistema Windows usa `windows-sys`/WDK e encapsula chamadas `unsafe` dentro da dependência. Uma integração pela API pública não exigiria introduzir `unsafe` nas crates Capri, mas exige auditoria do código nativo e da cadeia transitiva.
- A crate retorna `std::fs::File` para arquivos e diretórios. A API estável `std::os::windows::fs::MetadataExt::file_attributes()` permite consultar atributos no handle; a flag `FILE_ATTRIBUTE_REPARSE_POINT` é distinta da classificação limitada a name-surrogate usada em `EntryKind::Symlink`. Isso é uma possível defesa complementar, não uma prova feita nesta sessão.

### Lacunas que impedem adoção para M0007-R5

1. O backend Windows define `SHARE_ALL = FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE` e usa esse modo nas aberturas `NtCreateFile`/CreateFileW. A API pública `OpenOptions` não oferece `share_mode`. Portanto, a abertura de handles não demonstra exclusão de rename/delete concorrente; o modo atual permite compartilhamento de delete.
2. A documentação da própria crate diz que, no Windows, somente reparse points name-surrogate (symlinks, junctions e mount points) são classificados como links; os demais tags são tratados como arquivos/diretórios comuns. A consulta de `file_attributes()` ao objeto efetivamente aberto precisa ser integrada e provada em todos os pontos da caminhada, inclusive no diretório raiz e no arquivo final. Não basta verificar apenas `EntryKind`.
3. Os testes upstream inspecionados incluem junction de diretório e contagem/identidade de hard links, mas não constituem a matriz Capri de todos os reparse tags e rename/remove adversarial concorrente. O teste de substituição com leitor aberto, junto do `SHARE_ALL`, demonstra que compartilhamento de delete é permitido; não demonstra proteção contra race.
4. A identidade e a contagem de links no objeto aberto não resolvem, isoladamente, uma troca concorrente do nome de destino na publicação/substituição. É necessário definir uma primitiva de commit atômico cujo alvo não possa ser substituído entre validação e uso, ou um mecanismo de exclusão verificável.
5. O pacote é alpha e herda licença MPL-2.0. A política `01_GOVERNANCE/DEPENDENCY_AND_LICENSE_POLICY.md` exige avaliação da licença, versão, dependências, manutenção, advisories, superfície nativa e justificativa antes da introdução. A adoção não está autorizada por esta avaliação.

### Matriz de prova ainda exigida

- Arquivo normal e cada operação load/save/delete ancorada a handles.
- Rejeição de todos os objetos com `FILE_ATTRIBUTE_REPARSE_POINT`, além de symlink, junction e mount point específicos.
- Contagem de hard links igual ao valor permitido, identidade consistente entre o handle aberto e a operação que o usa.
- Corrida concorrente de rename/remove do diretório pai, arquivo final e destino de substituição.
- Tentativas de hard link durante a operação e teste de share modes/ACL em Windows.
- Falha fechada sem alterar a configuração válida anterior; fixture e limpeza determinísticos.

### Resultado desta sessão

- Inspeção estática de manifestos, API pública e backend Windows do upstream.
- Identificada a licença MPL-2.0 herdada do workspace, versão alpha e uso de `SHARE_ALL`.
- Nenhum pacote foi adicionado; nenhum arquivo Rust, Cargo.toml ou Cargo.lock de Capri foi modificado.
- Não foram executados cargo fmt, Clippy, build, testes locais ou testes Windows R5 nesta sessão.
- M0007-R5 continua OPEN; AC-M0007-02 e AC-M0007-03 permanecem NOT_VERIFIED.

Referências upstream: [manifest do pacote](https://github.com/BSteffaniak/bcode/blob/master/packages/confined-fs/Cargo.toml), [API pública](https://github.com/BSteffaniak/bcode/blob/master/packages/confined-fs/src/lib.rs), [backend Windows](https://github.com/BSteffaniak/bcode/blob/master/packages/confined-fs/src/windows.rs).
