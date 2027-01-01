# Índice mestre de missões Capri 1.0

## Regras de execução

- IDs são estáveis; nunca renumerar ou reutilizar.
- Executar uma missão por vez.
- `READY` só quando todas as dependências estiverem `DONE` por evidência.
- Se várias estiverem READY, selecionar menor ordem/ID salvo bloqueio documentado.
- `DEFERRED` não libera dependente automaticamente.
- Mudança de dependência requer Change Request e aprovação humana.
- `M0001` é read-only e deve preceder qualquer alteração no produto.

## Catálogo

| ID | Fase | Missão | Dependências | Estado atual |
|---|---|---|---|---|
| M0001 | P00 | Inspeção do repositório e diagnóstico inicial | — | DONE |
| M0002 | P00 | Requisitos e critérios de aceitação da 1.0 | M0001 | DONE |
| M0003 | P00 | Arquitetura de referência e decisões técnicas | M0002 | DONE |
| M0004 | P01 | Ambiente Windows reproduzível | M0003 | DONE |
| M0005 | P01 | Fundação da aplicação GPUI | M0004 | DONE |
| **M0006** | P02 | Shell, navegação e estrutura visual | M0005 | **DONE — 6/6 PASS; PR #11 integrada** |
| **M0007** | P02 | Configuração e ciclo de vida dos provedores | M0005, M0003 | **READY — próxima missão** |
| M0008 | P02 | Conversação, contexto e histórico | M0006, M0007 | BLOCKED |
| M0009 | P03 | Registro e execução controlada de ferramentas | M0003, M0008 | BLOCKED |
| M0010 | P03 | Sistema de Skills | M0009 | BLOCKED |
| M0011 | P03 | Orquestração de agentes e tarefas | M0009, M0010 | BLOCKED |
| M0012 | P03 | Integração externa, navegador e MCP | M0009, M0011 | BLOCKED |
| M0013 | P04 | Computer Use: inspeção somente leitura | M0003, M0004, M0009 | BLOCKED |
| M0014 | P04 | Computer Use: interação controlada | M0013, M0011 | BLOCKED |
| M0015 | P04 | Painel integrado de desenvolvimento e operação | M0006, M0011, M0013 | BLOCKED |
| M0016 | P05 | Voz e avatar: decisão de inclusão | M0002, M0007, M0008 | BLOCKED |
| M0017 | P06 | Auditoria geral, segurança e testes de sistema | M0012, M0014, M0015, M0016 | BLOCKED* |
| M0018 | P06 | Empacotamento, instalação e documentação | M0004, M0005, M0017 | BLOCKED |
| M0019 | P06 | Release Capri 1.0 e encerramento | M0018 | BLOCKED |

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
```

## Estado da liberação

- [x] Dependências de M0007 conferidas: M0005 e M0003 estão DONE.
- [x] Branch/PR e commit de integração da M0006 registrados.
- [x] M0006 encerrada formalmente com 6/6 AC PASS.
- [x] CI pré-merge e CI pós-merge verificadas; limites preservados.
- [x] M0007 está READY e é a única próxima missão selecionada.
- [ ] Execução de M0007 ainda não iniciada.

## Extensões planejadas — P07 pós-1.0

As novas IDs são estáveis e não renumeram missões anteriores. Estas missões são propostas de expansão; não alteram o estado das missões atuais nem liberam execução antes dos gates indicados.

| ID | Fase | Missão | Dependências | Estado |
|---|---|---|---|---|
| M0020 | P07 | Provedores remotos, function calling e recursos gratuitos da Google | M0007, M0008, M0009, M0011, M0017, M0019 | PROPOSED — post-1.0 / CR de egress quando aplicável |
| M0021 | P07 | Ferramentas nativas de arquivos, workspace e sistema Windows | M0009, M0011, M0013, M0014, M0017, M0019 | PROPOSED — post-1.0 |
| M0022 | P07 | Perfis de autonomia e workflows autônomos controlados | M0011, M0014, M0015, M0017, M0019, M0020, M0021 | PROPOSED — CR de autonomia obrigatório |

### Dependências das extensões

- M0019 libera o início da fase P07.
- M0020 depende de M0007/M0008/M0009/M0011/M0017 e M0019.
- M0021 depende de M0009/M0011/M0013/M0014/M0017 e M0019.
- M0022 depende de M0011/M0014/M0015/M0017/M0020/M0021/M0019 e de Change Request aprovada.

M0022 permanece bloqueada até CR aprovada. Não iniciar estas missões no mesmo fluxo da M0007–M0019 nem reabrir missão concluída sem evidência técnica e controle de mudança.
