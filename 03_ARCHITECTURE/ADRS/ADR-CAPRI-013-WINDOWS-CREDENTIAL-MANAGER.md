# ADR-CAPRI-013 — Windows Credential Manager para credenciais de provider

- Estado: APPROVED — SecretStore e política CREDENTIALW.Persist selecionados.
- Persistência aprovada: CRED_PERSIST_LOCAL_MACHINE (valor explícito; nunca usar default implícito de wrapper).
- Data: 2026-12-14; revisões: 2026-12-15 e 2026-12-17.
- Aprovadores: Engenharia Capri (SecretStore); usuário responsável pelo produto (Persist, DEC-014).
- Responsáveis/aprovador: Engenharia Capri.
- Missões relacionadas: M0003, M0004, M0007, M0017.

## Contexto e problema

Tokens e API keys não podem ficar em configuração comum, banco, logs, export ou prompts. A aplicação é desktop local e Windows é a plataforma aprovada.

## Drivers

NFR-002, SECURITY_RULES, menor privilégio, segregação de credenciais e revogação.

## Opções consideradas

### A — Secret em SQLite/config
Não aceitável: mistura segredo e dados comuns e aumenta exposição por cópia/export/diagnóstico.

### B — Windows Credential Manager Generic Credentials
Armazenamento por usuário do Windows, com API oficial para escrita/consulta/remoção.

### C — DPAPI custom vault
Oferece primitives de proteção, mas exigiria design adicional de armazenamento, rotação, formato e recovery de chave.

## Decisão

Adotar Windows Credential Manager Generic Credentials como SecretStore de referência para credenciais de provider na matriz Windows. Persistência comum guarda apenas SecretReference opaca, nunca o valor.

CredWriteW/CREDENTIALW documentam limite de CredentialBlob de 2.560 bytes. Secret acima desse limite ou falha de API resulta em erro explícito e fail-closed. É proibido fallback para plaintext, registry ou arquivo de configuração.

## Decisão aprovada — campo Persist

Em 2026-12-17, o responsável pelo produto aprovou explicitamente **CRED_PERSIST_LOCAL_MACHINE** (DEC-014).

Comportamento selecionado, conforme a documentação oficial Microsoft:
- A credencial fica disponível para sessões de logon subsequentes do mesmo usuário neste mesmo computador.
- Não fica disponível para sessões desse usuário em outros computadores.
- Não usar CRED_PERSIST_SESSION nem CRED_PERSIST_ENTERPRISE como substitutos automáticos.
- O adaptador deve definir explicitamente CredentialW.Persist = CRED_PERSIST_LOCAL_MACHINE em cada escrita; não depender de default de wrapper.
- Se a API ou política local não aceitar esse valor, a operação falha de forma explícita e fail-closed. Não reduzir silenciosamente para SESSION nem mudar para ENTERPRISE, e não persistir segredo em outro local.

**Validação obrigatória antes de considerar o SecretStore aceito:** testar create/read/update/delete; leitura na mesma sessão; após reinício do aplicativo; após logoff/login; após reinício do Windows; negar acesso a outro usuário; e comportamento em perfil ausente/resetado. Confirmar também o retorno de erro quando o armazenamento estiver indisponível ou a persistência selecionada não for suportada. Até esses testes, a decisão está APPROVED, mas sua implementação continua NOT_VERIFIED.

Fonte normativa: Microsoft Learn, estrutura CREDENTIALW, campo Persist: https://learn.microsoft.com/en-us/windows/win32/api/wincred/ns-wincred-credentialw.
## Consequências positivas

Usa armazenamento do sistema por usuário e evita implementar vault criptográfico próprio para a 1.0.

## Consequências negativas/trade-offs

Há limite de tamanho e dependência do perfil Windows. A política aprovada mantém a credencial entre logons do mesmo usuário no mesmo computador, mas não oferece roaming. O teste deve cobrir create/read/update/delete, ausência, acesso negado, revogação e persistência na matriz definida acima. Isso não é garantia contra malware executado no contexto do próprio usuário.

## Segurança/privacidade/compatibilidade

Não logar credential blob, identificadores sensíveis ou conteúdo do header Authorization. Segredo só é resolvido dentro do adapter necessário. A UI mostra apenas referência/estado mascarado.

## Plano de migração/rollback

M0004 auditou API/wrapper/compatibilidade; M0007 implementa cadastro/teste/rotação/revogação usando o valor Persist aprovado. Se CredMan não atender ao cenário validado, parar e abrir ADR/CR antes de alternativa.

## Evidências e fontes

- https://learn.microsoft.com/en-us/windows/win32/api/wincred/nf-wincred-credwritew
- https://learn.microsoft.com/en-us/windows/win32/api/wincred/ns-wincred-credentialw
- https://learn.microsoft.com/en-us/windows/win32/secauthn/credential-management
- 03_ARCHITECTURE/STORAGE_AND_MIGRATIONS.md
- 01_GOVERNANCE/SECURITY_RULES.md

## Revisão futura / gatilho

Rever se provider exigir segredo maior que 2.560 bytes, se a matriz incluir outro SO, se o requisito de backup/migração de credenciais mudar ou se novos requisitos exigirem persistência/roaming diferente.
