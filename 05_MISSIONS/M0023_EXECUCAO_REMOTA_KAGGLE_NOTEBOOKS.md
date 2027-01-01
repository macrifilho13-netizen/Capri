# M0023 — Execução remota de IA e workloads pelo Kaggle Notebooks

**Fase:** P07 — expansão operacional pós-1.0  
**Ordem:** 23  
**Estado inicial:** `PROPOSED` — bloqueada até conclusão da M0019, Change Request aprovada para egress/execução remota e revisão de segurança.  
**Dependências:** M0011 (orquestração de tarefas), M0017 (auditoria/segurança), M0019 (release 1.0), M0021 (grants e workspace local).  
**Arquitetura:** `03_ARCHITECTURE/KAGGLE_EXECUTION_ADAPTER.md`.

## 1. Objetivo

Integrar **Kaggle Notebooks** como provedor externo de execução por tarefa para cargas de trabalho de IA e computação explicitamente preparadas pela Capri. O Kaggle é o ambiente de notebook/job; não é um provider de inferência HTTP, endpoint de chat contínuo nem máquina remota com acesso ao PC.

## 2. Resultado esperado

Um Kaggle Execution Adapter, separado do Provider Gateway, capaz de validar quota e aceleradores disponíveis, preparar e submeter notebooks confiáveis e versionados, acompanhar jobs, recuperar outputs declarados, validar artefatos e persistir proveniência no Runtime local.

## 3. Delimitação em relação a outros serviços

| Serviço/categoria | Papel | Missão |
|---|---|---|
| Ollama local | Inferência local inicial | M0007 / DEC-013 |
| Gemini API / outros model APIs | Inferência remota request/response e function calling | M0020, mediante aprovação |
| **Kaggle Notebooks** | **Execução remota de notebooks/jobs de computação com recursos disponíveis na plataforma** | **M0023** |
| Google Colab | Notebook interativo distinto, sujeito aos próprios termos/limites; não é substituto automático de Kaggle | Avaliação separada; não faz parte desta integração |
| VM/servidor GPU contratado | Computação alugada | Explicitamente fora do escopo do projeto |

A execução no Kaggle não autoriza o modelo remoto a executar tools locais. Qualquer acesso ao PC continua no Runtime local.

## 4. Escopo

1. Verificar documentação, termos, autenticação, disponibilidade regional, recursos e interface oficial do Kaggle vigentes na implementação.
2. Comparar integração Rust nativa sobre interfaces oficialmente documentadas com uso opcional da CLI oficial, isolada e versionada. Não usar APIs internas ou endpoints não documentados.
3. Projetar autenticação desktop por fluxo apropriado (preferir OAuth 2.0 Authorization Code + PKCE quando a integração registrada suportar); se for necessário token pessoal, armazená-lo apenas no SecretStore/Windows Credential Manager. Nunca gravar secret em notebook, repositório, log, manifest ou variável exposta.
4. Consultar quota GPU/TPU e opções de acelerador em tempo de execução; tratar ausência de informação, quota esgotada e acelerador inelegível sem fallback permissivo.
5. Criar manifest imutável de job com tarefa local, notebook/versão, commit SHA, inputs explicitamente permitidos, hashes, classificação, perfil de recursos, timeout, outputs esperados e approval.
6. Usar apenas notebooks/código versionados, revisados e provenientes do projeto. É proibido executar código, shell ou scripts produzidos dinamicamente pelo modelo.
7. Submeter job, consultar status/logs e recuperar artefatos usando somente operações oficialmente suportadas. Limitar payloads, logs, tempo, bytes e outputs.
8. Validar integridade, tipo, schema, tamanho e conteúdo dos artefatos recebidos antes de aceitá-los como resultado da task.
9. Persistir localmente IDs/slug/versão, commit, hashes, quota/recursos observados, timestamps, estado, resultado e erros sanitizados.
10. Fazer fallback para execução local ou outro backend já autorizado quando Kaggle estiver indisponível, sem criar contas, contornar quota ou assumir disponibilidade permanente.

## 5. Restrições de segurança e dados

- Execução remota, upload de notebook e upload de cada input são efeitos externos distintos; cada um exige autorização contextual e grant apropriado.
- Não fazer upload de diretórios inteiros, histórico de conversas, anexos por padrão, arquivos pessoais, screenshots, clipboard, environment, tokens, Credential Manager ou dados privados não selecionados.
- Nenhum dado sai do dispositivo sem egress policy, minimização, classificação e consentimento específico. Dados pessoais, sensíveis ou confidenciais ficam bloqueados por padrão.
- Configurar e verificar visibilidade do notebook/dataset; não assumir privacidade do destino.
- Kaggle não recebe conexão de entrada para o PC, não lê arquivos locais diretamente, não opera mouse/teclado e não controla o runtime local.
- Notebook remoto é código executável: somente código revisado, versionado e aprovado pode ser enviado; prompt injection e respostas do modelo não podem alterar o notebook.
- Output e logs de job são conteúdo não confiável. Validar antes de gravar/substituir qualquer artefato local.
- Todas as operações passam pela Policy Engine e pelo único Effect Dispatcher. Manter hard caps, budgets, deadlines, cancelamento/estado UNKNOWN e trilha de auditoria.
- Timeout de submissão exige reconciliação do job antes de retry. Não repetir automaticamente e não consumir quota em duplicidade.
- Não executar comandos arbitrários, shell, scripts ou payloads dinâmicos. Não enfraquecer Policy Engine, grants, aprovação humana ou regras de Computer Use.

