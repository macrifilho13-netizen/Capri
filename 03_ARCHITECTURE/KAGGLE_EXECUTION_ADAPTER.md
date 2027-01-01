# Kaggle Execution Adapter — arquitetura de computação remota por tarefas

**Fase de produto:** P07 — expansão operacional pós-1.0  
**Missão proprietária:** M0023  
**Estado:** especificação proposta; não implementada e sem autorização de egress ativa.  
**Separação arquitetural:** compute/job execution, não Provider Gateway de inferência.

## 1. Finalidade e distinção de responsabilidades

A Capri poderá usar **Kaggle Notebooks** como ambiente externo e temporário para executar cargas de trabalho de IA e computação que sejam explicitamente preparadas e autorizadas.

Esta integração tem natureza diferente de um provider de inferência:

- **Provider Gateway / Gemini API (M0020):** envia uma solicitação de inferência a um modelo servido por uma API e recebe uma resposta.
- **Kaggle Execution Adapter (M0023):** prepara e submete um notebook versionado como job, acompanha seu ciclo de vida e recupera artefatos de saída.
- **Capri Local Runtime:** permanece responsável por identidade da tarefa, grants, política de egress, aprovação, persistência local, validação dos resultados e qualquer ação sobre o computador.
- **Kaggle Notebook Runtime:** executa somente a carga de trabalho definida no notebook enviado e opera em ambiente remoto isolado, sujeito às quotas, recursos, termos e duração da plataforma.

Kaggle Notebooks não deve ser modelado como endpoint de chat sempre disponível, servidor privado da Capri, worker permanente ou extensão direta do desktop local.

## 2. Fronteira e fluxo de execução

Fluxo conceitual:

1. O Orchestrator local cria uma ComputeTask com objetivo, deadline, perfil de recursos e estado.
2. O Resource Broker avalia se a tarefa é adequada ao Kaggle ou se deve permanecer local/usar outro recurso autorizado.
3. A Policy Engine verifica grants de execução remota e de egress dos dados. Upload, submissão e download são efeitos distintos.
4. A UI apresenta preview de notebook, commit/versão, manifest de inputs, classificação dos dados, acelerador solicitado, quota observada e outputs esperados.
5. Após aprovação contextual, o adapter envia somente o notebook versionado e os arquivos explicitamente selecionados.
6. O adapter consulta status/logs pelos mecanismos oficiais disponíveis, respeitando deadline, rate limits e estado de quota.
7. O adapter recupera apenas outputs declarados. Cada artefato é limitado por tamanho/tipo, validado por digest, schema e origem, e armazenado localmente.
8. O Orchestrator fecha a tarefa com evidências, metadados de execução e estado terminal ou UNKNOWN.

A transferência de dados é iniciada pela Capri. O notebook remoto não recebe uma conexão de entrada para controlar o desktop, não acessa o disco local e não pode solicitar permissões ao Windows.

## 3. Contrato conceitual do adapter

O contrato de computação deve permanecer separado do contrato de inferência em `PROVIDER_CONTRACT.md`.

Operações conceituais:

- `inspect_account_and_terms()` → identidade não secreta, condições/escopos relevantes e estado de configuração.
- `inspect_quota()` → GPU/TPU e demais limites informados pela plataforma, com horário da observação e distinção entre valor ausente e quota zero.
- `discover_accelerators()` → aceleradores que a conta e o tipo de notebook podem realmente selecionar neste momento.
- `validate_job(manifest)` → valida notebook, versão, inputs, limites, outputs, orçamento e policy.
- `submit_job(manifest, approval)` → referência remota imutável, slug/ID, versão e estado inicial.
- `get_job_status(handle)` / `get_job_logs(handle, bounded_range)` → estado e logs limitados/sanitizados.
- `list_job_outputs(handle)` / `download_output(handle, output_id)` → somente artefatos declarados.
- `request_cancel(handle)` → somente se a interface oficial suportar cancelamento verificável; caso contrário, reportar limitação e não simular cancelamento.
- `reconcile_job(handle)` → consultar estado remoto após timeout/restart antes de qualquer nova submissão.

