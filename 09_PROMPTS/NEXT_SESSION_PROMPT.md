# PROMPT DE CONTINUIDADE — CAPRI / M0007 EM ANDAMENTO

Repositório: https://github.com/macrifilho13-netizen/Capri  
Branch ativa: mission/M0007-provider-lifecycle  
PR da missão: #15 (Draft; não mesclar sem autorização e sem DoD).  
M0007: **IN_PROGRESS** — 0/6 AC PASS, todos NOT_VERIFIED.  
M0006: DONE, integrada.

## Decisões aprovadas e pendências

- DEC-013 aprovou **Ollama local + Qwen3.5:2b como primeiro par provider/model**.
- Essa aprovação não fixa o Qwen como modelo único. A Capri deve enumerar modelos disponíveis no provider e permitir trocar o modelo ativo sem recompilar nem hardcode de ID.
- Validar destino e capabilities antes de ativar; em caso de falha, preservar modelo anterior. A troca vale para novas requisições; requisições em curso preservam snapshot original.
- Não baixar/instalar modelos implicitamente. Não há aprovação para providers remotos, endpoint LAN/custom ou egress cloud.
- ADR-CAPRI-013 / DEC-014: CRED_PERSIST_LOCAL_MACHINE está aprovado; passar o valor explicitamente, sem default/fallback. Implementação e testes de persistência continuam pendentes.

## Regras obrigatórias

1. Confirmar HEAD atual de main/branch, PRs abertas e working tree disponível (ou NOT_VERIFIED) antes de editar.
2. Ler AGENTS.md, AI_RULES.md, QUICK_REFERENCE.md e todas as entradas obrigatórias na missão M0007.
3. Executar exclusivamente M0007; não iniciar M0008.
4. Não pedir, receber ou expor segredo no chat. Credenciais só entram por fluxo seguro da aplicação.
5. Não declarar provider/model ou capability como suportado sem versão, descoberta e testes.
6. Não fazer merge, publicação ou operação sensível sem a aprovação exigida.

## Escopo/ACs M0007

- AC-M0007-01: par inicial enumerado/versionado; adapter não é fixo a um modelo; troca validada para novas requisições sem redirecionar as em curso.
- AC-M0007-02: config inválida não é salva/ativada; troca inválida mantém seleção anterior.
- AC-M0007-03: segredo ausente de logs, export e config plaintext.
- AC-M0007-04: erros comuns classificados e acionáveis.
- AC-M0007-05: capabilities comprovadas por par/model/endpoint.
- AC-M0007-06: contratos cobrem sucesso, erro, timeout e cancelamento quando suportado.

## Próximos passos

1. Implementar SecretStore e aplicar CRED_PERSIST_LOCAL_MACHINE em toda gravação, com testes de persistência e isolamento.
2. Revisar dependências Rust, licenças e APIs; não usar wrapper/default sem passar explicitamente CRED_PERSIST_LOCAL_MACHINE.
3. Definir DTOs/ports no Application e adapter Ollama na Infrastructure, mantendo direção de dependências e UI sem I/O.
4. Implementar listagem de modelos disponíveis, configuração de perfil, seleção e troca com ativação atômica e snapshot por request.
5. Criar testes fake/contratuais, negativos, timeout/cancelamento e integração real opt-in.
6. Atualizar evidência por AC, relatório, estado, riscos, board, decisões e handoff.

Nenhum AC passa apenas por decisão/documentação. Manter todos NOT_VERIFIED até evidência de implementação e validação.
