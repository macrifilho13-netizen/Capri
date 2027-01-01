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
| M0007-R1 | Adapter ou seleção pode ficar acoplado ao Qwen3.5:2b e impedir troca futura | Média | Alto | CI #252 comprovou catálogo Ollama live, capabilities do Qwen3.5:2b, troca para qwen3.5:0.8b, snapshot imutável e inferência real; a UI persiste a preferência sem ativação automática. | MITIGATED — núcleo verificado |
| M0007-R2 | Persistência local selecionada pode não ser aplicada ou persistir incorretamente em todos os cenários Windows aprovados | Média | Alto | CI #252 comprovou gravação, recuperação em processo separado com novo token de logon do mesmo SID e exclusão. Outro SID, reinício completo, perfil ausente e falhas específicas continuam pendentes. | MITIGATED — matriz incompleta |
| M0007-R3 | Endpoint custom/local pode expor dados a host indevido | Média | Crítico | Loopback-only para adapter local; HTTPS/origin guard para remoto; custom deny-by-default | OPEN |
| M0007-R4 | Capabilities/cancelamento/rate limits variam por modelo e versão | Alta | Alto | Discover/test por par endpoint/model/version; unknown = unsupported | OPEN |
| M0007-R5 | Repositório de configuração pode seguir reparse points/junctions ou sofrer troca de caminho entre verificação e uso; hard links ainda não estão cobertos | Média | Alto | Corrigir para handles fixos; validar atributos `FILE_ATTRIBUTE_REPARSE_POINT`, identidade e link count no handle; share mode deve impedir a corrida rename/remove. Candidato `bcode_confined_fs 0.0.1-alpha.1` não adotado: MPL-2.0/alpha e `SHARE_ALL` inclui FILE_SHARE_DELETE; testes upstream não provam a matriz adversarial Capri. Manter testes Windows obrigatórios. | OPEN — bloqueia AC-02/AC-03 |
