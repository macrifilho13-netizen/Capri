# M0006 — Shell, navegação e estrutura visual

**Fase:** P02 · **Ordem:** 05 · **Estado final:** DONE.  
**Dependência:** M0005 — concluída.  
**Branch:** `mission/M0006-shell-navigation-visual-structure`.  
**PR definitiva:** #11 — merged em 2026-12-17.  
**PR substituída:** #10 — closed sem merge.  
**Commit de integração do código:** `f1e99da59acdb3cb46e9afe0501bc54f61968aa8`.
**PR #13:** relatório e registros de encerramento integrados à `main` após a validação pós-merge.

## Objetivo e resultado

Entregar o shell desktop Capri com oito áreas em quatro grupos, estados distintos, navegação por teclado, semântica acessível, design tokens, documentação e evidência reproduzível em Windows. O resultado foi integrado à `main`; destinos de missões futuras permanecem placeholders sem serviços simulados.

| Grupo | Destino | Missão responsável | Estado na M0006 |
|---|---|---|---|
| Workspace | Visão geral | M0006 | Disponível |
| Workspace | Conversas | M0008 | Planejada |
| Integrações | Provedores | M0007 | Planejada |
| Capacidades | Ferramentas | M0009 | Planejada |
| Capacidades | Skills | M0010 | Planejada |
| Capacidades | Agentes | M0011 | Planejada |
| Capacidades | Computer Use | M0013/M0014 | Planejada |
| Sistema | Painel operacional | M0015 | Planejada |

## Critérios de aceitação

| AC | Critério | Estado |
|---|---|---|
| AC-M0006-01 | Shell apresenta as áreas previstas sem navegação quebrada | **PASS** |
| AC-M0006-02 | Views não duplicam regra de domínio nem policy | **PASS** |
| AC-M0006-03 | Estados Empty/Loading/Error são distintos e úteis | **PASS** |
| AC-M0006-04 | Navegação e foco funcionam por teclado | **PASS**, método Win32 explicitamente limitado |
| AC-M0006-05 | Resize/escala/contraste têm evidência no alvo identificado | **PASS**, no escopo medido |
| AC-M0006-06 | Design tokens e padrões estão documentados | **PASS** |

Todos os seis critérios têm evidência individual em `07_STATE/EVIDENCE/M0006/AC-M0006-0X.md`. Relatório de fechamento: `07_STATE/EVIDENCE/M0006/CLOSEOUT.md`.

## Validação final

### CI pré-merge — run #169

- URL: https://github.com/macrifilho13-netizen/Capri/actions/runs/50055526644
- Evento: `pull_request`; conclusão: SUCCESS, ambos os jobs.
- HEAD validado: `e35cc37229157296ca8fd29c69dac86a370edad0`, idêntico ao HEAD da PR antes do merge.
- Job Windows x64 MSVC / Rust 1.100.1: format, Clippy com `-D warnings`, testes do workspace, build Release e lifecycle nativo aprovados.
- Job Windows 11 Enterprise desktop: build x64 no host ARM64, 14 testes GPUI, smoke da janela, Tab/Enter, capturas e encerramento limpo aprovados.
- Artefato `capri-windows11-desktop-50055526644`, ID `17118511631`, SHA-256 `693eece58866514884c441cb1ade8ae855e1c022af7f33469c9152a106a4ec57`.

### CI pós-merge — run #170

- URL: https://github.com/macrifilho13-netizen/Capri/actions/runs/50061108977
- Evento: `push`; HEAD: `f1e99da59acdb3cb46e9afe0501bc54f61968aa8`; conclusão: SUCCESS.
- Job Windows x64 MSVC / Rust 1.100.1: passou format, fronteiras arquiteturais, Clippy, 14 testes GPUI, build Release e smoke do ciclo de vida nativo com encerramento limpo.
- O job gráfico Windows 11 foi SKIPPED por condição do workflow para eventos que não sejam `pull_request`. A validação gráfica completa é fornecida pelo run #169, antes do merge, sobre o mesmo tree de código integrado.
- O SHA da `main` foi confirmado como `f1e99da59acdb3cb46e9afe0501bc54f61968aa8`.

## Limites e riscos residuais aceitos/documentados

- Smoke gráfico: Windows 11 Enterprise ARM64 com binário x64 emulado. Não comprova Windows 11 x64 nativo nem Windows 10 22H2.
- Job AMD64 pós-merge: Windows Server 2022 Datacenter; não equivale a teste de desktop Windows 11 x64.
- DPI físico observado: 96; escala 1,5× foi simulada nos testes GPUI.
- Smoke envia mensagens Win32 ao HWND verificado. `ForegroundActivationGranted=False`; não equivale a teclado físico nem auditoria completa com leitor de tela.
- Rotas de missões futuras são placeholders, sem serviços fictícios.

Os limites não invalidam os ACs no escopo executado, mas continuam registrados em `07_STATE/RISK_REGISTER.md` e não devem ser apresentados como cobertura de plataformas/métodos não testados.

## Relatório de execução e encerramento

- **Data:** 2026-12-17.
- **Repositório:** `macrifilho13-netizen/Capri`.
- **PR #11:** merged; merge commit `f1e99da59acdb3cb46e9afe0501bc54f61968aa8`.
- **PR #10:** closed sem merge; marcada como SUPERSEDED.
- **Critérios aprovados:** 6/6.
- **Critérios reprovados:** 0.
- **Critérios não verificados:** 0 dentro do escopo aprovado da M0006.
- **Riscos residuais:** plataforma/DPI/método, mantidos abertos e documentados.
- **CI:** pré-merge #169 SUCCESS; pós-merge #170 SUCCESS no job aplicável à execução `push`.
- **Estado final:** `DONE`.
- **Próxima missão:** M0007 — Configuração e ciclo de vida dos provedores (`READY`).

A M0006 está encerrada. Não executar tarefas de M0007 nesta missão; sua execução começa em branch e ciclo próprios.
