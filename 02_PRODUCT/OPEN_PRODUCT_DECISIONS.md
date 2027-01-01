# Decisões de produto e detalhamentos pendentes após aprovação da baseline

A baseline `CAPRI-1.0-RB-0.1` foi aprovada em 2026-12-14 (DEC-012). Este registro não reabre o escopo aprovado; acompanha escolhas nominais/técnicas ainda necessárias para implementar seus requisitos. Os limites aprovados na baseline prevalecem.

| ID | Tema | Limite já aprovado na baseline | Decisão/detalhe ainda pendente | Responsável | Próximo passo |
|---|---|---|---|---|---|
| PD-M0002-01 | Providers/models da 1.0 | Pelo menos um par real, enumerado e testado; capabilities não presumidas. | **Par inicial aprovado por DEC-013: Ollama local + Qwen3.5:2b.** A Capri deve enumerar modelos disponíveis, permitir trocar o modelo ativo após validação e manter o adapter independente do identificador Qwen. Providers remotos e seus termos/custos/egress permanecem fora da aprovação atual. | Usuário aprovou o par inicial; M0007 implementa/verifica | Implementar catálogo/seleção genéricos para Ollama, validar troca e capabilities por modelo; não fixar Qwen no código nem baixar modelos automaticamente. |
| PD-M0002-02 | Histórico e storage | Histórico local por padrão; sem sync automático; segredos separados. SQLite foi selecionado como engine de referência em ADR-CAPRI-012; segredo por referência opaca no Credential Manager em ADR-CAPRI-013. | Wrapper crate e versão runtime verificadas em M0004; criptografia adicional do histórico, retenção temporal, backup recorrente, retenção/expurgo de backups e política final de exclusão continuam abertos. | Usuário aprova política; engenharia/M0004 fixa wrapper e versão | Não implementar full-database encryption, expurgo temporal ou backup recorrente sem decisão explícita; M0004 auditar versão/wrapper/licença. |
| PD-M0002-03 | Tools nativas | Registry, schemas, classes de risco e policy obrigatórios; shell irrestrito não incluído por padrão. | Catálogo inicial de tools e side effects de cada ferramenta. | Usuário/produto; M0009 | Propor lista mínima, classificar risco/dados e obter aprovação antes de executar. |
| PD-M0002-04 | Scripts em Skills | **Decidido pela baseline:** importar/listar/inspecionar não executa; scripts arbitrários não são permitidos por padrão. | Qualquer exceção para execução de scripts exige CR, sandbox demonstrada e aprovação específica; não faz parte do caminho padrão da 1.0. | Usuário/produto; M0010 se CR autorizada | Não implementar execução de scripts sem CR e aprovação. |
| PD-M0002-05 | Browser/MCP | **Limite aprovado:** integrações desabilitadas por padrão, configuradas individualmente, com escopos/tools revisados e revogação. | Transportes, protocolo/subconjunto, servidores de teste e capabilities nominais. | Arquitetura/M0012; aprovação do usuário para escopo externo | M0012 verificar docs oficiais, segurança e contrato do subset autorizado. |
| PD-M0002-06 | Computer Use | **Limite aprovado:** OBSERVE read-only e ASSISTED_ACTION de uma ação por vez, com alvo, preview, aprovação e pós-condição; AUTOMATION_SESSION excluída por padrão. | APIs e contratos Windows/GPUI/UI Automation, limites de ação, testes reais e kill switch. | Arquitetura/M0013/M0014 | Detalhar e validar nos limites aprovados; mudança de autonomia requer CR. |
| PD-M0002-07 | Voz/avatar | A baseline exige decisão formal INCLUDE ou DEFER antes do release; não declara recurso entregue. | Decidir INCLUDE/DEFER após análise de custo, privacidade, consentimento e dependências. | Usuário/produto; M0016 | M0016 preparar alternativas e ADR para decisão expressa. |
| PD-M0002-08 | Instalação e formato do pacote | Instalação, desinstalação e artefatos verificáveis são Must. | Escolher MSIX, instalador tradicional ou pacote portátil com base em testes. | Arquitetura/Release; M0018 | Comparar assinatura, SmartScreen, permissões, upgrade/rollback e uninstall. |
| PD-M0002-09 | Atualização automática | Updater automático não é Must; está em Could/backlog. | Decidir se será incluído como recurso opcional da 1.0 ou adiado. | Usuário/produto; M0018 | Avaliar origem, assinatura, rollback e custo; exigir CR se alterar baseline. |
| PD-M0002-10 | Windows 10 lifecycle | Windows 10 22H2 x64 é matriz-base de compatibilidade; Windows 11 x64 é secundário; lifecycle deve ser comunicado. | Aceitação do risco residual e texto comercial/suporte para release; ESU/LTSC por edição. | Usuário/produto; M0004/M0017/M0018 | Registrar decisão/risco no GO/NO-GO; nunca equiparar compatibilidade a segurança. |
| PD-M0002-11 | ARM64 | **Decidido pela baseline:** ARM64 está fora da matriz automática da 1.0. | Somente reconsiderar mediante CR, build e testes específicos. | Usuário/produto | Manter excluído; abrir CR caso surja requisito concreto. |
| PD-M0002-12 | Export/import de conversas | Export diagnóstico sanitizado é Should; import/export geral não é Must. | Formato, escopo e UX caso prioridade seja elevada. | Produto; M0008/M0015 | Manter em backlog; qualquer promoção para Must exige CR. |
| PD-M0002-13 | Telemetria | **Limite aprovado:** telemetria de conteúdo desativada por padrão; qualquer opt-in precisa finalidade e consentimento. | Se haverá coleta opt-in de métricas não-content, retenção, controles e consentimento. | Produto; M0015/M0017 | Manter desligada; não transmitir dados sem decisão/CR e configuração explícitas. |

