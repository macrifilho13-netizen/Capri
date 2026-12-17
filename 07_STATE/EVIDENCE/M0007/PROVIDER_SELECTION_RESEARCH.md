# M0007 — Pesquisa preliminar de seleção de provider/model

**Data de consulta:** 2026-12-17.  
**Estado:** pesquisa técnica; Ollama local + Qwen3.5:2b aprovado como primeiro par por DEC-013 em 2026-12-17.  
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

**Decisão aprovada (DEC-014):** usar `CRED_PERSIST_LOCAL_MACHINE` explicitamente. Segundo a Microsoft, a credencial persiste nas sessões de logon subsequentes do mesmo usuário no mesmo computador, mas não fica visível às sessões desse usuário em outros computadores. SESSION é limitado à sessão atual; ENTERPRISE amplia o escopo e não foi selecionado. A implementação deve falhar fechada se o valor solicitado não puder ser aplicado e nunca usar default do wrapper.

Um wrapper Rust consultado, `windows-native-keyring-store 1.1.0`, declara suporte explícito aos três modos, mas seu default é ENTERPRISE e a documentação alerta sobre concorrência entre operações de um mesmo item. Não usar seu default. Fazer review de versão/licença/API, passar persistência explicitamente e serializar acesso por referência se essa dependência for aprovada. Fonte: https://docs.rs/windows-native-keyring-store/latest/windows_native_keyring_store/.

## Decisão aprovada e implicações para a arquitetura

DEC-013 registra a aprovação explícita do usuário para **Ollama local + Qwen3.5:2b como primeiro par provider/model da Capri 1.0**. A aprovação não fixa o Qwen como único modelo. A Capri deve:
- enumerar modelos disponíveis no Ollama e permitir selecionar outro modelo instalado;
- manter o adapter genérico, passando o model ID/tag como dado de perfil, sem ramificações específicas do Qwen;
- validar configuração/disponibilidade/capabilities antes de ativar uma nova seleção;
- preservar o modelo anteriormente ativo se a troca falhar;
- aplicar a nova seleção às próximas requisições, mantendo as requisições em andamento vinculadas ao seu snapshot original;
- não iniciar download/instalação de modelo implicitamente;
- verificar capabilities por modelo/revisão/endpoint, sem inferir capacidades pelo nome.

A aprovação atual não seleciona provider remoto, endpoint LAN/custom, política de egress cloud ou download automático. A política de persistência foi aprovada em DEC-014: `CRED_PERSIST_LOCAL_MACHINE`. A implementação e a matriz de testes ainda não foram concluídas.

A documentação de pesquisa não é evidência de integração funcional. O par só será declarado suportado após implementação e testes reais/contratuais definidos pelos ACs.
