# Changelog do playbook

## 2.2.0 — 2027-01-01
- Auditoria documental transversal e correção de divergências entre decisões, ADRs, requisitos, arquitetura e registros de estado.
- Registro de DEC-013 (Ollama + Qwen3.5:2b, com seleção substituível) e DEC-014 (`CRED_PERSIST_LOCAL_MACHINE`) sem confundir aprovação com validação funcional.
- Correção dos prompts de entrada para não reiniciar pela M0001 quando o projeto já está em andamento.
- Separação entre IDs de decisões `DEC-*` e ADRs `ADR-CAPRI-*`; atualização dos índices e gates para a expansão P07.
- Registro da divergência entre DEC-004 (privado) e visibilidade pública observada no GitHub; nenhum ajuste de permissões ou visibilidade realizado.
- Identificação de divergência entre snapshots remotos e o progresso recente reportado; missões concluídas não foram reabertas.
- Nenhuma alteração de código, baseline 1.0 ou controle de segurança.

## 2.1.0
- Handoff obrigatório entre chats independentes, com uma missão por chat.
- Cápsula persistente de contexto, histórico de handoffs e template de transferência.
- NEXT_SESSION_PROMPT autocontido, integral e pronto para colar em novo chat.
- Prompt de retomada de missão incompleta/bloqueada.
- Regras permanentes e protocolos de sessão atualizados.

## 2.0.0
- Expansão de governança, mudança, privacidade, licenças, incidentes e qualidade.
- Requisitos, jornadas, arquitetura, contratos, dados, fluxos e threat model ampliados.
- 19 missões detalhadas com tarefas, entregáveis, critérios, testes e prompts.
- Compatibilidade Windows e GPUI pré-1.0 documentadas como riscos.
- Progresso, evidência, testes e revisão humana formalizados.

## 1.0.0
- Primeira versão do playbook documental.