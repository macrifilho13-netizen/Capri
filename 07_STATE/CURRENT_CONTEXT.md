# Contexto atual da Capri — M0007 em andamento

**Atualizado:** 2026-12-17 (America/Sao_Paulo)  
**Main observada no kickoff:** `0b805d71ac73e3bd6a1b22853a8bda08132be8f1`.  
**Missão ativa:** M0007 — Configuração e ciclo de vida dos provedores.  
**Branch:** `mission/M0007-provider-lifecycle`, criada diretamente da main observada.  
**M0006:** DONE — 6/6 AC PASS e integrada.  
**M0007:** IN_PROGRESS; 0/6 AC PASS; 6 NOT_VERIFIED.

## Trabalho inicial executado

- Confirmado HEAD remoto da main e PRs abertas.
- M0005 e M0003 verificadas como dependências DONE no board e evidências.
- Lidos AGENTS, AI_RULES, governança, baseline de produto, decisões abertas, arquitetura, ADRs, roadmap, missão M0007, estado e evidências das dependências.
- Inspecionados os quatro manifests Cargo, o esqueleto das crates, Cargo.lock e contratos M0003.
- Pesquisa inicial do provider local Ollama/Qwen3.5:2b e do Windows Credential Manager registrada em `07_STATE/EVIDENCE/M0007/PROVIDER_SELECTION_RESEARCH.md`.

## Decisões não resolvidas

1. PD-M0002-01: provider/model nominal e endpoint inicial da Capri 1.0 ainda precisam de aprovação do responsável de produto.
2. ADR-CAPRI-013: `CREDENTIALW.Persist` continua OPEN. Não aplicar default de biblioteca (alguns wrappers usam ENTERPRISE por padrão); a decisão deve ser explícita.
3. A integração real do provider local ainda precisará ser verificada no ambiente Windows do usuário ou em runner com servidor/modelo disponível; CI fake não substitui a prova de integração real.

## Limites observados

- Working tree local do usuário: NOT_VERIFIED (integração GitHub/API usada; workspace local não acessível).
- PR #12: antiga correção M0006 ainda OPEN, base aponta para branch M0006; preservada e não usada.
- Nenhum código executável foi alterado até o kickoff; nenhuma credencial/segredo foi solicitado ou manipulado.

## Próximo passo

Obter decisão do responsável sobre provider/model inicial e `CREDENTIALW.Persist`; depois fixar a matriz nominal, dependências e contrato de segredo sem expor credenciais.
