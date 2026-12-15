# Arquitetura de Computer Use — M0003

## Modos aprovados

- OBSERVE: somente captura/inspeção. Não envia teclado/mouse, Invoke, Select, SetValue ou qualquer mutação.
- ASSISTED_ACTION: uma operação por vez, alvo inequívoco, preview, approval vinculado e verificação de pós-condição.
- AUTOMATION_SESSION: fora do padrão 1.0. Qualquer inclusão requer CR e aprovação separada.

## Stages

1. Enumerar janelas/processos dentro do scope permitido.
2. Capturar observação mínima; evitar reter screenshots.
3. Obter árvore UI Automation e patterns suportados via worker COM MTA.
4. Resolver alvo e construir locator com fingerprint (PID/process start, window identity, runtime ID/properties e timestamp).
5. Modelo pode sugerir ação; sugestão não é autorização.
6. Policy avalia mode, actor, target, action type, data exposure e risk.
7. UI apresenta preview textual do alvo e efeito; usuário confirma a operação exata.
8. Dispatcher revalida target/locator/version e consome approval single-use.
9. Worker executa uma operação via método semântico preferencial; coordenada absoluta somente quando não existir alvo semântico e com aprovação explícita.
10. Confirmar pós-condição observada; divergência/ausência gera UNKNOWN e interrompe qualquer sequência.

## Contratos

WindowSnapshot, AccessibilitySnapshot, ElementLocator, ObservationRequest, ActionProposal, ActionPreview, ApprovalRef, ActionResult, PostconditionResult e KillSwitchState.

Objetos COM brutos permanecem no worker. UI/Application recebem snapshots serializados sem handle/ponteiro COM.

## Segurança

- Target ambíguo/stale bloqueia.
- Não operar UAC, secure desktop, tela de credenciais ou controles de segurança para contornar autorização.
- Não preencher password/secret fields sem escopo e consentimento contextual explícitos.
- Não executar sequência em lote; uma ação por approval.
- Após timeout com resultado incerto, não repetir; retornar controle ao usuário.
- Kill switch, indicador visível e audit metadata são obrigatórios.

## Limites e testes

M0013 valida OBSERVE read-only, captura e acessibilidade em OS real. M0014 valida ASSISTED_ACTION com alvos, preview, approval, pós-condição e kill switch. Nenhum teste real foi executado em M0003.
