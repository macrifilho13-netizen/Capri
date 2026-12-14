# Quadro de missões — estado inicial

| ID | Fase | Estado | Local % | Dependências | Observação |
|---|---|---:|---:|---|---|
| M0001 | P00 | READY | 0,0% | — | Read-only |
| M0002 | P00 | BLOCKED | 0,0% | M0001 | Requisitos |
| M0003 | P00 | BLOCKED | 0,0% | M0002 | Arquitetura |
| M0004 | P01 | BLOCKED | 0,0% | M0003 | Ambiente |
| M0005 | P01 | BLOCKED | 0,0% | M0004 | GPUI mínima |
| M0006 | P02 | BLOCKED | 0,0% | M0005 | Shell |
| M0007 | P02 | BLOCKED | 0,0% | M0005, M0003 | Providers |
| M0008 | P02 | BLOCKED | 0,0% | M0006, M0007 | Conversa |
| M0009 | P03 | BLOCKED | 0,0% | M0003, M0008 | Tools |
| M0010 | P03 | BLOCKED | 0,0% | M0009 | Skills |
| M0011 | P03 | BLOCKED | 0,0% | M0009, M0010 | Agents/tasks |
| M0012 | P03 | BLOCKED | 0,0% | M0009, M0011 | Browser/MCP |
| M0013 | P04 | BLOCKED | 0,0% | M0003, M0004, M0009 | Read-only desktop |
| M0014 | P04 | BLOCKED | 0,0% | M0013, M0011 | Ação controlada |
| M0015 | P04 | BLOCKED | 0,0% | M0006, M0011, M0013 | Painel |
| M0016 | P05 | BLOCKED | 0,0% | M0002, M0007, M0008 | Decisão voz/avatar |
| M0017 | P06 | BLOCKED | 0,0% | M0012, M0014, M0015, M0016 | QA/Security |
| M0018 | P06 | BLOCKED | 0,0% | M0004, M0005, M0017 | Distribuição |
| M0019 | P06 | BLOCKED | 0,0% | M0018 | Release |

## Regras

- Atualizar ao mudar estado/AC.
- Local % é calculado de AC, conforme `06_WORKFLOW/PROGRESS_RULES.md`.
- Global roadmap inicial: 0,0%; implementação funcional confirmada: 0,0%.
- Estados não são alterados apenas por estimativa.
- `DONE` deve incluir link/caminho de evidências e data/commit.
