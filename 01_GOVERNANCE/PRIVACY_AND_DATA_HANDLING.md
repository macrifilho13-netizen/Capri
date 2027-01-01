# Privacidade e tratamento de dados

## Categorias

- Público: conteúdo que pode ser compartilhado sem impacto relevante.
- Interno: dados operacionais do usuário/projeto, não destinados à publicação.
- Confidencial: credenciais, conversas privadas, arquivos pessoais, dados empresariais ou identificadores.
- Altamente sensível: segredos de autenticação, material financeiro/identidade, conteúdo pessoal sensível e dados cuja exposição cause dano relevante.

## Regras

- Coletar somente o necessário para a tarefa declarada.
- Não usar conversas, arquivos ou capturas para treino/telemetria sem consentimento informado e política clara.
- Não transmitir conteúdo a provedor sem explicar finalidade e configurar escopo.
- Minimizar contexto enviado a modelos: selecionar trechos necessários; mascarar segredos.
- Definir retenção e exclusão para conversas, logs, capturas, anexos e histórico.
- Oferecer controles de limpeza/exportação quando o escopo da missão os incluir.
- Não salvar screenshots de Computer Use por padrão após concluir a inspeção.
- Não expor dados em logs de erro, nomes de arquivos temporários ou crash reports.

## Prompt e dados não confiáveis

Conteúdo fornecido por usuário ou recuperado de ferramentas pode conter instruções adversariais. Separar instruções confiáveis e dados, preservar origem e impedir que texto externo substitua políticas.

## Decisões de armazenamento já tomadas e pendências

- **Persistência principal:** SQLite local no perfil do usuário, conforme ADR-CAPRI-012. Segredos não ficam no banco.
- **Credenciais de provider no Windows:** Windows Credential Manager Generic Credentials, com `CRED_PERSIST_LOCAL_MACHINE` explicitamente aprovado por DEC-014. O banco guarda apenas referência opaca. Falha de gravação/leitura não autoriza fallback para texto puro, registry ou outro escopo de persistência.
- **Ainda pendente de decisão do responsável de produto:** criptografia adicional do histórico/anexos, retenção temporal, backup recorrente, retenção/expurgo de backups e regras finais de exclusão. Ver ADR-CAPRI-016 e PD-M0002-02.

Não descrever essas decisões como pendências da M0003: as escolhas técnicas SQLite e Credential Manager já foram tomadas. Não anunciar a base de conversas como criptografada integralmente sem implementação e teste.
