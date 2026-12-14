# Registro de riscos vivo

| ID | Risco | Prob. | Impacto | Mitigação | Dono | Estado |
|---|---|---|---|---|---|---|
| R-001 | Repositório/acesso desconhecido | Média | Alto | M0001 confirma URL, identidade, permissões e estado real | IA/usuário | OPEN |
| R-002 | Windows 10 22H2 sem suporte regular geral | Alta | Alto | Definir ESU/LTSC/Windows 11 e política de release; ver fonte oficial | Produto | OPEN |
| R-003 | GPUI pré-1.0 com breaking changes | Alta | Alto | Fixar revisão, isolamento de UI e testes de atualização | Arquitetura | OPEN |
| R-004 | Prompt injection através de provider/browser/Skill | Alta | Crítico | Separação instrução/dado, tool policy, threat tests | Segurança | OPEN |
| R-005 | Tool/agent executa side effect não autorizado | Média | Crítico | Deny-by-default, approval vinculada, backend recheck | Segurança | OPEN |
| R-006 | Exposição de credenciais/histórico | Média | Crítico | Secret storage, minimização, masking e auditoria | Segurança | OPEN |
| R-007 | Computer Use atua no alvo errado | Média | Crítico | Resolver target, preview, aprovação, pós-condição e kill switch | Computer Use | OPEN |
| R-008 | Storage/migração perde dados | Média | Alto | Transação, backup/restore e testes de crash | Dados | OPEN |
| R-009 | Dependência/licença/supply-chain incompatível | Média | Alto | Dependency review, lockfile, audit e SBOM | Engenharia | OPEN |
| R-010 | Distribuição/instalador não confiável ou bloqueado | Média | Alto | Provenance, hash/assinatura, instalação limpa e rollback | Release | OPEN |

## Avaliação

Probabilidade e impacto devem ser atualizados com evidências. Risco `OPEN` não impede toda implementação, mas riscos críticos devem ter gate/controle antes de expor capacidade afetada. Risco aceito requer responsável, prazo e gatilho de revisão.
