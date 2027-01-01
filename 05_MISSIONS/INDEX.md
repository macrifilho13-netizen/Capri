# Índice mestre de missões Capri 1.0

## Aviso de reconciliação de estado — 2027-01-01

O quadro abaixo não deve ser tratado como fotografia completa do estado atual. A main remota observada nesta auditoria permanece no commit 0b805d71ac73e3bd6a1b22853a8bda08132be8f1 (2026-12-17). A branch mission/M0007-provider-lifecycle e a PR #15 indicam M0007 IN_PROGRESS. O HEAD documental atual é `eaf3fb73d345f1750a8847555c0e816acf296237`; o código Rust permanece no SHA `6544d3ea5a9e6ba95ef853fca59f18a0fe9fc183`. run #222 (SHA antigo) passou com 4/6 AC PASS; #239/#240 foram CANCELLED; #241/#242 foram interrompidos por rustfmt; #243 falhou por Clippy no HEAD `f0c31c1`; #244 terminou CANCELLED; #245 no SHA 6544d3e permanece IN_PROGRESS no job Windows x64; #246/#247 foram CANCELLED; #248 no SHA 856f3bb teve tentativa 1 CANCELLED; tentativa 2 parcial colocou Ollama live em execução e manteve Windows x64/GUI CANCELLED. Os commits b904205/1a3a35f/856f3bb são atualizações documentais/evidência, não mudanças Rust. Em conversas recentes de 2026-12-30, o usuário informou avanço do projeto até M0012; não foi possível localizar branches/PRs remotas M0008–M0012 nem inspecionar a worktree local nesta auditoria. **A ausência de referências remotas não prova que o trabalho local não exista.**

RECONCILIATION_REQUIRED é um sinal documental, não um novo estado formal de missão. Não reabrir, reescrever ou reiniciar missão concluída por causa deste snapshot. Antes de selecionar a próxima missão, localizar a worktree/branch mais recente e verificar ACs e evidências já produzidas. Até essa conferência, não há uma próxima missão selecionada com segurança.

## Regras de execução

- IDs são estáveis; nunca renumerar ou reutilizar.
- Executar uma missão por vez.
- `READY` só quando todas as dependências estiverem `DONE` por evidência.
- Se várias estiverem READY, selecionar menor ordem/ID salvo bloqueio documentado.
- `DEFERRED` não libera dependente automaticamente.
- Mudança de dependência requer Change Request e aprovação humana.
- `M0001` é read-only e corresponde ao diagnóstico inicial histórico. Não deve preceder novamente alterações posteriores quando já estiver DONE por evidência; sempre reconciliar o estado antes de escolher a missão.

## Catálogo

| ID | Fase | Missão | Dependências | Estado atual |
|---|---|---|---|---|
| M0001 | P00 | Inspeção do repositório e diagnóstico inicial | — | DONE |
| M0002 | P00 | Requisitos e critérios de aceitação da 1.0 | M0001 | DONE |
| M0003 | P00 | Arquitetura de referência e decisões técnicas | M0002 | DONE |
| M0004 | P01 | Ambiente Windows reproduzível | M0003 | DONE |
| M0005 | P01 | Fundação da aplicação GPUI | M0004 | DONE |
| **M0006** | P02 | Shell, navegação e estrutura visual | M0005 | **DONE — 6/6 PASS; PR #11 integrada** |
| **M0007** | P02 | Configuração e ciclo de vida dos provedores | M0005, M0003 | **IN_PROGRESS — PR #15 Draft; HEAD 856f3bb; commits 6544d3e/b904205/1a3a35f/856f3bb incluem correção Clippy e atualizações documentais; run #222 anterior 4/6 PASS (AC-01/04/05/06); #239/#240 CANCELLED; #241/#242 interrompidos por rustfmt; #243 falhou por Clippy `new_without_default` em `provider_configuration_file.rs:47` no HEAD f0c31c1; commit 6544d3e acrescenta `Default`; #244 CANCELLED; #245 IN_PROGRESS no SHA anterior; #246/#247 CANCELLED; #248 IN_PROGRESS nos três jobs PR; AC-02/03 NOT_VERIFIED** |
| M0008 | P02 | Conversação, contexto e histórico | M0006, M0007 | RECONCILIATION_REQUIRED — avanço posterior reportado; verificar evidências no workspace |
| M0009 | P03 | Registro e execução controlada de ferramentas | M0003, M0008 | RECONCILIATION_REQUIRED — preservar registro; verificar evidências no workspace |
| M0010 | P03 | Sistema de Skills | M0009 | RECONCILIATION_REQUIRED — preservar registro; verificar evidências no workspace |
| M0011 | P03 | Orquestração de agentes e tarefas | M0009, M0010 | RECONCILIATION_REQUIRED — preservar registro; verificar evidências no workspace |
| M0012 | P03 | Integração externa, navegador e MCP | M0009, M0011 | RECONCILIATION_REQUIRED — avanço até esta missão reportado; verificar evidências sem reabri-la |
| M0013 | P04 | Computer Use: inspeção somente leitura | M0003, M0004, M0009 | RECONCILIATION_REQUIRED — validar dependências e estado após sincronizar M0012 |
| M0014 | P04 | Computer Use: interação controlada | M0013, M0011 | RECONCILIATION_REQUIRED — validar dependências e estado após sincronização |
| M0015 | P04 | Painel integrado de desenvolvimento e operação | M0006, M0011, M0013 | RECONCILIATION_REQUIRED — validar dependências e estado após sincronização |
| M0016 | P05 | Voz e avatar: decisão de inclusão | M0002, M0007, M0008 | RECONCILIATION_REQUIRED — validar dependências e estado após sincronização |
| M0017 | P06 | Auditoria geral, segurança e testes de sistema | M0012, M0014, M0015, M0016 | RECONCILIATION_REQUIRED — validar dependências e estado após sincronização |
| M0018 | P06 | Empacotamento, instalação e documentação | M0004, M0005, M0017 | RECONCILIATION_REQUIRED — validar dependências e estado após sincronização |
| M0019 | P06 | Release Capri 1.0 e encerramento | M0018 | RECONCILIATION_REQUIRED — validar dependências e evidências após sincronização |

