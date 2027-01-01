# Registro de riscos vivo — Capri / M0007

| ID | Risco | Prob. | Impacto | Mitigação | Estado |
|---|---|---|---|---|---|
| R-001 | Working tree local do usuário não observável | Alta | Alto | Não afirmar estado local; obter fotografia antes de qualquer alteração local | OPEN |
| R-002 | Compatibilidade Windows 10 22H2 não demonstrada | Alta | Alto | Não declarar suporte Win10 sem executar matriz aprovada | OPEN |
| R-003 | GPUI pré-1.0 e APIs sujeitas a breaking changes | Média | Alto | Pins exatos, lockfile e CI | MITIGATED |
| R-004 | Prompt injection em provider/browser/Skill | Alta | Crítico | Separação instrução/dado e policy futura | OPEN |
| R-005 | Side effect não autorizado | Média | Crítico | Deny-by-default e aprovação backend | OPEN |
| R-006 | Exposição de credenciais/histórico | Média | Crítico | Secret storage e minimização | OPEN |
| R-007 | Computer Use atua no alvo errado | Média | Crítico | Resolver target, preview, aprovação e pós-condição | OPEN |
| R-008 | Storage/migração perde dados | Média | Alto | Transação, backup/restore e testes | OPEN |
| R-009 | Dependência/licença/supply chain incompatível | Média | Alto | Review, lockfile, audit e SBOM | OPEN |
| R-010 | Distribuição não confiável | Média | Alto | Provenance, hash/assinatura e rollback | OPEN |
| M0006-R1 | Compatibilidade fora do runner gráfico não comprovada | Média | Alto | Windows 11 ARM64/x64 emulado; Win10/x64 nativo pendentes | OPEN |
| M0006-R2 | Evidência de foco não equivale a teclado físico | Média | Médio | Mensagens Win32 documentadas; validação física/assistiva futura | OPEN |
| M0006-R3 | DPI físico limitado ao runner de 96 DPI | Média | Médio | Escala 1,5× simulada | OPEN |
| M0007-R1 | Adapter ou seleção pode ficar acoplado ao Qwen3.5:2b e impedir troca futura | Média | Alto | Backend usa IDs como dados de perfil, catálogo dinâmico, validação e snapshots; probe live e ligação da UI ainda pendentes | MITIGATED — validação pendente |
| M0007-R2 | Persistência local selecionada pode não ser aplicada ou persistir incorretamente em todos os cenários Windows aprovados | Média | Alto | Backend passa modificador Local em cada escrita e verifica metadata; probe entre tokens do mesmo SID e isolamento/restart ainda pendentes | MITIGATED — validação pendente |
| M0007-R3 | Endpoint custom/local pode expor dados a host indevido | Média | Crítico | Loopback-only para adapter local; HTTPS/origin guard para remoto; custom deny-by-default | OPEN |
| M0007-R4 | Capabilities/cancelamento/rate limits variam por modelo e versão | Alta | Alto | Discover/test por par endpoint/model/version; unknown = unsupported | OPEN |
| M0007-R5 | Repositório de configuração pode seguir reparse points/junctions ou sofrer troca de caminho entre verificação e uso; hard links ainda não estão cobertos | Média | Alto | Diretório com handle fixo e I/O relativo; rejeitar/validar reparse points; validar identidade e número de links; testes Windows de junction, hard link e corrida de rename/remove. Avaliar cap-std somente após revisão de API, dependências/licença/MSRV e CI. Ver comentário PR #15 review #6585542684. | OPEN — bloqueia AC-02/AC-03 |
