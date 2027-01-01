# Armazenamento local e migrações — M0003

## Engine escolhida

SQLite é a engine local de referência da Capri 1.0, sem servidor separado, conforme ADR-CAPRI-012. M0004 selecionou `rusqlite = 0.44.0` com a feature `bundled`, que incorpora SQLite 3.55.0 via `libsqlite3-sys 0.41.0`; o workspace de produção deve manter o lockfile e verificar a versão compilada/runtime. A versão efetiva precisa ser >= 3.51.3 devido à correção do WAL-reset bug.

## Localização e estrutura

Resolver Known Folder LocalAppData do usuário por adapter Windows; não concatenar path hardcoded nem gravar em ProgramData, pasta do executável ou network share.

Estrutura lógica:
- diretório de dados Capri do usuário: banco SQLite;
- subdiretório de anexos: payloads com nomes opacos e metadados/hash no banco;
- subdiretório temporário: somente dados recriáveis e limpeza controlada;
- backups locais: somente snapshot consistente, sujeito à política de retenção aprovada.

Aplicar ACL privada ao perfil do usuário, canonicalizar diretórios e negar junction/symlink/path traversal fora do root controlado.

## SQLite e concorrência

- WAL somente em disco local no mesmo host; nunca em network filesystem.
- WAL permite leitores concorrentes com um writer; aplicação mantém um writer lógico serializado.
- Foreign keys habilitadas em cada conexão.
- Transações curtas; statement parametrizado; busy timeout limitado.
- O arquivo principal e o WAL devem ser tratados como um conjunto enquanto conexões estão abertas; usar API de backup ou shutdown/checkpoint verificado para snapshot consistente.
- Não desligar checkpoint automático sem workload e teste.
- M0004 selecionou a versão mínima e o wrapper; a integração no workspace de produção deve validar a versão compilada/runtime efetiva antes de considerar o requisito fechado.

## SecretStore

Credenciais de provider usam Windows Credential Manager, tipo Generic, por usuário, com `CREDENTIALW.Persist = CRED_PERSIST_LOCAL_MACHINE` explicitamente em cada gravação, conforme DEC-014/ADR-CAPRI-013. A persistência é limitada ao mesmo usuário e computador, sem roaming. Application guarda apenas SecretReference. CredentialBlob tem máximo documentado de 2.560 bytes; oversized secret é recusado com erro específico. Falha de armazenamento ou impossibilidade de aplicar o escopo aprovado resulta em erro e fail-closed; nunca reduzir silenciosamente para SESSION/ENTERPRISE nem usar fallback plaintext. Testes de logoff/login, reinício, isolamento e falha continuam necessários em M0007.

## Criptografia de dados de conversa

A baseline exige separação de segredos, storage local e minimização; não aprova automaticamente criptografia adicional da base inteira. Este baseline não afirma que conteúdo de conversa esteja cifrado pelo aplicativo. LocalAppData + ACL protege contra outros usuários sem acesso ao perfil, mas não protege contra o próprio usuário, administrador local, malware no processo ou acesso ao volume desbloqueado.

Exigência de criptografia de histórico/anexos em repouso, mecanismo de chave, recuperação após troca de dispositivo/perfil e efeitos em backup precisam de decisão do responsável de produto antes de escolher dependência ou design. Não improvisar criptografia própria. Ver ADR-CAPRI-016 PROPOSED.

## Schema e migrations

- Tabela versionada de migrations; sequência monotônica, checksum e registro aplicado.
- Migration pequena e transacional quando suportado.
- Backup verificado antes de migration destrutiva ou conversão de dados.
- Migration falhou: não iniciar app com schema parcial; rollback da transação ou restore de snapshot verificado.
- Não fazer downgrade automático. Rollback de versão só é aceito se schema permanecer compatível; caso contrário restaurar backup ou bloquear com instrução.
- Testar banco vazio, cada versão anterior suportada, migration interrompida, falta de espaço, bloqueio de arquivo, DB corrompido e restore.
- DB integrity check e foreign_key_check nos pontos definidos pela implementação.

## Attachments e exclusão

- Nome físico UUID aleatório; caminho nunca fornecido diretamente por modelo/tool.
- Validar tamanho, mime sniffing, hash, extensão apenas como metadata não confiável.
- Write atômico via arquivo temporário no mesmo volume, flush e rename.
- DB metadata e blob lifecycle reconciliados com job de órfãos; excluir attachment quando não houver owner válido segundo regra aprovada.
- Delete Conversation apaga relações e blobs associados, caches/índices derivados e identifica cópias de backup ainda existentes.
- Não afirmar remoção de backup sem política/retention implementada e verificada.

## Backup e retention

- Nenhum backup remoto ou sync automático.
- Snapshot local antes de migration arriscada é mecanismo de recuperação técnica, não política de backup recorrente.
- Backup/export solicitado pelo usuário deve ter preview, destino explícito e opção de excluir secrets.
- Periodicidade, retention temporal e armazenamento de backups de rotina são decisões de produto abertas; não criar rotina automática antes de aprovação.
- Restauração valida integridade/schema, explica overwrite e exige confirmação antes de substituir estado existente.

## Fontes oficiais

- https://www.sqlite.org/transactional.html
- https://www.sqlite.org/wal.html
- https://www.sqlite.org/changes.html
- https://learn.microsoft.com/en-us/windows/win32/api/wincred/ns-wincred-credentialw
