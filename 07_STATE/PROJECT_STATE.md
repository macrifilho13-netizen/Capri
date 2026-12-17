# Estado persistente do projeto Capri

**Atualizado:** 2026-12-17  
**Fase:** P02 — configuração e ciclo de vida dos provedores.  
**Commit de integração do código M0006:** f1e99da59acdb3cb46e9afe0501bc54f61968aa8.  
**M0005:** DONE — 6/6 PASS, PR #9 integrada.  
**M0006:** DONE — 6/6 critérios PASS, PR #11 integrada.  
**M0007:** IN_PROGRESS — par inicial aprovado por DEC-013; 0/6 AC PASS, 6 NOT_VERIFIED.

## Estado técnico

| Área | Estado/evidência |
|---|---|
| Shell | Oito áreas em quatro grupos; testes de catálogo e smoke visual aprovados |
| Arquitetura | Fronteiras verificadas; GPUI somente em Desktop; unsafe_code proibido nas raízes de crate |
| M0007 provider gateway | Não implementado; contrato M0003 atualizado para catálogo e troca de modelos |
| Par provider/model inicial | Ollama local + Qwen3.5:2b aprovado por DEC-013; ainda não implementado/testado |
| Troca posterior de modelo | Requisito explícito: enumerar, validar, selecionar e ativar sem recompilação; ainda não implementado/testado |
| SecretStore | ADR-CAPRI-013 seleciona Windows Credential Manager Generic e CRED_PERSIST_LOCAL_MACHINE por DEC-014; implementação/testes pendentes |
| Configuração persistente | Ainda não implementada |
| Windows 10 22H2 | Não executado para M0007 |
| Windows 11 x64 nativo | Não comprovado para M0007 |

## Estado Git observado

- main no início da M0007: 0b805d71ac73e3bd6a1b22853a8bda08132be8f1.
- Branch: mission/M0007-provider-lifecycle.
- Working tree local do usuário: NOT_VERIFIED; não foi acessada nesta sessão.
- PR #12 é uma PR antiga de correção M0006, direcionada à branch M0006; não é base nem parte da M0007 e não foi alterada.

## Próxima execução M0007

- Implementar e validar o SecretStore com CRED_PERSIST_LOCAL_MACHINE explícito conforme ADR-CAPRI-013.
- Implementar o adapter Ollama genérico, sem hardcode do Qwen; model ID deve ser dado de perfil.
- Implementar descoberta de modelos disponíveis, validação e troca segura para novas requisições.
- Manter endpoints não aprovados deny-by-default, segredos fora de config/log/DB e capabilities não presumidas.
- Não promover critérios para PASS sem código, teste e evidência real correspondentes.
