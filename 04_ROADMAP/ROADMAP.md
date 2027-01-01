# Roadmap Capri 1.0

## Sequência e entregas

| Fase | Objetivo | Missões | Gate de saída |
|---|---|---|---|
| P00 Descoberta | estado real, requisitos e arquitetura | M0001–M0003 | G0, G1 e G2 aprovados |
| P01 Fundação | ambiente reprodutível e app GPUI mínima | M0004–M0005 | G3 build/test reproduzível |
| P02 Núcleo | shell, providers, conversa e histórico | M0006–M0008 | G4 fluxo básico utilizável |
| P03 Extensibilidade | tools, Skills, agents, browser/MCP | M0009–M0012 | G5 capacidades com contratos/policy |
| P04 Controle | Computer Use e painel integrado | M0013–M0015 | G6 observação/ação limitada e operacional |
| P05 Experiência ampliada | decisão voz/avatar | M0016 | decisão aprovada e impactos tratados |
| P06 Qualidade e release | auditoria, instalação e 1.0 | M0017–M0019 | G7–G9 aprovados |

## Princípios de planejamento

- A DAG é soberana em relação à ordem textual.
- Gate não é liberado por calendário nem por quantidade de commits.
- Funcionalidade dependente de credencial/provedor pode ter teste fake determinístico, mas deve possuir teste de integração real documentado quando a capacidade real fizer parte da release.
- M0001 read-only. Nenhuma implementação anterior à conclusão do diagnóstico.
- M0016 deve decidir `INCLUDE` ou `DEFER`; se `DEFER`, registrar formalmente que o recurso não faz parte da 1.0 e remover somente sua dependência de gate mediante CR aprovado, não fingir que existe.

## Caminho crítico

M0001 → M0002 → M0003 → M0004 → M0005 → M0006/M0007 → M0008 → M0009 → M0010 → M0011 → M0012/M0014/M0015 → M0017 → M0018 → M0019. Computer Use read-only M0013 pode evoluir em paralelo quando as dependências forem concluídas; dependências da DAG prevalecem.

## Controle de progresso

Progresso documental por missão e progresso funcional do produto devem permanecer separados. M0001–M0003 podem avançar governança/planejamento sem aumentar artificialmente a porcentagem de implementação de funcionalidades.

## P07 — Expansão operacional pós-1.0 (proposta)

Esta fase é adicional à release 1.0. Não altera retroativamente a baseline, DEC-013, escopo de M0014 ou estados já registrados. Sua ativação exige priorização e, quando houver mudança de egress/autonomia/segurança, Change Request aprovada.

| Missão | Objetivo | Dependências | Gate específico |
|---|---|---|---|
| M0020 | Provedores remotos, function calling e avaliação dos serviços Google | M0007, M0008, M0009, M0011, M0017, M0019 | Tool calls remotas passam pelo Runtime local; termos, dados, quotas e custos verificados; continuidade local comprovada |
| M0021 | Ferramentas nativas de arquivos, workspace e sistema Windows | M0009, M0011, M0013, M0014, M0017, M0019 | Grants por recurso/operação, acesso amplo escolhido pelo usuário, proteção contra traversal/reparse/TOCTOU e receipts verificáveis |
| M0022 | Perfis de autonomia e workflows autônomos controlados | M0011, M0014, M0015, M0017, M0019, M0020, M0021 + CR aprovado | LOW_RISK automático dentro de grant; SENSITIVE/DESTRUCTIVE sujeitos a approval; kill switch, budgets e audit aprovados |
| **M0023** | **Execução remota de IA e workloads pelo Kaggle Notebooks** | **M0011, M0017, M0019, M0021 + CR de egress** | **Kaggle como executor de jobs versionados; quota/accelerator verificados dinamicamente; manifest, approval, outputs e proveniência validados** |

### Restrições transversais da P07

- Runtime local é a única ponte entre modelo e computador. Requisições remotas são iniciadas pela Capri; nenhum endpoint local público/túnel é exigido para function calling.
- Registry, Policy Engine e Effect Dispatcher existentes são reutilizados; providers apenas traduzem chamadas para o contrato comum.
- Nenhuma execução arbitrária de scripts, shell ou código sugerido por modelo.
- Free tier, paid tier, créditos temporários e ambientes de computação são categorias distintas. Termos e limites devem ser verificados novamente em cada missão.
- Colab gratuito não pode ser usado como worker distribuído, controle remoto ou runtime persistente contrário às restrições oficiais.
- Kaggle Notebooks é o serviço explicitamente planejado para executar jobs externos de IA/computação (M0023); não é Gemini API, Colab, endpoint de chat, servidor always-on ou acesso remoto ao PC. O adapter deve consultar quotas e aceleradores atuais, nunca fixar horas/GPU/TPU como garantia.
- M0023 mantém o núcleo Rust; qualquer uso da CLI oficial deve ser isolado, versionado e chamado com argumentos estruturados. Não adicionar Python ao Domain/Application Core nem recorrer a APIs não documentadas.
- Não contratar VM/servidor GPU ou computação alugada; essa opção permanece fora do escopo.
- M0022 não pode ser iniciada até aprovação explícita do CR de autonomia. A aprovação de provider remoto não concede acesso irrestrito a arquivos.
- Workflows que usem Kaggle dependem de M0023 concluída e de grant/approval separado para cada job e input; selecionar perfil autônomo não concede egress automaticamente.
