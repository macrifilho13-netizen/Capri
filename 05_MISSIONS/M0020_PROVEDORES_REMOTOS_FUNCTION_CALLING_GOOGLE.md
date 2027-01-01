# M0020 — Provedores remotos de inferência Google e function calling

**Fase:** P07 — expansão operacional pós-1.0  
**Ordem:** 20  
**Estado inicial:** PROPOSED — bloqueada até conclusão da M0019 e aprovação do Change Request de escopo/egress.  
**Dependências:** M0007, M0008, M0009, M0011, M0017, M0019.

## 1. Objetivo

Adicionar provedores remotos de inferência — começando pela avaliação da Gemini API oficial — sem deslocar a execução das ferramentas para a nuvem. O Runtime local continua sendo o único agente autorizado a acessar recursos do computador.

## 2. Resultado esperado

Provider adapter remoto, tool-calling normalizado, política de egress por destino/dados, seleção/fallback de provider e continuidade da tarefa sem dependência de sessão remota persistente.

## 3. Escopo

1. Avaliar Gemini API / Google AI Studio oficial, separando Free/Unpaid Services, Paid Services e Enterprise.
2. Verificar modelos, function calling, structured output, streaming, cancelamento, contexto, multimodalidade, limites de taxa, custo e billing na data da implementação.
3. Implementar adapter remoto Rust somente após avaliação técnica, licença, termos e decisão de produto.
4. Normalizar function calls para o envelope comum M0009. O modelo remoto apenas propõe tool call; o Runtime local executa após Policy Engine, approval quando necessário, Effect Dispatcher e verificação.
5. Fazer chamada ao provider e retorno da tool pelo fluxo de rede iniciado pela Capri. Não abrir listener público, túnel reverso, serviço remoto de controle ou endpoint para o modelo conectar-se ao PC.
6. Salvar checkpoints e resultados intermediários localmente. A continuidade não depende de interaction IDs, sessões ou workers do provider.
7. Criar roteador de provider com custo, disponibilidade, quota, latência medida, capabilities confirmadas e perfil de dados permitido.
8. Manter separados os serviços de inferência por API (escopo desta missão) e os ambientes de execução de jobs/notebooks. **Kaggle Notebooks é o alvo de computação externa da Capri e pertence à M0023**, não a esta missão nem ao Provider Gateway. Crédito promocional, plano consumidor e Colab não são automaticamente APIs de inferência gratuitas.
9. Respeitar termos e cotas. Proibidos account rotation, múltiplas contas para contornar limites, proxies ou retries para burlar rate limits.

## 4. Restrições de dados e uso

- Os termos vigentes da Gemini API classificam uso gratuito como Unpaid Services. O conteúdo enviado e respostas podem ser usados para melhorar produtos; revisores humanos podem ler/anotar o input/output. A missão deve implementar bloqueio de contexto pessoal, sensível ou confidencial para tiers que não permitem tais dados.
- Os termos adicionais vigentes definem uso para desenvolvedores que constroem com modelos Google em contexto profissional ou empresarial, não para uso consumidor. Verificar se o caso de uso concreto da Capri é elegível antes de habilitar o provider; se uso pessoal/consumidor não estiver permitido, não integrar como provider utilizável.
- Os termos vigentes também informam que Unpaid Services podem usar prompts/respostas para melhorar produtos e que revisores humanos podem processar esses dados. Não enviar dados pessoais, sensíveis ou confidenciais a esse tier.
- Rate limits variam por projeto e modelo e são medidos em dimensões como RPM, TPM e RPD. Consultar limites ativos e tratar 429/Retry-After; nunca hardcode quotas supostamente permanentes.
- A existência de billing pode alterar o enquadramento de dados mesmo quando algum recurso/limite aparece sem custo. Confirmar a situação real do projeto e os termos; não inferir.
- Não enviar arquivos locais, histórico completo, clipboard, screenshots, credenciais ou conteúdo de outras conversas por conveniência. Context Composer e egress policy escolhem o mínimo necessário por chamada.
- Dados locais só podem ser enviados mediante autorização de egress específica e compatível com o tier/termos.

## 5. Colab e delimitação de serviços de computação

