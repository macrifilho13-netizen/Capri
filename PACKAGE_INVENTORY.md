# Inventário do pacote Capri AI Playbook 2.3.0

**Data da contagem:** 2027-01-01  
**Ref inspecionada:** `docs/operational-capabilities-mission-refresh` (branch do PR #16), após a inclusão dos documentos M0023 e da arquitetura Kaggle.

- Arquivos versionados: **212**.
- Arquivos Markdown: **190**.
- Outros arquivos: **22** (manifests, código Rust, workflows, configurações e arquivos de build).
- Documentos de missão: **23** — 19 missões da baseline Capri 1.0 e 4 propostas de expansão pós-1.0 (M0020–M0023).
- Evidências Markdown em `07_STATE/EVIDENCE/`: **37**.
- Handoffs Markdown em `07_STATE/HANDOFFS/`: **12**.

## Natureza

Este repositório contém um playbook documental e também artefatos de implementação do produto Capri. O playbook não é um gerenciador executável: não possui CLI, banco de dados ou automação própria para administrar missões.

## Limites de interpretação

- A existência de uma missão, especificação ou evidência documental não prova funcionalidade implementada.
- O número de arquivos/commits não é medida de progresso.
- M0020–M0023 são propostas P07 pós-1.0; não alteram a baseline aprovada nem autorizam execução automática. M0023 especifica Kaggle Notebooks como executor de jobs, sem autorizar upload/egress.
- Os números acima são uma fotografia da ref indicada; regenerar este inventário quando arquivos forem adicionados/removidos.
