# Estado persistente do projeto Capri

**Atualizado:** 2027-01-01 (revisão da CI #222)  
**Fase:** P02 — configuração e ciclo de vida dos provedores.  
**Commit de integração do código M0006:** f1e99da59acdb3cb46e9afe0501bc54f61968aa8.  
**M0005:** DONE — 6/6 PASS, PR #9 integrada.  
**M0006:** DONE — 6/6 critérios PASS, PR #11 integrada.  
**M0007:** IN_PROGRESS — 4/6 AC PASS (01, 04, 05, 06); 2 NOT_VERIFIED (02, 03), após CI #222.

## Estado técnico

| Área | Estado/evidência |
|---|---|
| Shell | Oito áreas em quatro grupos; testes de catálogo e smoke visual aprovados |
| Arquitetura | Fronteiras verificadas; GPUI somente em Desktop; unsafe_code proibido nas raízes de crate |
| M0007 provider gateway | Backend parcial implementado na PR #15: catálogo/troca de modelos, adapter Ollama loopback e SecretStore Windows; UI/configuração persistente e validação live pendentes |
| Par provider/model inicial | Ollama local + Qwen3.5:2b aprovado por DEC-013; IDs são dados de perfil; probe live pendente após falha de bootstrap do script na run #196 |
| Troca posterior de modelo | Backend implementado: catálogo dinâmico, validação de disponibilidade/capabilities, troca atômica e snapshot imutável; UI não conectada e probe live pendente |
| SecretStore | Backend implementado com modificador Local explícito, confirmação de metadata, redaction e probes; novos logons/isolamento/Windows restart ainda sem prova |
| Configuração persistente | Ainda não implementada; permanece gap de AC-M0007-02 e entregável da missão |
| Windows 10 22H2 | Não executado para M0007 |
| Windows 11 x64 nativo | Não comprovado para M0007 |

## Estado Git observado

- main no início da M0007: 0b805d71ac73e3bd6a1b22853a8bda08132be8f1.
- Branch: mission/M0007-provider-lifecycle.
- Working tree local do usuário: NOT_VERIFIED; não foi acessada nesta sessão.
- PR #12 é uma PR antiga de correção M0006, direcionada à branch M0006; não é base nem parte da M0007 e não foi alterada.

## Próxima execução M0007

- Concluir a CI atualizada: Windows x64, Windows 11 GUI, Credential Manager entre tokens de logon e integração live Ollama (catálogo, metadata, troca e inferência).
- Corrigir falhas encontradas na CI e inspecionar individualmente logs, screenshots e artefatos.
- Implementar configuração tipada/persistente e conectar o serviço às ações de Providers na UI, sem aceitar endpoint remoto/custom não aprovado.
- Expandir a validação de credenciais para isolamento entre usuários e cenários de reinício/logoff/login do ADR-CAPRI-013.
- Manter endpoints não aprovados deny-by-default, segredos fora de config/log/export e capabilities não presumidas.
- Não promover critérios para PASS sem código, teste, artefato e evidência revisados no HEAD final.


## Atualização de estado — 2027-01-01

- PR #15 / M0007 HEAD `60afa4000f4c8c6853c9815bcb7792cc25d2241c`: GitHub Actions run #222, evento pull_request, SUCCESS, 3/3 jobs.
- Evidência detalhada: `07_STATE/EVIDENCE/M0007/CI-RUN-222-2026-12-17.md`.
- AC-M0007-01, 04, 05 e 06: PASS; AC-M0007-02 e 03: NOT_VERIFIED. Nenhum critério FAIL.
- M0007 continua IN_PROGRESS; a CI não substitui configuração tipada/persistente, integração da UI ou inspeção end-to-end de segredos.
- Credential Manager foi exercitado com valor dummy entre processos com novos tokens de logon do mesmo SID. Não há prova de isolamento entre usuários diferentes ou reboot completo.
- Nenhum teste foi executado localmente nesta revisão; resultados somente do runner GitHub Actions. Nenhuma missão futura foi iniciada.
