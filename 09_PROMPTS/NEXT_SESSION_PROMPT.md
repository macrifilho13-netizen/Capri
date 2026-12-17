# PROMPT DE CONTINUIDADE — CAPRI / INÍCIO M0007

Repositório: https://github.com/macrifilho13-netizen/Capri  
Branch principal: `main`  
HEAD confirmado na conclusão da M0006: `f1e99da59acdb3cb46e9afe0501bc54f61968aa8`  
M0006: **DONE — 6/6 AC PASS**, PR #11 integrada; PR #10 encerrada sem merge.  
Próxima missão: **M0007 — Configuração e ciclo de vida dos provedores (READY)**.

## Regras iniciais

1. No começo da sessão, conferir a referência atual `main`, SHA do HEAD, PRs abertas e estado remoto. Não assumir que o SHA registrado continua atual se houve novos commits.
2. Confirmar working tree do ambiente de trabalho antes de editar; não afirmar que está limpa se o workspace local não estiver acessível. Preservar qualquer alteração existente.
3. Ler integralmente as entradas obrigatórias listadas em `05_MISSIONS/M0007_CONFIGURACAO_E_CICLO_DE_VIDA_DOS_PROVEDORES.md`, incluindo `AI_RULES.md`, `AGENTS.md`, governança, baseline de produto, `OPEN_PRODUCT_DECISIONS.md`, arquitetura/ADRs e estado.
4. Consultar especialmente `ADR-CAPRI-013-WINDOWS-CREDENTIAL-MANAGER.md` e decisões abertas relacionadas a provider/model, credenciais e persistência.
5. Criar branch exclusiva da M0007 somente após confirmar o estado Git e o procedimento de execução.

## Objetivo e escopo

Executar exclusivamente **M0007 — Configuração e ciclo de vida dos provedores**. Resultado esperado: provider gateway com cadastro, validação, conectividade, classificação de erros e gerenciamento seguro de credenciais.

Tarefas:
- definir conjunto explícito de providers/models da 1.0;
- implementar configuração tipada, validada antes de persistir;
- integrar secret storage aprovado;
- criar provider adapter/gateway e capacidades declaradas;
- classificar erros de autenticação, quota, rate limit, rede, timeout e endpoint;
- criar testes de contrato com fakes e integração real opt-in;
- expor status e ações de conectar/desconectar/remover sem revelar segredos.

## Critérios M0007

- AC-M0007-01: provider/model suportado enumerado e versionado.
- AC-M0007-02: configuração inválida não salva/ativa silenciosamente.
- AC-M0007-03: credencial ausente de logs, export e config em texto puro.
- AC-M0007-04: falhas comuns classificadas com mensagem acionável.
- AC-M0007-05: capabilities não presumidas nem inventadas.
- AC-M0007-06: testes de contrato cobrem sucesso, erro, timeout e cancelamento quando suportado.

Todos começam como NOT_VERIFIED; não antecipar PASS.

## Restrições

- Não presumir provider/model ou credenciais autorizadas. Resolver as decisões pendentes e registrar aprovação/decisão antes de implementar escolhas de produto.
- Não exibir, registrar, exportar ou persistir segredos em texto puro. Não usar fallback inseguro.
- Não alterar baseline, arquitetura, permissões ou dependências críticas sem decisão/CR aprovada.
- Não ampliar para conversas, ferramentas, Skills, agentes ou Computer Use.
- Não fazer merge/publicação/ação sensível sem autorização conforme HUMAN_APPROVALS.md.
- Para serviços/APIs mutáveis, consultar documentação oficial atual e testar a revisão realmente usada.
- Não simular integração real com sucesso fictício.

## Validação e encerramento

Trabalhar em passos pequenos; executar format/lint/testes antes de integração; validar fluxos positivos, negativos, limites, timeout e cancelamento; registrar comandos, resultados, ambiente, SHA e artefatos por AC. Atualizar relatório M0007, PROJECT_STATE, MISSION_BOARD, RISK_REGISTER, BACKLOG, DECISION_REGISTER e este prompt ao concluir.

M0006 está encerrada. Não reabrir essa missão nem alterar seus critérios. Iniciar exclusivamente M0007.
