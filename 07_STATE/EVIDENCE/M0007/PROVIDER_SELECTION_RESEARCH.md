# M0007 — Pesquisa preliminar de seleção de provider/model

**Data de consulta:** 2026-12-17.  
**Estado:** pesquisa técnica; nenhuma opção foi aprovada.  
**Decisão de produto relacionada:** PD-M0002-01.

## Candidato local — Ollama + Qwen3.5:2b

A API oficial do Ollama documenta `POST /api/chat` para conversas e transmissão incremental de respostas; o formato de streaming é uma sequência de objetos JSON e pode ser desativado com `stream:false`. A API inclui `model`, `messages` e opções/capabilities por modelo. Fonte: https://docs.ollama.com/api/chat e https://github.com/ollama/ollama/blob/main/docs/api.md.

O catálogo oficial de modelos do Ollama lista `qwen3.5:2b`, com aproximadamente 2,7–3,1 GB de artefato e indica a família como texto/imagem, com janela de contexto publicada de 256K. Isso descreve o catálogo, não o desempenho no hardware Capri nem as capacidades efetivamente presentes na versão local. Fonte: https://ollama.com/library/qwen3.5.

**Vantagens para a primeira integração:**
- execução local; não exige API key para o endpoint local padrão;
- reduz a necessidade de transmissão de conteúdo para um serviço externo;
- API de chat com streaming para começar o fluxo do Provider Gateway;
- modelo pequeno o bastante para ser um candidato inicial de baixo custo de download relativo à família.

**Limites e verificações obrigatórias:**
- confirmar instalação/versão do Ollama e presença da tag exata no host Windows usado para integração real;
- confirmar loopback, porta, processo proprietário e TLS/origem; não aceitar endpoint LAN/custom por padrão;
- verificar capacidade do modelo exato por consulta de metadados e testes, sem inferir tool calling, structured output, visão ou cancelamento pelo nome/família;
- não declarar o par suportado até executar contrato positivo/negativo e teste real;
- a janela de contexto publicada pelo catálogo não deve ser tratada como limite efetivo da execução sem consulta à revisão real.

## Alternativa remota — OpenAI Responses API

A documentação oficial da OpenAI descreve streaming Responses via Server-Sent Events e a referência da API expõe operação de cancelamento `POST /responses/{response_id}/cancel`. Fontes: https://developers.openai.com/api/docs/guides/streaming-responses e https://developers.openai.com/api/reference/python/resources/responses.

Essa opção exigiria decisão sobre modelo nominal, custo, conta/API key, região/termos e dados autorizados para egress. Chaves só podem ser inseridas por fluxo seguro da aplicação e resolvidas dentro do adapter; nunca devem ser coladas no chat ou gravadas em arquivo.

## Credenciais — subdecisão ADR-CAPRI-013

Microsoft documenta:
- `CRED_PERSIST_SESSION`: disponível durante a sessão de logon atual; desaparece após logoff/login.
- `CRED_PERSIST_LOCAL_MACHINE`: disponível em logons subsequentes do mesmo usuário no mesmo computador.
- `CRED_PERSIST_ENTERPRISE`: pode acompanhar o usuário para outros computadores se o perfil suportar roaming.
- `CredentialBlob`: máximo de 5 × 512 bytes = 2.560 bytes.

Fonte oficial: https://learn.microsoft.com/en-us/windows/win32/api/wincred/ns-wincred-credentialw.

**Proposta de engenharia:** avaliar `CRED_PERSIST_LOCAL_MACHINE` para uma aplicação desktop local de uso recorrente: não expira ao encerrar sessão, fica associada ao mesmo usuário/computador e não pretende roaming. Ainda requer aprovação do responsável antes de ser fixada. SESSION é mais restritiva/efêmera; ENTERPRISE amplia escopo potencialmente entre computadores e não deve ser escolhido automaticamente.

Um wrapper Rust consultado, `windows-native-keyring-store 1.1.0`, declara suporte explícito aos três modos, mas seu default é ENTERPRISE e a documentação alerta sobre concorrência entre operações de um mesmo item. Não usar seu default. Fazer review de versão/licença/API, passar persistência explicitamente e serializar acesso por referência se essa dependência for aprovada. Fonte: https://docs.rs/windows-native-keyring-store/latest/windows_native_keyring_store/.

## Recomendação ainda não aprovada

Para a menor primeira integração local, a recomendação técnica preliminar é **Ollama + Qwen3.5:2b**, desde que o responsável confirme que deseja o provider local como par mínimo da 1.0. Separadamente, propor `CRED_PERSIST_LOCAL_MACHINE` para segredos externos futuros. Essas duas decisões continuam pendentes; este documento não as transforma em aprovação.
