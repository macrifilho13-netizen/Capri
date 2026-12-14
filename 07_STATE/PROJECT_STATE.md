# Estado persistente do projeto Capri

**Versão do playbook:** 2.1.0  
**Data de atualização:** baseline documental 2.0.0  
**Fase ativa:** P00 — Descoberta e controle  
**Missão ativa:** M0001 — Inspeção do repositório e diagnóstico inicial  
**Estado:** READY  
**Implementação funcional confirmada:** 0,0% (nenhuma evidência de implementação foi fornecida por este playbook)  
**Estado de acesso GitHub:** não confirmado nesta sessão.

## Decisões vigentes

- Produto desktop Capri.
- Rust + GPUI.
- ChatGPT no navegador como interface de desenvolvimento.
- GitHub privado; integração direta quando conectada/autorizada; branch por missão; PR; merge com aprovação humana.
- Windows 10 22H2 como alvo-base de compatibilidade e Windows 11 como alvo secundário.
- Painel próprio de desenvolvimento/operação integrado à Capri.
- Playbook exclusivamente Markdown; não existe software de gestão do plano.

## Estado do produto

| Área | Estado |
|---|---|
| Repositório real | Não inspecionado nesta versão documental |
| App GPUI | Não verificado |
| Providers | Não verificado |
| Conversa/histórico | Não verificado |
| Tools/Skills/agents | Não verificado |
| Browser/MCP | Não verificado |
| Computer Use | Não verificado |
| Painel | Requisito decidido; implementação não verificada |
| Voz/avatar | Decisão pendente em M0016 |
| Testes/CI | Não verificado |
| Distribuição | Não verificado |

## Bloqueios e riscos conhecidos

1. Localizar e inspecionar repositório real e confirmar acesso.
2. Verificar a edição/build do Windows de desenvolvimento e ambientes de teste.
3. Windows 10 22H2 perdeu suporte regular geral em 14/10/2025; definir posição de release/ESU/LTSC.
4. GPUI é pré-1.0; fixar revisão real e aceitar risco de breaking changes.
5. Requisitos funcionais ainda precisam de baseline aprovado em M0002.

## Próxima ação

Executar M0001 em read-only. Não modificar arquivos do produto, não criar branch, commit, push ou PR nesta missão.

## Histórico

| Versão/data | Alteração | Evidência |
|---|---|---|
| Playbook 1.0.0 | Primeira base documental | Histórico do playbook |
| Playbook 2.1.0 | Expansão e detalhamento documental; produto ainda não validado | Conteúdo deste pacote |

## Regra de continuidade

O usuário abre um chat novo após cada missão. Consulte `CURRENT_CONTEXT.md` e `HANDOFFS/`; ao encerrar, gere novo handoff e prompt integral em `09_PROMPTS/NEXT_SESSION_PROMPT.md`.
