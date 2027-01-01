# PROMPT DE CONTINUIDADE — CAPRI / M0007 EM ANDAMENTO

Repositório oficial: https://github.com/macrifilho13-netizen/Capri
Branch de missão: `mission/M0007-provider-lifecycle`
PR: #15 — Draft, aberta, sem merge.
Main observada: `0b805d71ac73e3bd6a1b22853a8bda08132be8f1`.
HEAD da branch observado nesta reconciliação: `86d3a461219178de348f48ec088d61b76a4e9ab6`.
HEAD testado pelo GitHub Actions run #252: `07c4f9b2b1d21c4f11308bd542e07c7932569726`.
Working tree local do usuário: NOT_VERIFIED (sessão utilizou GitHub API; não houve checkout local).
Data: 2027-01-01 (America/Sao_Paulo).

## Estado confirmado
- M0001–M0006: DONE; não reabrir.
- M0007: IN_PROGRESS; AC-01, AC-04, AC-05 e AC-06 PASS; AC-02/AC-03 NOT_VERIFIED; 4/6 PASS, 0 FAIL.
- M0008: BLOCKED até M0007 DONE; não iniciar.
- PR #15 é Draft e deve permanecer assim. PR #16 é uma revisão documental distinta; não mesclar nesta atividade.
- GitHub Actions run #252 (#53188391594): SUCCESS, 3/3 jobs, commit validado `07c4f9b2...`. Evidência `07_STATE/EVIDENCE/M0007/CI-RUN-252-2027-01-01.md`. Esse CI não cobre os vetores de M0007-R5.
- Repo está publicamente visível (`private:false`) apesar de DEC-004 exigir privado. Não mudar visibilidade/permissões sem instrução específica; não inserir dados privados/segredos.

## Decisões e invariantes
- Rust + GPUI; nenhuma migração de core para outra linguagem.
- `#![forbid(unsafe_code)]` nas crates Capri.
- Policy Engine é autoritativo, fail-closed / deny-by-default; não enfraquecer policy nem habilitar execução arbitrária de scripts.
- DEC-013: Ollama local + Qwen3.5:2b é o primeiro par selecionado, não o único modelo suportado. Sem download implícito.
- Troca de modelo validada; novas requisições recebem seleção nova e chamadas em curso mantêm snapshot imutável.
- DEC-014 / ADR-CAPRI-013: `CRED_PERSIST_LOCAL_MACHINE` explicitamente em cada gravação; nenhum fallback implícito, segredo nunca em config/log/export.
- Adapter Ollama local só loopback `127.0.0.1:11434`; sem LAN/proxy/endpoint custom ou egress remoto não aprovado.
- Não fazer merge, release, force push ou alterar visibilidade/permissões sem autorização aplicável.

## Bloqueio obrigatório M0007-R5
Revisão #6585542684 da PR #15 observou em `crates/capri-infrastructure/src/provider_configuration_file.rs`:
- `reject_reparse_or_non_file` usa `symlink_metadata`, que não prova rejeição de todos os reparse points Windows/junctions;
- checagem separada e depois `fs::read`, `OpenOptions`, `fs::rename` ou `fs::remove_file` cria janela TOCTOU;
- hard links não são cobertos.
O arquivo foi inspecionado nesta sessão e contém exatamente esse fluxo baseado em Path. Não marcar AC-02/03 PASS com a CI atual.

## Próximo passo obrigatório
Continuar M0007, apenas na branch de missão:
1. Pesquisar e escolher uma estratégia de I/O Windows segura, baseada em handles fixos e operações relativas a handle, sem `unsafe` nas crates Capri. Inspecionar APIs/documentação e versões exatas das dependências antes de adotar uma crate.
2. Validar o objeto efetivamente aberto: atributos/tag reparse, identidade do arquivo, número de links e confinamento ao diretório aprovado. Projetar proteção contra substituição concorrente entre validação, leitura, gravação, rename e delete.
3. Adicionar testes Windows para junctions e diferentes reparse points, hard links, rename/remove concorrentes e operações load/save/delete. Garantir limpeza robusta dos fixtures.
4. Executar `cargo fmt --all -- --check`, Clippy com `-D warnings`, testes workspace/all-targets, checagem de arquitetura e CI Windows; inspecionar logs/artefatos. Só então reavaliar AC-02.
5. Completar AC-03 separadamente: fluxo UI para cadastrar/atualizar/remover credencial real no Credential Manager; inspeção end-to-end de config, logs, export e redaction; matriz de persistência incluindo outro SID e reinício completo.
6. Atualizar evidências, PROJECT_STATE, CURRENT_CONTEXT, MISSION_BOARD, RISK_REGISTER, BACKLOG, handoff e este prompt a partir dos resultados observados.

## Limites da execução desta sessão
- Feita leitura via GitHub API de repo/branches/PRs, estado, board, riscos, backlog, prompt e código de persistência.
- Run #252 e jobs observados: 3/3 SUCCESS; nenhum teste foi executado localmente nesta sessão.
- Working tree e ambiente Windows local: NOT_VERIFIED.
- Nenhuma alteração de código Rust, mudança em main, merge ou promoção de AC foi feita nesta sessão.
- Corrigir o prompt/handoff de continuidade não representa implementação nem validação de R5.