- **Kaggle Notebooks não é Colab.** A necessidade de execução externa de workloads de IA da Capri foi especificada para Kaggle Notebooks e tem missão própria M0023, com Kaggle Execution Adapter separado do Provider Gateway. Não redirecionar essa integração para Colab, Gemini API ou Google Cloud.
- Esta missão M0020 trata de inferência remota request/response via API. Ela não implementa submissão de notebooks, compute jobs, quotas GPU/TPU ou recuperação de artefatos Kaggle.
- Colab gratuito é notebook interativo com recursos variáveis, não GPU garantida nem worker de produção.
- A FAQ oficial restringe, no tier gratuito sem saldo de compute units, controle remoto (SSH/desktop remoto), interação primariamente por web UI fora do notebook e workers de computação distribuída; runtimes podem terminar sem aviso. Não usar Colab gratuito como nó permanente do CDF, servidor de inferência, worker remoto ou ponte de controle do PC.
- Colab pode ser estudado apenas para experimentos interativos compatíveis com os termos. Para outros serviços Google, verificar billing, duração, disponibilidade, quota, região e termos antes de classificá-los como gratuitos.
- Nunca somar RAM/VRAM de máquinas como se fosse memória compartilhada.

- Colab gratuito é notebook interativo com recursos variáveis, não GPU garantida nem worker de produção.
- A FAQ oficial restringe, no tier gratuito sem saldo de compute units, controle remoto (SSH/desktop remoto), interação primariamente por web UI fora do notebook e workers de computação distribuída; runtimes podem terminar sem aviso. Não usar Colab gratuito como nó permanente do CDF, servidor de inferência, worker remoto ou ponte de controle do PC.
- Colab pode ser estudado apenas para experimentos interativos compatíveis com os termos. Para outros serviços Google, verificar billing, duração, disponibilidade, quota, região e termos antes de classificá-los como gratuitos.
- Nunca somar RAM/VRAM de máquinas como se fosse memória compartilhada.

## 6. Entregáveis

- Matriz comparativa de serviço, finalidade, cobrança, disponibilidade, quota, região, capacidades, tratamento de dados, persistência e restrições.
- ADR de provider remoto e ADR de egress/privacidade, se aprovados.
- Adapter remoto Rust e testes de contrato, se a decisão autorizar.
- Integração do loop function_call → dispatch local → function_result → continuação do modelo.
- Testes de interrupção, troca de provider e recuperação de task.
- Evidências por AC em 07_STATE/EVIDENCE/M0020/.

## 7. Critérios de aceitação

- [ ] **AC-M0020-01:** Serviço/provider selecionado tem documentação, termos, região, preço/quota e capabilities verificados na data de implementação.
- [ ] **AC-M0020-02:** Free/Unpaid e Paid Services são distinguidos por política de dados; informações pessoais, sensíveis e confidenciais são bloqueadas no tier que não as permite.
- [ ] **AC-M0020-03:** Function calls remotas são convertidas para o contrato comum de M0009; o modelo não executa ferramenta diretamente.
- [ ] **AC-M0020-04:** Tool local é executada exclusivamente pelo Runtime local após policy/approval/recheck, e resultado validado retorna ao call ID correto.
- [ ] **AC-M0020-05:** Não há listener público, túnel reverso ou endpoint de controle remoto exposto para inferência.
- [ ] **AC-M0020-06:** Troca de provider ou término da sessão remota preserva estado local e permite retomar a tarefa em outro provider compatível.
- [ ] **AC-M0020-07:** Rate limits, orçamento e custos são respeitados; não há account rotation ou evasão de quota.
- [ ] **AC-M0020-08:** Colab gratuito não é tratado como worker distribuído/controle remoto; restrições e alternativas são documentadas.
- [ ] **AC-M0020-09:** Testes cobrem tool call malformada/duplicada, erro de autenticação, quota, timeout, cancelamento, resposta tardia e egress bloqueado.

## 8. Fontes oficiais mínimas

- Gemini API Function Calling: https://ai.google.dev/gemini-api/docs/function-calling
- Gemini API Interactions / Getting Started: https://ai.google.dev/gemini-api/docs/get-started
- Gemini API Additional Terms: https://ai.google.dev/gemini-api/terms
- Gemini API Rate Limits: https://ai.google.dev/gemini-api/docs/rate-limits
- Gemini API Pricing: https://ai.google.dev/gemini-api/docs/pricing
- Colab FAQ: https://research.google.com/colaboratory/faq.html
- Google Cloud billing/credits: verificar páginas oficiais vigentes do produto avaliado.

## 9. Limites e não objetivos

- Não alterar DEC-013 retroativamente. Ollama local + Qwen3.5:2b permanece o primeiro par aprovado em M0007.
- Não implementar provider remoto antes desta missão e da aprovação exigida.
- Não habilitar execução remota de código, scripts ou shell.
- Não implementar compute alugado, contorno de quota, conta rotativa ou túnel remoto.
- Não afirmar que um serviço gratuito é permanente, garantido ou adequado para produção.
- Mudança de egress, privacidade, custo ou baseline exige Change Request e aprovação humana.

## 10. Estado e encerramento

Missão proposta de expansão pós-1.0. Não altera estados das missões existentes, não antecipa PASS e não autoriza implementação antes de M0019 e do Change Request correspondente.
