# PROMPT DE CONTINUIDADE — CAPRI / M0007 EM ANDAMENTO

Repositório: https://github.com/macrifilho13-netizen/Capri  
Main observada no kickoff: `0b805d71ac73e3bd6a1b22853a8bda08132be8f1`  
Branch ativa: `mission/M0007-provider-lifecycle`  
M0007: **IN_PROGRESS** — 0/6 AC PASS, todos NOT_VERIFIED.  
M0006: DONE, integrada.

## Regras obrigatórias

1. Confirmar o HEAD atual de main/branch, PRs abertas e working tree disponível (ou NOT_VERIFIED) antes de editar.
2. Ler AGENTS.md, AI_RULES.md, QUICK_REFERENCE.md e todo o conjunto de entradas obrigatório na missão M0007.
3. Executar uma missão por vez; trabalhar exclusivamente M0007.
4. Não pedir, receber ou expor segredo no chat. Credenciais só entram por fluxo seguro da aplicação.
5. Não declarar provider/model ou capability como suportado sem seleção, versão e teste.
6. Não fazer merge, publicação ou operação sensível sem a aprovação exigida.

## Estado conhecido

- Branch criada a partir da main SHA `0b805d71ac73e3bd6a1b22853a8bda08132be8f1`.
- M0003 e M0005 são DONE; M0006 está DONE e integrada.
- PR #12 foi observada OPEN no kickoff, mas pertence à correção da M0006 e não é a base da M0007.
- Working tree local do usuário: NOT_VERIFIED.
- Nenhum código executável foi alterado no kickoff.

## Decisões pendentes obrigatórias

- PD-M0002-01: escolha nominal do provider/model de entrada.
- ADR-CAPRI-013: `CREDENTIALW.Persist` segue OPEN.
- Pesquisa e recomendação estão em `07_STATE/EVIDENCE/M0007/PROVIDER_SELECTION_RESEARCH.md`: Ollama local + Qwen3.5:2b como opção inicial; `CRED_PERSIST_LOCAL_MACHINE` como proposta para segredos externos futuros. Nada disso foi aprovado ainda.

## Escopo/ACs M0007

- AC-M0007-01: provider/model enumerado e versionado.
- AC-M0007-02: configuração inválida não é salva/ativada.
- AC-M0007-03: segredo ausente de logs, export e config plaintext.
- AC-M0007-04: erros comuns classificados e acionáveis.
- AC-M0007-05: capabilities comprovadas por par/model/endpoint.
- AC-M0007-06: contratos cobrem sucesso, erro, timeout e cancelamento quando suportado.

## Primeiro passo

Obter aprovação do responsável para o par provider/model e para a política Credential Manager Persist. Em seguida, registrar DEC/ADR e iniciar implementação de tipos/ports no Application e adapters na Infrastructure, preservando quatro crates e UI sem I/O. Se a escolha não for aprovada, manter decisão OPEN e continuar apenas tarefas independentes e reversíveis.
