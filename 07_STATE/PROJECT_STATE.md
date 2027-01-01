# Estado persistente do projeto Capri

**Atualizado:** 2027-01-01 (America/Sao_Paulo)
**Estado do projeto:** RECONCILIATION_REQUIRED — o snapshot remoto disponível não está sincronizado com o progresso recente informado pelo usuário.
**Baseline funcional:** CAPRI-1.0-RB-0.1 — APPROVED por DEC-012.
**Playbook documental:** 2.2.0.

## Fotografia remota observada

| Referência | Estado observado |
|---|---|
| Repositório | macrifilho13-netizen/Capri |
| Visibilidade | **Público** (private: false) em 2027-01-01; diverge da DEC-004, que aprova repositório privado. |
| main | 0b805d71ac73e3bd6a1b22853a8bda08132be8f1 (snapshot de 2026-12-17). |
| Branch M0007 | mission/M0007-provider-lifecycle em 60afa4000f4c8c6853c9815bcb7792cc25d2241c. |
| PR #15 | Aberta, Draft, sem merge; M0007 descrita como IN_PROGRESS, 0/6 AC PASS no último estado persistido. |
| PR #16 | Aberta, Draft, sem merge; revisão documental e planejamento P07, sem código de produto. |
| Worktree local | NOT_VERIFIED — não estava acessível por esta sessão. |

A main remota está desatualizada em relação aos artefatos de M0007 e à revisão documental. A ausência de branches/PRs remotas de M0008–M0012 não demonstra que o trabalho local não exista.

## Progresso e evidências

- **M0001–M0006:** DONE conforme commits, PRs e evidências remotas registradas no repositório.
- **M0007:** último estado remoto observado é IN_PROGRESS. A branch M0007 registra adapter Ollama, catálogo/troca de modelos e SecretStore parcialmente implementados; validação live, configuração persistente e integração UI permaneciam pendentes naquele snapshot. Os seis ACs permaneciam NOT_VERIFIED.
- **M0008–M0012:** o contexto recente de trabalho informado pelo usuário registra avanço até M0012. Esta auditoria não conseguiu inspecionar a worktree/branch nem localizar referências remotas que comprovem o estado de cada missão. Status de repositório: NOT_VERIFIED / reconciliação necessária; **não reabrir nem reescrever os documentos históricos dessas missões**.
- **M0013–M0019:** estado atual não deve ser inferido a partir do quadro antigo; depende da confirmação da saída de M0012.
- **M0020–M0023:** propostas P07 pós-1.0; M0023 nomeia Kaggle Notebooks como executor de jobs, distinto da inferência remota M0020. Sem autorização de execução, upload ou egress nesta atualização.

## Decisões vigentes relevantes

- DEC-013: primeiro par aprovado é Ollama local + Qwen3.5:2b, com seleção substituível de outros modelos compatíveis; sem download automático, providers remotos, endpoints LAN/custom ou egress cloud autorizados por essa decisão.
- DEC-014: credenciais Windows usam explicitamente CRED_PERSIST_LOCAL_MACHINE; sem fallback SESSION/ENTERPRISE ou plaintext. A decisão não equivale a implementação testada.
- DEC-004: decisão aprovada de repositório privado; implementação observada diverge (repositório público). Nenhuma alteração de visibilidade foi executada.
- A baseline 1.0 e o Policy Engine/Effect Dispatcher únicos permanecem inalterados. Não foi relaxado nenhum controle de segurança.

## Riscos de estado e segurança

- R-011: divergência entre privacidade aprovada e visibilidade real pública.
- R-012: snapshots remotos antigos não refletem necessariamente o progresso local informado até M0012.
- O status de build, testes e runtime da Capri após a branch M0007 não foi revalidado nesta auditoria documental.
- Segredos, credenciais, dados pessoais e arquivos privados não devem ser adicionados ao repositório enquanto estiver público.
- Foram feitas buscas pontuais por padrões comuns de tokens/chaves no branch main; não surgiram correspondências evidentes nessas consultas. **Não foi executado secret scanning completo do histórico Git**; essa verificação e a rotação/revogação de qualquer credencial eventualmente exposta permanecem pendentes.

## Próximo passo obrigatório

1. Localizar o checkout/branch usado no trabalho mais recente; obter git status --short --branch, git rev-parse HEAD, histórico e refs remotas.
2. Conferir PRs, arquivos alterados e evidências de fechamento de M0007–M0012, sem repetir operações não idempotentes.
3. Reconciliar CURRENT_CONTEXT, MISSION_BOARD, INDEX e este arquivo com o estado comprovado.
4. Manter qualquer missão já concluída intacta; selecionar a próxima tarefa somente após validar a DAG.
5. Não fazer merge da PR #15 ou #16, nem alterar visibilidade/permissões do GitHub, sem aprovação humana específica.

**Nenhuma alteração de código, build ou teste do produto foi executada nesta atualização documental.**