# Evidência de decisão do usuário — CREDENTIALW.Persist / 2026-12-17

**Decisão:** DEC-014
**ADR:** ADR-CAPRI-013 — Windows Credential Manager
**Data:** 2026-12-17 (America/Sao_Paulo)

## Aprovação recebida

Após a apresentação da recomendação CRED_PERSIST_LOCAL_MACHINE e a explicação de que a credencial fica disponível em sessões futuras do mesmo usuário no mesmo computador, sem roaming para outras máquinas, o usuário respondeu:

> “Aprovo.”

## Decisão

Definir explicitamente CREDENTIALW.Persist = CRED_PERSIST_LOCAL_MACHINE para credenciais gravadas pela Capri no Windows Credential Manager Generic Credentials.

## Semântica e limites

- Persistir entre sessões de logon subsequentes do mesmo usuário no mesmo computador.
- Não tornar a credencial acessível a sessões do mesmo usuário em outros computadores.
- Não usar CRED_PERSIST_SESSION ou CRED_PERSIST_ENTERPRISE como fallback.
- Passar o valor explicitamente em cada gravação, sem depender de default de biblioteca/wrapper.
- Se a política/Windows não permitir essa persistência, falhar com erro acionável, sem reduzir persistência ou gravar segredo em outro local.

Fonte técnica: Microsoft Learn, CREDENTIALW: https://learn.microsoft.com/en-us/windows/win32/api/wincred/ns-wincred-credentialw.

## Validação ainda necessária

A decisão está APPROVED; o SecretStore não está validado ainda. Testar create/read/update/delete, mesma sessão, restart do aplicativo, logoff/login, restart do Windows, isolamento de outro usuário, perfil ausente/resetado e falhas de API/política. Não marcar AC-M0007-03 como PASS sem testes.