## Interpretação da decisão PD-M0002-01 após DEC-013

Ollama + Qwen3.5:2b é o primeiro par aprovado, não uma limitação do produto a esse único modelo. A mudança do modelo selecionado faz parte da experiência prevista: listar modelos disponíveis, validar o destino, preservar o selecionado atual em caso de falha e aplicar a nova seleção somente às requisições iniciadas após a troca. Requisições em andamento mantêm seu snapshot de modelo. A decisão não autoriza download automático nem providers remotos.

## Proposta P07 — Kaggle como ambiente externo de computação

| ID | Tema | Estado/limite proposto | Decisão/detalhe pendente | Responsável | Próximo passo |
|---|---|---|---|---|---|
| PD-P07-01 | Kaggle Notebooks como compute provider por jobs | **PROPOSTA, não aprovada para uso operacional.** Identificar Kaggle Notebooks como ambiente externo para execução de notebooks/jobs de IA e computação; não como API de inferência, Colab ou servidor permanente. | Confirmar elegibilidade da conta, termos, autenticação, egress, quota/accelerators, persistência, segurança do notebook e forma de integração. Não autoriza envio de dados nem execução remota antes de CR e M0023. | Usuário/produto; P07/M0023 | Após M0019, revisar fontes oficiais, aprovar CR de egress/execução e implementar adapter de jobs separado do Provider Gateway. |

A identificação do Kaggle corrige a referência de planejamento: o serviço desejado para computação externa é **Kaggle Notebooks**. Esta proposta não equivale à aprovação de credenciais, upload de arquivos, execução em conta remota ou tratamento de dados. A missão M0023 contém o escopo técnico e os gates.

## Regra de execução

- A baseline aprovada é a autoridade para o escopo Must/Should/Could e os limites de segurança/privacidade.
- Itens indicados como “decidido pela baseline” não precisam de nova aprovação para permanecer nesse limite; exceções exigem Change Request.
- Detalhes de implementação podem ser decididos nas missões atribuídas, desde que não mudem comportamento/escopo, dados transmitidos, permissões ou risco residual.
- Decisões que alterem Must, plataforma, sync, coleta, credenciais, autonomia ou release exigem registro formal em DECISION_LOG/ADR e CR quando aplicável.
- Missões futuras devem bloquear apenas o subescopo cuja escolha crítica ainda não esteja tomada; não podem presumir opção ou executar integração externa sem aprovação.
