# M0007 — Registro de início

**Data:** 2026-12-17 (America/Sao_Paulo)  
**Repo:** `macrifilho13-netizen/Capri`  
**Main no kickoff:** `0b805d71ac73e3bd6a1b22853a8bda08132be8f1`  
**Branch:** `mission/M0007-provider-lifecycle`  
**SHA inicial da branch:** `0b805d71ac73e3bd6a1b22853a8bda08132be8f1`.

## Pré-condições

- M0003: DONE, evidência 7/7 documental e ADRs aprovados.
- M0005: DONE, 6/6 AC PASS, workspace quatro crates.
- M0006: DONE, 6/6 AC PASS, PR #11 integrada.
- PR #12: única PR aberta observada; correção antiga M0006, base aponta para branch M0006. Não foi alterada nem usada como base para M0007.
- Working tree local do usuário: NOT_VERIFIED; esta sessão operou por integração GitHub, sem acesso ao checkout local.

## Entradas lidas

AGENTS, AI_RULES, QUICK_REFERENCE, Operating Contract, DoD, Security Rules, Human Approvals, Decision Log, Product Vision, V1 Scope, Requirements, Acceptance Traceability, Open Product Decisions, Architecture Principles, Provider Contract, Configuration and Feature Flags, Storage and Migrations, ADR-CAPRI-010, ADR-CAPRI-011, ADR-CAPRI-012, ADR-CAPRI-013, ADR-CAPRI-014, Roadmap, Phase Gates, missão M0007, Project State, Mission Board, Risk Register, Backlog, Decision Register e evidências selecionadas de M0003/M0005/M0006.

## Inventário técnico observado

- Workspace Rust atual: `apps/capri-desktop`, `crates/capri-domain`, `crates/capri-application`, `crates/capri-infrastructure`; sem provider ou SecretStore implementado.
- Domain é puro e sem dependências internas.
- Application depende apenas de Domain.
- Infrastructure está vazia; crate root proíbe unsafe.
- GPUI 0.3.0 e gpui_platform 0.3.0; Rust 1.100.1/MSVC x64 definidos pelo baseline M0004/M0005.
- Cargo.lock já contém dependências transitivas relevantes como `gpui_http_client 0.3.0`, `serde 1.0.230`, `serde_json 1.0.157`, `zeroize 1.9.2`, `windows 0.62.2`, mas isso não autoriza importação direta sem revisar feature/API/licença e fixar dependência direta.

## Pesquisa inicial e decisões

- PD-M0002-01 permanece OPEN: provider/model nominal e condições de uso devem ser aprovados.
- ADR-CAPRI-013 aprova Windows Credential Manager Generic Credentials e a referência opaca no banco, mas `CREDENTIALW.Persist` continua OPEN.
- Candidatura técnica documentada: Ollama local com Qwen3.5:2b; a API oficial expõe `POST /api/chat` com streaming; a biblioteca oficial lista a tag `qwen3.5:2b` (aprox. 2.7–3.1 GB, texto/imagem, janela de contexto publicada de 256K). Isso é proposta, não suporte aprovado ou capacidade já verificada no runtime.
- OpenAI Responses API permanece alternativa remota possível; documenta SSE e endpoint de cancelamento. Nenhuma decisão cloud foi tomada.
- Microsoft documenta `CRED_PERSIST_SESSION`, `CRED_PERSIST_LOCAL_MACHINE` e `CRED_PERSIST_ENTERPRISE`; Enterprise pode oferecer roaming dependendo do perfil. `CredentialBlob` tem limite 2.560 bytes. Nenhuma persistência foi escolhida.
- Não foi solicitado, recebido, armazenado ou exposto segredo.

## Estado dos critérios

AC-M0007-01 a AC-M0007-06: todos `NOT_VERIFIED`. Nenhum teste ou validação da M0007 foi executado ainda. Nenhum código executável foi alterado no kickoff.

## Próxima ação segura

Apresentar ao responsável a proposta de provider/model inicial e a escolha de persistência do Credential Manager. Só após aprovação registrar decisão/ADR e então implementar. Manter egress controlado, endpoint local limitado a loopback e capacidades desconhecidas como unsupported.
