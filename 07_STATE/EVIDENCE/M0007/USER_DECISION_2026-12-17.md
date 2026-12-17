# Evidência de decisão do usuário — M0007 / 2026-12-17

**Decisão:** DEC-013  
**Data:** 2026-12-17 (America/Sao_Paulo)  
**Solicitante/aprovador:** usuário responsável pelo produto Capri.

## Texto de aprovação recebido

> “Eu aprovo, mas como eu disse quero que o sistema possa mudar o modelo carregado depois.”

O contexto imediato era a pergunta de aprovação do par inicial **Ollama local + Qwen3.5:2b**. Portanto, o par está aprovado como ponto de partida, condicionado à capacidade futura de trocar o modelo.

## Decisão registrada

1. Ollama local + Qwen3.5:2b é o primeiro par provider/model a implementar e validar na Capri 1.0.
2. O Qwen3.5:2b não é exclusivo, permanente nem hardcoded.
3. Capri deve enumerar modelos disponíveis no provider, permitir selecionar outro modelo instalado e validar o destino antes de ativá-lo.
4. A troca é atômica. Em falha, a seleção anterior permanece ativa.
5. A seleção nova vale para requisições futuras; uma requisição em curso mantém seu snapshot provider/model/configuração.
6. Não fazer download/instalação automática de modelos nem conectar providers remotos sem decisões próprias.

## Separação entre decisão e evidência técnica

Esta aprovação não prova que a integração funciona. AC-M0007-01 a AC-M0007-06 permanecem NOT_VERIFIED até implementação e testes. A verificação real deverá confirmar a versão do Ollama, o modelo instalado e capabilities efetivas.

## Decisão ainda necessária

A escolha de CREDENTIALW.Persist em ADR-CAPRI-013 não foi feita por esta aprovação e continua OPEN.
