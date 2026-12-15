# Decisões de produto pendentes — M0002

Este registro contém propostas e perguntas que ainda não foram aprovadas. Não é fonte de autorização para implementar opções. A fonte canônica de decisões aprovadas continua `01_GOVERNANCE/DECISION_LOG.md`.

| ID | Tema | Proposta conservadora | Estado atual | Responsável | Próximo passo |
|---|---|---|---|---|---|
| PD-M0002-01 | Providers/models da 1.0 | Selecionar pelo menos um provider/model real; começar com um par, ampliar apenas após contrato, custo, privacidade e manutenção verificados. Não fixar vendor sem aprovação. | OPEN — proposta | Usuário/produto; evidência técnica em M0007 | Escolher lista nominal; M0007 verificar docs/API/capabilities e datar contract test |
| PD-M0002-02 | Histórico e storage | Dados de conversa locais, sem sync automático; segredos separados em storage seguro do SO. M0003 decide banco, criptografia, paths, backup, retenção e exclusão física/lógica. | OPEN — mecanismo pendente | Usuário aprova política; M0003 arquitetura | Aprovar política de retenção/remoção; M0003 comparar alternativas e testar recuperação |
| PD-M0002-03 | Tools nativas da 1.0 | Começar por um conjunto pequeno e declarativo; nenhuma tool de shell arbitrário por padrão. | OPEN — catálogo pendente | Usuário/produto; M0009 | Listar ferramentas iniciais e cada side effect; definir ACs e classes de risco |
| PD-M0002-04 | Execução de Skills | Import/list/inspect sem execução. Habilitar somente chamadas a capabilities/tools registradas; scripts arbitrários fora do padrão. | PROPOSTA para baseline | Usuário/produto; M0010 | Aprovar limite funcional; M0010 provar isolamento antes de qualquer execução de script |
| PD-M0002-05 | Browser/MCP | Desligado por padrão; servidor configurado individualmente; tools/resources enumerados; permissões limitadas e revogáveis. | PROPOSTA para baseline | Usuário/produto; M0012 | Confirmar primeiro subset/protocolo e servidor de teste; validar segurança e termos |
| PD-M0002-06 | Computer Use | OBSERVE read-only + ASSISTED_ACTION individual com preview/approval/pós-condição. AUTOMATION_SESSION fora da 1.0 por padrão. | PROPOSTA alinhada às regras atuais | Usuário/produto; M0013/M0014 | Aprovar inclusão dos dois modos e manter sessão autônoma excluída |
| PD-M0002-07 | Voz/avatar | Proposta: DEFER para reduzir superfície, custo e risco de privacidade/consentimento; manter decisão formal em M0016. | OPEN — decisão obrigatória | Usuário/produto; M0016 | Decidir INCLUDE/DEFER por ADR; se DEFER, abrir CR para tratar impacto na DAG/gate |
| PD-M0002-08 | Instalação e formato do pacote | Instalação é Must; formato (MSIX/instalador tradicional/portátil) é decisão de M0018 após prova de compatibilidade. | OPEN — mecanismo pendente | Usuário/produto; M0018 | Comparar opções, assinatura, SmartScreen, upgrade, rollback e uninstall |
| PD-M0002-09 | Atualização automática | Proposta: não incluir updater automático na primeira 1.0; publicar artefatos identificáveis e instrução de atualização manual. | OPEN — aprovação pendente | Usuário/produto; M0018 | Aprovar proposta ou pedir CR; M0018 avaliar origem, assinatura e rollback |
| PD-M0002-10 | Windows 10 lifecycle | Preservar compatibilidade Windows 10 22H2 x64 (DEC-006), sem prometer suporte de segurança; Windows 11 x64 recomendado; release deve informar lifecycle/ESU e obter aceitação de risco. | Risco explicitado; política de release pendente | Usuário/produto; M0004/M0017/M0018 | Confirmar postura comercial/suporte antes do GO/NO-GO |
| PD-M0002-11 | ARM64 | Fora da matriz automática da 1.0; só incluir com CR, builds e testes próprios. | PROPOSTA | Usuário/produto | Manter em backlog ou autorizar estudo dedicado |
| PD-M0002-12 | Export/import de conversas | Import/export geral não bloqueia 1.0; diagnóstico sanitizado fica Should. | PROPOSTA | Usuário/produto; M0008/M0015 | Confirmar necessidade após histórico básico; definir formato e threat review |
| PD-M0002-13 | Telemetria | Sem telemetria de conteúdo por padrão; coleta opt-in só após finalidade, minimização, retenção e CR aprovados. | PROPOSTA | Usuário/produto; M0015/M0017 | Manter em backlog até política de privacidade aprovada |

## Regra de encerramento

- Proposta não equivale a decisão.
- Decisão que altere Must, plataforma, sync, coleta, credenciais, autonomia ou release exige registro formal em DECISION_LOG/ADR e CR quando aplicável.
- Missões futuras só podem implementar escolhas aprovadas; em caso de pendência crítica, devem bloquear o subescopo afetado e registrar evidência.
