# HANDOFF — M0007 iniciada / 2026-12-17

**Missão:** M0007 — Configuração e ciclo de vida dos provedores.  
**Estado:** IN_PROGRESS; kickoff/preparação concluídos; implementação não iniciada.  
**Repo:** `macrifilho13-netizen/Capri`.  
**Main observada:** `0b805d71ac73e3bd6a1b22853a8bda08132be8f1`.  
**Branch criada:** `mission/M0007-provider-lifecycle`, a partir desse SHA.  
**ACs:** 0 PASS, 0 FAIL, 6 NOT_VERIFIED.

## Pré-condições confirmadas

M0003, M0005 e M0006 estão DONE por registros e evidências do repositório. O repositório contém quatro crates; Application e Domain ainda não implementam provider gateway; Infrastructure está vazia. Cargo.lock tem dependências transitivas úteis, mas não adicionamos dependência direta no kickoff.

A working tree local do usuário permanece NOT_VERIFIED. A integração GitHub não equivale a inspecionar checkout local. PR #12 estava aberta no início, sendo correção antiga M0006 com base na branch M0006; não foi alterada nem usada.

## Decisões que bloqueiam a fixação do produto

- PD-M0002-01: provider/model nominal deve ser aprovado pelo responsável de produto.
- ADR-CAPRI-013: o SecretStore (Windows Credential Manager Generic Credentials) está aprovado, mas `CREDENTIALW.Persist` permanece OPEN. Não escolher SESSION/LOCAL_MACHINE/ENTERPRISE sem aprovação.
- Proposta preliminar: Ollama local + Qwen3.5:2b para primeira integração, e LOCAL_MACHINE para persistência dos segredos de providers remotos. Ver `07_STATE/EVIDENCE/M0007/PROVIDER_SELECTION_RESEARCH.md`.

## Trabalho executado

- Leituras obrigatórias e reconciliação do estado remoto.
- Inspeção de Provider Contract, configuração, arquitetura, ADRs, manifests e Cargo.lock.
- Pesquisa de documentação oficial Ollama/Qwen, OpenAI Responses API e Windows Credential Manager.
- Registros de estado e pesquisa criados.

## Não executado

- Nenhum código executável ou dependência alterados.
- Nenhuma configuração/credencial real criada, lida, alterada ou removida.
- Nenhuma chamada a provider, nenhum teste real e nenhuma CI da M0007.
- Nenhum AC promovido a PASS.
- Nenhuma escolha de provider/model ou Persist aprovada.

## Próxima ação

Obter do responsável a seleção do par inicial (recomendação: Ollama/Qwen3.5:2b) e a política de persistência do Credential Manager (recomendação: LOCAL_MACHINE para uso recorrente local). Depois registrar decisões aplicáveis e implementar incrementalmente o contrato, SecretStore e adapter. Não avançar para M0008.
