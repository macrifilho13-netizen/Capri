# Estado persistente do projeto Capri

**Atualizado:** 2026-12-17  
**Fase:** P02 — configuração e ciclo de vida dos provedores.  
**Commit de integração do código M0006:** `f1e99da59acdb3cb46e9afe0501bc54f61968aa8`.  
**M0005:** DONE — 6/6 PASS, PR #9 integrada.  
**M0006:** DONE — 6/6 critérios PASS, PR #11 integrada.  
**M0007:** IN_PROGRESS — branch `mission/M0007-provider-lifecycle`, kickoff e pesquisa de decisões concluídos; 0/6 AC PASS ainda.

## Estado técnico

| Área | Estado/evidência |
|---|---|
| Shell | Oito áreas em quatro grupos; testes de catálogo e smoke visual aprovados |
| Arquitetura | Fronteiras verificadas; GPUI somente em Desktop; unsafe_code proibido nas raízes de crate |
| M0007 provider gateway | Não implementado ainda; contratos de referência M0003 disponíveis |
| SecretStore | ADR-CAPRI-013 aprovado para Windows Credential Manager Generic; `CREDENTIALW.Persist` segue OPEN |
| Provider/model da 1.0 | PD-M0002-01 OPEN; proposta local Ollama/Qwen3.5:2b registrada para decisão |
| Configuração persistente | Ainda não implementada |
| Windows 10 22H2 | Não executado para M0007 |
| Windows 11 x64 nativo | Não comprovado para M0007 |

## Estado Git observado

- `main` no início da M0007: `0b805d71ac73e3bd6a1b22853a8bda08132be8f1`.
- Branch criada diretamente do SHA acima: `mission/M0007-provider-lifecycle`.
- Working tree local do usuário: NOT_VERIFIED; não foi acessada nesta sessão.
- PR #12 é uma PR antiga de correção M0006, ainda aberta e direcionada à branch M0006; não é base nem parte da M0007. Não foi alterada.

## Próxima execução M0007

Ler/reconciliar pesquisa inicial em `07_STATE/EVIDENCE/M0007/PROVIDER_SELECTION_RESEARCH.md`. Obter aprovação de:
1. provider/model nominal da primeira integração;
2. valor `CREDENTIALW.Persist` a aplicar ao Credential Manager.

Só então fixar dependências e implementar adapters; manter endpoints customizados deny-by-default, segredos fora de config/log/DB e capabilities não presumidas.
