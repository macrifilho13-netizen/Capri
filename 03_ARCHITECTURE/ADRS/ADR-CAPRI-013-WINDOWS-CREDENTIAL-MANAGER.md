# ADR-CAPRI-013 — Windows Credential Manager para credenciais de provider

- Estado: APPROVED — decisão técnica de integração de segredo no âmbito de M0003.
- Data: 2026-12-14.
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

## Consequências positivas

Usa armazenamento do sistema por usuário e evita implementar vault criptográfico próprio para a 1.0.

## Consequências negativas/trade-offs

Há limite de tamanho, comportamento depende da sessão/perfil Windows e teste deve cobrir create/read/update/delete, ausência, acesso negado e revogação. Não é garantia contra malware no contexto do próprio usuário.

## Segurança/privacidade/compatibilidade

Não logar credential blob, identificadores sensíveis ou conteúdo do header Authorization. Segredo só é resolvido dentro do adapter necessário. A UI mostra apenas referência/estado mascarado.

## Plano de migração/rollback

M0004 audita API, wrapper Windows e compatibilidade; M0007 implementa cadastro/teste/rotação/revogação. Se CredMan não atender ao cenário validado, parar e abrir ADR/CR antes de alternativa.

## Evidências e fontes

- https://learn.microsoft.com/en-us/windows/win32/api/wincred/nf-wincred-credwritew
- https://learn.microsoft.com/en-us/windows/win32/api/wincred/ns-wincred-credentialw
- 03_ARCHITECTURE/STORAGE_AND_MIGRATIONS.md
- 01_GOVERNANCE/SECURITY_RULES.md

## Revisão futura / gatilho

Rever se provider exigir segredo maior que 2.560 bytes, se a matriz incluir outro SO ou se o requisito de backup/migração de credenciais mudar.
