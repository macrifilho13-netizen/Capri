# Gates por fase

## G0 — Diagnóstico

Inventário do repositório, branch/commit, working tree, build/tests/CI, arquitetura encontrada, código reaproveitável, lacunas e riscos. Nenhum arquivo do produto modificado em M0001.

## G1 — Requisitos

Escopo Must/Should/Could, exclusões, casos de uso, critérios verificáveis, requisitos não funcionais, decisões pendentes e matriz de rastreabilidade. Aprovação humana de itens que mudem expectativa do produto.

## G2 — Arquitetura

Contexto, componentes, dependências, dados, fluxos, threat model, storage, provider/tool/skill/agent contracts, integração Windows, GPUI, decisões e plano de migração.

## G3 — Fundação

Ambiente de build limpo, versões fixadas, GPUI mínima com janela funcional, smoke test em alvo real e CI mínima. Não liberar por um único build em máquina não identificada.

## G4 — Núcleo

Shell, provider, conversa, histórico e cancelamento integrados; erros tratados; UI responsiva; testes de domínio e walkthrough.

## G5 — Extensibilidade

Tools e Skills não executam sem policy; agentes têm budgets; MCP/browser isolados; logs e revogação funcionam; testes negativos passam.

## G6 — Controle

Modo read-only não muta; ação exige aprovação; pós-condição verificada; painel mostra estado real; kill switch e logs protegidos.

## G7 — Release candidate

Threat review, auditorias, testes de integração/regressão, compatibilidade, recuperação e riscos residuais avaliados.

## G8 — Distribuição

Instalação, upgrade, rollback quando suportado, desinstalação, assinatura/hash e documentação validados.

## G9 — 1.0

Checklist fechado, release notes, known issues, matriz real de suporte e aprovação humana para publicar.

## G10 — Expansão operacional P07

- Providers locais e remotos utilizam o mesmo Tool Registry, Policy Engine e Effect Dispatcher; modelos remotos não possuem conexão direta ao computador.
- Egress, termos, finalidade de uso, regiões, quotas e preços dos providers são verificados na data da implementação; dados pessoais/sensíveis não são enviados a tiers que não os permitem.
- Tarefas sobrevivem a restart e troca de provider, com checkpoints locais e reconciliação de resultados UNKNOWN antes de retry.
- Acesso a arquivos/sistema exige grants por recurso e operação, respeita ACL Windows e resiste a traversal, reparse points e TOCTOU.
- A autonomia controlada só é liberada com Change Request aprovada; LOW_RISK fica dentro de grants/budgets, SENSITIVE/DESTRUCTIVE exigem approval, kill switch e audit passam em testes.
- Kaggle Notebooks (M0023), se aprovado, é executor remoto de jobs versionados, não endpoint de chat ou servidor permanente; quota, acelerador, termos e visibilidade são verificados dinamicamente.
- Upload de notebooks/inputs e download de outputs exigem grants/approval, manifest, hashes, validação dos artefatos e reconciliação de estado UNKNOWN.
- Nenhuma execução arbitrária de shell/scripts/código do modelo, bypass de quota, UAC ou controles de segurança.