`* ` Se M0016 decidir `DEFER`, deve ser aprovado Change Request para remover a dependência funcional de M0017, mantendo M0016 concluída como decisão documental. Não marcar voz/avatar como implementada.

## DAG de dependências

```mermaid
flowchart TD
 M0001 --> M0002 --> M0003 --> M0004 --> M0005
 M0005 --> M0006 --> M0008
 M0005 --> M0007 --> M0008
 M0003 --> M0007
 M0003 --> M0009 --> M0010 --> M0011
 M0008 --> M0009
 M0009 --> M0012
 M0003 --> M0013 --> M0014
 M0004 --> M0013
 M0009 --> M0013
 M0011 --> M0014
 M0006 --> M0015
 M0011 --> M0015
 M0013 --> M0015
 M0002 --> M0016
 M0007 --> M0016
 M0008 --> M0016
 M0012 --> M0017
 M0014 --> M0017
 M0015 --> M0017
 M0016 --> M0017
 M0004 --> M0018
 M0005 --> M0018
 M0017 --> M0018 --> M0019
 M0011 --> M0023
 M0017 --> M0023
 M0019 --> M0023
 M0021 --> M0023
 M0023 -. uso opcional em workflows Kaggle .-> M0022
```

## Estado da liberação e próximo passo

- [x] M0001–M0006 permanecem DONE com evidências remotas registradas.
- [x] M0006 encerrada formalmente com 6/6 AC PASS.
- [x] PR #15 e branch M0007 identificadas; O commit f0c31c1 adicionou o teste de substituição/remoção; 6544d3e adicionou `Default`; #243 falhou por Clippy; #244/#246/#247 foram CANCELLED; #245 permanece em execução em SHA anterior e #248 valida o HEAD 856f3bb. Runs anteriores de HEADs intermediários não concluíram validação. AC-02/03 seguem NOT_VERIFIED.
- [x] O contexto recente informado pelo usuário registra avanço até M0012; isso foi preservado como sinal de reconciliação, não como PASS inventado.
- [ ] Obter a fotografia da worktree/branch atual e localizar evidências M0007–M0012 antes de selecionar missão.
- [ ] Confirmar o primeiro próximo trabalho pela DAG depois da reconciliação.

**Não iniciar M0001, não redefinir M0008–M0012 como pendentes e não editar os respectivos documentos históricos por causa deste snapshot. M0007 está incompleta na PR #15; M0007-R5 (reparse point/hard link/TOCTOU) foi registrado como OPEN; a missão do workspace local não pode ser escolhida até reconciliação.**

## Extensões planejadas — P07 pós-1.0

As novas IDs são estáveis e não renumeram missões anteriores. Estas missões são propostas de expansão; não alteram o estado das missões atuais nem liberam execução antes dos gates indicados.

| ID | Fase | Missão | Dependências | Estado |
|---|---|---|---|---|
| M0020 | P07 | Provedores remotos, function calling e recursos gratuitos da Google | M0007, M0008, M0009, M0011, M0017, M0019 | PROPOSED — post-1.0 / CR de egress quando aplicável |
| M0021 | P07 | Ferramentas nativas de arquivos, workspace e sistema Windows | M0009, M0011, M0013, M0014, M0017, M0019 | PROPOSED — post-1.0 |
| M0022 | P07 | Perfis de autonomia e workflows autônomos controlados | M0011, M0014, M0015, M0017, M0019, M0020, M0021 | PROPOSED — CR de autonomia obrigatório |
| **M0023** | P07 | **Execução remota de IA e workloads pelo Kaggle Notebooks** | **M0011, M0017, M0019, M0021** | **PROPOSED — pós-1.0 / CR de egress e execução remota** |

### Dependências das extensões

- M0019 libera o início da fase P07.
- M0020 depende de M0007/M0008/M0009/M0011/M0017 e M0019.
- M0021 depende de M0009/M0011/M0013/M0014/M0017 e M0019.
- M0022 depende de M0011/M0014/M0015/M0017/M0020/M0021/M0019 e de Change Request aprovada. Workflows que deleguem jobs ao Kaggle também exigem M0023 DONE.
- M0023 depende de M0011/M0017/M0019/M0021 e de Change Request de egress/execução remota aprovada; não depende de M0020 porque Kaggle é executor de jobs, não provider de inferência.

M0022 permanece bloqueada até CR aprovada. M0023 também permanece PROPOSED até M0019, dependências e CR de egress aprovadas. Não iniciar estas missões no mesmo fluxo da M0007–M0019 nem reabrir missão concluída sem evidência técnica e controle de mudança.
