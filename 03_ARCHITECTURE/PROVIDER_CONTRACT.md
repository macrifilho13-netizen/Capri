# Contrato de provedores de modelo — M0003

## Responsabilidade do Provider Gateway

Normalizar o ciclo de chamada sem fingir que providers oferecem capabilities iguais. O gateway recebe configuração sem segredo, uma referência de segredo e um request já aprovado pelo egress/data-scope policy.

## Identidade, catálogo e troca de modelos

- O Provider Gateway e o domínio não podem codificar um modelo nominal (incluindo Qwen3.5:2b) como constante de comportamento. O provider adapter recebe um identificador de modelo selecionado por configuração/perfil; os nomes e IDs específicos são dados do provider.
- Um perfil de modelo deve identificar ao menos provider, model ID/tag exato, endpoint aprovado, estado de disponibilidade e revisão/versão quando o provider a expuser. O nome de exibição é separado do identificador técnico.
- Quando suportado pelo provider, a aplicação deve enumerar os modelos instalados/disponíveis em runtime e permitir selecionar outro perfil compatível. A ausência de um modelo local deve ser mostrada como indisponibilidade; não iniciar download/instalação implícitos.
- Trocar o modelo ativo é uma operação validada: validar configuração e disponibilidade, atualizar capabilities para o alvo e somente então ativar a nova seleção de forma atômica. Se qualquer etapa falhar, preservar a seleção ativa anterior e informar o motivo.
- A seleção nova vale para novas requisições. Cada requisição em andamento mantém snapshot imutável de provider, model ID, endpoint e configuração; não mudar o destino no meio de uma geração. Uma conversa pode continuar com o modelo selecionado para a próxima mensagem, mas não alterar retroativamente as requisições anteriores.
- A seleção não pode exigir recompilação nem alterações no domínio para trocar entre modelos suportados pelo mesmo adapter. Adicionar provider diferente exige adapter/contrato e decisão de produto próprios; não significa aceitar providers desconhecidos.
- CapabilitySet e métricas devem permanecer associadas ao modelo/revisão/endpoint efetivos, e não ser reutilizadas automaticamente para outro modelo.

## Port mínimo

- validate_config(profile) → ConfigValidation
- discover_capabilities(profile) → CapabilitySet
- complete(request, deadline, cancellation) → Completion
- stream(request, deadline, cancellation) → stream de eventos tipados, quando suportado
- cancel(request_id) → CancelOutcome, quando suportado
- health/check connection → resultado sem registrar conteúdo ou credencial
- list_models(profile) → catálogo com IDs técnicos e estado instalado/disponível
- discover_capabilities(profile) → capabilities verificadas, datadas e vinculadas à revisão exata do modelo

Não tornar embeddings, image generation, audio, multimodal, tool-calling ou structured output implícitos.

## Capability discovery

CapabilitySet deve registrar, por provider/model/endpoint e data da verificação:
- streaming;
- tool calling;
- structured output;
- input multimodal por tipo;
- output multimodal por tipo;
- context limit quando fornecido;
- usage/rate-limit metadata;
- cancellation semântica;
- formatos e roles aceitos.

Capability desconhecida é unsupported até prova. Nunca inferir apenas pelo nome do modelo.

## Caso de uso de seleção

A descoberta do catálogo e das capabilities é assíncrona e deve ocorrer fora da thread de renderização. A aplicação reserva um ticket por tentativa de troca; somente a tentativa mais recente pode confirmar a seleção. A atualização do estado ativo ocorre em uma única etapa após:
1. encontrar o ID exato no catálogo do provider selecionado;
2. confirmar disponibilidade instalada;
3. obter capabilities vinculadas ao provider, modelo e revisão exatos;
4. confirmar que text generation é suportada e verificada.

Qualquer falha mantém a seleção ativa anterior. Cada nova requisição obtém um snapshot imutável da seleção ativa. Trocas subsequentes não modificam snapshots já emitidos. Capabilities opcionais desconhecidas permanecem Unknown/unsupported.

## Request/response

Request contém messages/context selecionados, parâmetros suportados, request ID/correlation ID, deadline e snapshot do perfil provider/model selecionado. Não contém secret no DTO comum. Secret é resolvido somente dentro do adapter de transporte. O snapshot impede que uma troca de modelo redirecione silenciosamente uma geração já iniciada.

Stream events: Started, Delta, Usage(optional), Completed, Failed, Cancelled/CancelRequested, OutcomeUnknown. Evento deve ter sequência e request ID. Partial não é final.

Response valida schema, tamanho, encoding, finish reason e metadados. Output do provider é conteúdo não confiável; tool call é proposta sujeita a registry/policy.

## Segurança e privacidade

- Somente provider configurado pelo usuário recebe conteúdo.
- Enviar somente o contexto selecionado pelo Context Composer e autorizado pelo egress policy.
- Nunca mandar segredo, token, environment, arquivos ou clipboard por conveniência.
- Não logar Authorization, URL com query secret, payload integral ou response sensível.
- Endpoint custom é default-deny até validação de origem/TLS/policy.
- Network retry só para request seguro/idempotente; não duplicar tool side effect.
- Rate limit respeita Retry-After quando confiável e budget finito.

## Cancelamento e erros

Cancelamento é best-effort quando provider não garante abort. Exibir cancellation requested até confirmação. Timeout em request de geração pode ter outcome unknown; não reportar como cancelado se provider pode ter continuado. Erros mapeiam para Authentication, Authorization, RateLimit, Network, Timeout, Provider, Validation, Cancelled e Internal.

## Testes de contrato futuros

Schema inválido, capability ausente, stream fora de ordem, EOF prematuro, cancelamento ignorado, timeout, quota, auth expirada, payload grande, endpoint TLS inválido, redaction de secret e provider que retorna tool call malformada.
