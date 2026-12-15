# Registro de riscos vivo — M0005 em andamento

| ID | Risco | Prob. | Impacto | Mitigação | Dono | Estado |
|---|---|---|---|---|---|---|
| R-001 | Working tree local não observável pela API GitHub | Alta | Alto | Manter NOT_VERIFIED; não tocar na máquina local sem baseline explícita | Engenharia/usuário | OPEN |
| R-002 | Windows 10 22H2 sem suporte regular geral para edições abrangidas | Alta | Alto | Documentar ESU/LTSC e política de release | Produto | OPEN |
| R-003 | GPUI pré-1.0 com breaking changes | Alta | Alto | Pins exatos, lockfile, CI e testes por SO | Arquitetura | OPEN |
| R-004 | Prompt injection via provider/browser/Skill | Alta | Crítico | Separação instrução/dado, tool policy e testes de ameaça | Segurança | OPEN |
| R-005 | Side effect não autorizado | Média | Crítico | Deny-by-default, aprovação vinculada e revalidação backend | Segurança | OPEN |
| R-006 | Exposição de credenciais/histórico | Média | Crítico | Secret storage, minimização, masking e auditoria | Segurança | OPEN |
| R-007 | Computer Use atua no alvo errado | Média | Crítico | Resolver target, preview, aprovação e pós-condição | Computer Use | OPEN |
| R-008 | Storage/migração perde dados | Média | Alto | Transação, backup/restore e testes de crash | Dados | OPEN |
| R-009 | Dependência/licença/supply chain incompatível | Média | Alto | Dependency review, lockfile, audit e SBOM | Engenharia | OPEN |
| R-010 | Distribuição não confiável ou bloqueada | Média | Alto | Provenance, hash/assinatura, instalação limpa e rollback | Release | OPEN |
| M0003-R1 | GPUI pré-1.0/par de crates pode mudar | Alta | Alto | Par 0.3.0 fixado; validar build e runtime Windows | Arquitetura | OPEN |
| M0003-R3 | Criptografia adicional, retenção e backup não decididos | Média | Alto | ADR-CAPRI-016 PROPOSED; aguardar decisão de produto | Produto | OPEN |
| M0003-R4 | CREDENTIALW.Persist sem decisão | Média | Médio | Resolver antes de aceitar adapter SecretStore | Windows/Provider | OPEN |
| M0005-R1 | Janela ainda não observada visualmente em Win10/Win11 desktop | Média | Alto | Executar `docs/M0005_WINDOWS_SMOKE.md` em cada ambiente e registrar build/resultado | Engenharia | OPEN |
| M0005-R2 | GPUI 0.3.0 pré-1.0 pode divergir de toolchain/runtime | Média | Alto | Pins 0.3.0, Cargo.lock versionado e CI --locked aprovado; acompanhar atualizações | Engenharia | MITIGATED |
| M0005-R3 | CI Server 2022 não equivale a desktop Windows | Média | Alto | Manter AC-01 NOT_VERIFIED até observação visual desktop | Engenharia | OPEN |
| M0005-R4 | Evidência incompleta | Média | Alto | AC-02/03/05/06 com evidência; falta AC-01 desktop | Engenharia | OPEN |

Riscos herdados de M0001–M0004 permanecem registrados no histórico e nas evidências de suas missões. M0004 foi concluída com PR #8 mesclada. M0005 continua aberta apenas pelo gate de observação visual desktop e revisão final.
