# Backlog controlado

Este arquivo recebe melhorias descobertas fora da missão ativa. Não é autorização para execução imediata. Itens que afetam a baseline são ligados ao registro `02_PRODUCT/OPEN_PRODUCT_DECISIONS.md`.

| ID | Item | Origem | Valor | Risco/dependência | Prioridade | Estado |
|---|---|---|---|---|---|---|
| B-001 | Completar o par inicial Ollama/Qwen3.5:2b, configuração tipada, UI de Providers e catálogo/troca validada | M0002 / PD-M0002-01 / DEC-013 | Alto | Compatibilidade do provider, capabilities por modelo e política de egress; M0007 | Must implementation | Backend inicial e probes implementados na PR #15; CI live, configuração persistente, UI e validação final OPEN |
| B-002 | Fixar wrapper/versão SQLite e decidir criptografia adicional, retenção, backup e exclusão | M0002 / PD-M0002-02; ADR-CAPRI-012 | Alto | privacidade/perda de dados; M0004/M0008 | Must decision | SQLite selecionado; wrapper/version pin em M0004; políticas de retenção/criptografia/backup aguardam decisão do responsável de produto |
| B-003 | Escolher catálogo inicial de tools nativas e side effects | M0002 / PD-M0002-03 | Alto | permissões/risco; M0009 | Must decision | OPEN — catálogo pendente |
| B-004 | Decidir execução de scripts em Skills | M0002 / PD-M0002-04 | Alto | sandbox/supply chain; M0010 | Must decision | OPEN — proposta restritiva aguardando aprovação |
| B-005 | Confirmar subset browser/MCP, Computer Use, voz/avatar, instalação/update, Windows, ARM64, export/import e telemetria | M0002 / PD-M0002-05..13 | Alto | segurança/custo/privacidade/suporte e impacto na DAG | Must decisions por tema | OPEN — ver OPEN_PRODUCT_DECISIONS.md |

## Regras

Todo item precisa de motivo, impacto, dependência e critério de inclusão. Itens não entram em missão ativa sem priorização e aprovação quando alterarem baseline. Backlog não substitui aprovação de CR/ADR.
