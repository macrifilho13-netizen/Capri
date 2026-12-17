# Contexto atual da Capri — M0007 em andamento

**Atualizado:** 2026-12-17 (America/Sao_Paulo)  
**Main observada no kickoff:** 0b805d71ac73e3bd6a1b22853a8bda08132be8f1.  
**Missão ativa:** M0007 — Configuração e ciclo de vida dos provedores.  
**Branch:** mission/M0007-provider-lifecycle.  
**M0006:** DONE — 6/6 AC PASS e integrada.  
**M0007:** IN_PROGRESS; 0/6 AC PASS; 6 NOT_VERIFIED.

## Decisão aprovada pelo usuário

- DEC-013, 2026-12-17: **Ollama local + Qwen3.5:2b** é o primeiro par provider/model a implementar e validar.
- O Qwen não é o único modelo permitido nem um identificador fixo no código. Capri deve enumerar modelos disponíveis, permitir selecionar/trocar o modelo ativo após validar o destino e manter o adapter independente do model ID.
- A troca é aplicada somente a novas requisições. Requisições em curso mantêm seu snapshot de provider/model/configuração. Se a validação ou ativação falhar, a seleção anterior permanece ativa.
- Não baixar/instalar modelos automaticamente. Não há aprovação para provider remoto, endpoint LAN/custom ou envio de conteúdo a cloud.
- Evidência da aprovação e escopo: 07_STATE/EVIDENCE/M0007/USER_DECISION_2026-12-17.md.

## Trabalho inicial executado

- Confirmado HEAD remoto da main e PRs abertas no kickoff; PR #15 Draft criada para M0007.
- M0005 e M0003 verificadas como dependências DONE; M0006 DONE.
- Lidos os documentos obrigatórios de governança, baseline, arquitetura, ADRs, roadmap, missão M0007, estado e evidências das dependências.
- Inspecionados os quatro manifests Cargo, o esqueleto das crates, Cargo.lock e contrato M0003.
- Pesquisa de Ollama/Qwen e Windows Credential Manager registrada em 07_STATE/EVIDENCE/M0007/PROVIDER_SELECTION_RESEARCH.md.

## Decisões ainda pendentes

1. DEC-014 resolveu ADR-CAPRI-013: CREDENTIALW.Persist = CRED_PERSIST_LOCAL_MACHINE. A implementação e os testes continuam pendentes; não aplicar default de biblioteca nem fallback para SESSION/ENTERPRISE.
2. A integração real de Ollama/Qwen, a descoberta/seleção de outros modelos e a integração SecretStore ainda precisam ser implementadas e validadas no ambiente Windows/runner.
3. Capabilities continuam desconhecidas até consulta/teste do modelo exato; não inferir tool calling, structured output, visão ou cancelamento pelo nome.

## Limites observados

- Working tree local do usuário: NOT_VERIFIED; esta sessão usou a integração GitHub/API e não inspecionou checkout local.
- PR #12, antiga correção M0006, permanece intocada e não é base da M0007.
- Nenhum código executável foi alterado nesta atualização documental; nenhuma credencial/segredo foi solicitado ou manipulado.
- M0007 permanece 0/6 AC PASS; decisão de produto não equivale a evidência funcional.

## Próximos passos

1. Implementar SecretStore com CRED_PERSIST_LOCAL_MACHINE explícito e executar a matriz de persistência/isolamento do ADR-CAPRI-013.
2. Revisar dependências Rust e implementar contratos/configuração tipada e adapter Ollama desacoplado do model ID.
3. Implementar catálogo/seleção/troca validada de modelos, com preservação do modelo ativo em falha e snapshot por requisição.
4. Criar testes de contrato, negativos, timeout/cancelamento e integração real opt-in; atualizar evidências por AC.