Todos os contratos devem ser tipados, limitados, canceláveis quando suportado e independentes de strings de shell livres. IDs remotos não substituem IDs locais de task/correlation.

## 4. Manifesto de job e proveniência

Cada job deve possuir um manifest versionado, no mínimo com:

- ID local da ComputeTask e correlation ID;
- provider `kaggle`, proprietário/slug do notebook e versão remota;
- commit SHA/versão do código-fonte confiável e digest dos arquivos enviados;
- runtime/language e dependências fixadas ou verificadas;
- inputs allowlisted, tamanho, SHA-256, classificação e grant de egress associado;
- acelerador solicitado e acelerador efetivamente confirmado, quando exposto;
- quota/limites observados antes da submissão, com timestamp e fonte;
- timeout/deadline, orçamento e limite de outputs;
- outputs esperados, tipos, schemas e limites máximos;
- aprovação contextual e versão da Policy usada;
- status, logs/metadados sanitizados, timestamps, hashes dos outputs e resultado da validação.

A mudança de notebook, código, inputs, acelerador ou outputs cria uma nova revisão do job. Um approval não pode ser reaproveitado após alteração do manifest.

## 5. Quota, aceleradores e recursos

- Nunca codificar quantidade fixa de horas semanais, GPU, VRAM, TPU, RAM ou duração máxima como garantia permanente.
- Consultar a quota atual da conta e a disponibilidade real no momento da execução, usando a interface oficial suportada. A quota pode variar, ser indisponível para consulta ou mudar entre verificação e submissão.
- Distinguir quota não informada, quota esgotada, acelerador não elegível, indisponibilidade temporária e falha de autenticação.
- O usuário pode pedir GPU/TPU; a Capri só confirma um recurso depois que a plataforma o aceitar e o runtime o reportar.
- Não presumir que aceleradores listados em uma CLI estejam disponíveis para qualquer conta, notebook ou finalidade; algumas opções podem ter elegibilidade restrita.
- Medir recursos efetivamente observados no runtime. Não somar RAM/VRAM de máquinas diferentes nem fingir memória compartilhada.
- Se a quota/acelerador não estiver disponível, retornar uma razão explícita e permitir fallback local ou outro recurso já autorizado. Não criar contas, rotacionar identidades ou usar proxies para contornar limites.

## 6. Segurança, privacidade e egress

- Kaggle é terceiro externo. Nenhum arquivo, prompt, modelo ou metadado privado sai do PC por padrão.
- Cada job exige grant separado para execução remota e para os dados enviados. Permissão de leitura local não implica permissão de upload.
- Exigir confirmação específica antes de enviar notebook/inputs e antes de recuperar outputs para um destino local que possa sobrescrever arquivos.
- Não incluir tokens, API keys, cookies, environment variables, dados do Credential Manager, histórico inteiro, clipboard, screenshots, arquivos pessoais ou diretórios completos.
- Credenciais Kaggle pertencem ao SecretStore local. Nunca incorporá-las ao notebook, manifest, dataset, log ou artefato.
- Confirmar e registrar o nível de visibilidade do notebook/dataset e a identidade proprietária antes do envio. Não presumir que o destino é privado.
- Inputs devem ser minimizados, inventariados, com hashes e classificação. Dados pessoais, sensíveis ou confidenciais permanecem bloqueados por padrão e exigem decisão de egress compatível com termos/uso da plataforma; quando não houver base segura, negar.
- Notebook e código enviados devem vir do repositório Capri, ser revisados, versionados e aprovados. Código, comandos ou scripts gerados dinamicamente pelo modelo não podem ser executados no Kaggle.
- Output, logs e arquivos baixados são dados não confiáveis; validar encoding, tamanho, schema, tipo, digest e conteúdo antes de usar.
- Acesso ao desktop e ferramentas locais continua exclusivamente pelo Tool Registry, Policy Engine e único Effect Dispatcher local. Nenhum caminho paralelo é criado para Kaggle.

## 7. Ciclo de vida, falhas e recuperação