## 6. Entregáveis

- ADR/decisão de compute provider e egress específica para Kaggle, se a integração for aprovada.
- Kaggle Execution Adapter e seus contratos tipados.
- Modelo persistente de ComputeTask/RemoteJob e manifest de proveniência.
- UI para conta conectada, quota, aceleradores disponíveis, preview de manifest/inputs, approval, estado/logs e outputs.
- Notebook/template mínimo e versionado para teste não sensível, com instruções reprodutíveis.
- Testes offline/fakes, testes negativos e execução real opt-in somente após aprovação.
- Atualização de arquitetura, documentação operacional, validação de fontes e evidências em `07_STATE/EVIDENCE/M0023/`.

## 7. Critérios de aceitação

- [ ] **AC-M0023-01:** Kaggle Notebooks está documentado e implementado como backend de jobs, distinto de Gemini API, Provider Gateway e Colab.
- [ ] **AC-M0023-02:** Interface de integração e método de autenticação são oficialmente suportados, versionados e validados; segredo fica no SecretStore e nunca no notebook/log/manifest.
- [ ] **AC-M0023-03:** Quota e aceleradores são consultados dinamicamente; ausência de quota, indisponibilidade ou inelegibilidade é reportada sem assumir valores fixos.
- [ ] **AC-M0023-04:** Job usa manifest imutável, código versionado/revisado, commit SHA e inputs/output allowlisted com digest.
- [ ] **AC-M0023-05:** Submissão, consulta de status/logs e download de outputs usam operações oficiais; cancelamento só é anunciado quando confirmado pela plataforma.
- [ ] **AC-M0023-06:** Upload/execução/egress exigem grants e approval contextual; não há envio automático de arquivos, histórico ou dados sensíveis.
- [ ] **AC-M0023-07:** Notebook não tem acesso ao PC, shell local genérico, túnel reverso, listener público ou controle remoto do desktop.
- [ ] **AC-M0023-08:** Outputs/logs são limitados, sanitizados, validados por digest/schema/tipo/tamanho e salvos localmente sem sobrescrita silenciosa.
- [ ] **AC-M0023-09:** Timeout/restart/estado UNKNOWN reconciliam o job existente antes de retry; não criam job duplicado automaticamente.
- [ ] **AC-M0023-10:** Núcleo Domain/Application permanece 100% Rust; eventual CLI é opcional, pinada, isolada e invocada por argumentos estruturados, sem scripts ou shell livre.
- [ ] **AC-M0023-11:** Testes offline cobrem quota indisponível/esgotada, auth inválida, rate limit, job duplicado, timeout, output adulterado/grande/malformado, revogação e egress negado.
- [ ] **AC-M0023-12:** Pelo menos um teste real, opt-in e não sensível prova o ciclo preparar → submeter → acompanhar → recuperar → verificar; caso a conta/serviço não permita esse teste, o AC permanece NOT_VERIFIED e a limitação é registrada.

## 8. Plano de validação

- Usar primeiro fakes determinísticos e manifestos artificiais sem dados pessoais.
- Validar versão atual da CLI/documentação e requisitos de runtime antes de pin ou dependência.
- Executar teste real somente com aprovação explícita, notebook visível/privado revisado, quota confirmada e dados sintéticos não sensíveis.
- Registrar comandos exatos, versão/commit da CLI, conta sem identificadores secretos, quota/recursos observados, job slug/version, outputs e hashes.
- Não fixar números de horas semanais, limite de duração, GPU ou TPU como garantia. Revalidar na data de execução.
- Se não houver credencial, quota ou acelerador, registrar NOT_VERIFIED/BLOCKED; não simular sucesso.

## 9. Riscos específicos

| ID | Risco | Mitigação |
|---|---|---|
| M0023-R1 | Quota/accelerator varia por conta e tempo | Inspeção dinâmica; sem hardcode ou garantia |
| M0023-R2 | Notebook ou output vaza dados ou contém conteúdo malicioso | Egress mínimo, revisão de notebook, output não confiável e validação |
| M0023-R3 | Timeout cria jobs duplicados/consome quota | Estado UNKNOWN e reconciliação por handle/versão |
| M0023-R4 | CLI/API muda ou exige runtime Python | Pin/compatibilidade; interface Rust separada; sem Python no core |
| M0023-R5 | Notebook/dataset tem visibilidade inesperada | Verificação e confirmação de visibilidade antes do upload |
| M0023-R6 | Dependência da sessão remota vira requisito de disponibilidade | Fallback local e persistência integral da tarefa no desktop |

## 10. Limites e encerramento

M0023 é proposta pós-1.0. Não muda DEC-013, a baseline CAPRI-1.0-RB-0.1 ou a arquitetura local da release. Não habilita egress, credenciais, notebooks remotos ou execução automática. Não inclui Google Colab, Gemini API, compute alugado, servidor permanente ou acesso remoto ao PC. Iniciar somente após M0019, dependências verificadas, CR de egress/autorização aprovada e revisão de segurança. Até então, permanece `PROPOSED`.