Estados sugeridos: `PREPARED`, `AWAITING_APPROVAL`, `SUBMITTING`, `SUBMITTED`, `QUEUED_REMOTE`, `RUNNING_REMOTE`, `SUCCEEDED_REMOTE`, `FAILED_REMOTE`, `CANCEL_REQUESTED`, `CANCELLED_REMOTE`, `OUTPUT_RETRIEVAL`, `VALIDATING_OUTPUT`, `SUCCEEDED_LOCAL`, `BLOCKED_QUOTA`, `BLOCKED_POLICY`, `TIMED_OUT` e `UNKNOWN`.

- Timeout durante submissão não significa que o job não foi criado. Reconciliar por identidade/slug/versão antes de tentar novamente.
- Não repetir submissão automaticamente quando o resultado for UNKNOWN; evitar jobs duplicados e consumo de quota.
- Reinício do desktop não deve perder a referência remota nem disparar novo job automaticamente.
- Logs podem conter dados sensíveis; coletar somente intervalo necessário e sanitizar antes de persistir.
- Cancelamento só é reportado como concluído após confirmação da plataforma. Não simular kill switch remoto se a plataforma não o oferecer; o kill switch local bloqueia novas ações e transferências.
- Sessão/runtime expirado deve gerar estado explícito, com outputs parciais recuperáveis somente após validação.

## 8. Integração com o núcleo Rust

O núcleo Capri permanece 100% Rust. A integração não pode adicionar Python ou C++ ao Domain/Application Core.

A missão deve comparar:
1. implementação nativa Rust apenas sobre interfaces oficiais documentadas e estáveis; e
2. uso opcional, pinado e isolado da CLI oficial do Kaggle, se for a única via suportada para a operação requerida.

A CLI oficial possui requisitos próprios (incluindo runtime Python). Isso não autoriza inserir Python no núcleo nem criar scripts de shell arbitrários. Uma eventual chamada externa deve usar executável/version pin conhecido, argumentos estruturados, environment mínimo, diretório controlado, allowlist estrita, timeout, captura sanitizada de stdout/stderr e testes negativos. Não usar endpoints internos/privados ou APIs não documentadas por engenharia reversa.

## 9. Observabilidade e métricas

Registrar por job: task ID, Kaggle owner/slug/version, commit e hashes, quota observada, recurso pedido/obtido, tempos de preparação/submissão/fila/execução/download, estado, erros classificados, bytes transferidos, outputs validados e custo/limite aplicável se houver informação confiável.

Métricas de inferência (TTFT, tokens/s) só podem ser registradas quando o workload realmente medir geração de tokens. Não inferir que o runtime Kaggle ou a CLI fornece tais métricas automaticamente.

## 10. Limites explícitos

- Não é um endpoint de chat persistente, daemon, servidor de inferência contínuo ou nó always-on.
- Não é Google Colab nem Gemini API; não substituir M0020 nem a arquitetura local.
- Não inclui contratação de VM/servidor GPU pago, compute alugado, túnel reverso, SSH/desktop remoto ou controle do PC.
- Não habilita execução de código arbitrário gerado por modelo nem execução de scripts locais genéricos.
- Não altera a baseline Capri 1.0, DEC-013, Policy Engine, Effect Dispatcher ou hard caps de concorrência.
- Não há sincronização automática de histórico/arquivos com nuvem.
- Disponibilidade, quotas, aceleração, termos e recursos são variáveis; a documentação deve ser revista na data da implementação.

## 11. Referências oficiais a verificar na implementação

- Kaggle Notebooks: https://www.kaggle.com/docs/notebooks
- Kaggle API: https://www.kaggle.com/docs/api
- Kaggle CLI — kernels: https://github.com/Kaggle/kaggle-cli/blob/main/docs/kernels.md
- Kaggle CLI — referência de kernels: https://github.com/Kaggle/kaggle-cli/blob/main/skills/references/kernels.md
- Kaggle CLI — quota: https://github.com/Kaggle/kaggle-cli/blob/main/skills/references/quota.md
- Kaggle Terms: https://www.kaggle.com/terms

Fontes e versões devem ser registradas em `10_REFERENCES/VALIDATION_REGISTER.md` durante M0023. Não tratar esta especificação documental como validação de runtime ou disponibilidade de quota.
