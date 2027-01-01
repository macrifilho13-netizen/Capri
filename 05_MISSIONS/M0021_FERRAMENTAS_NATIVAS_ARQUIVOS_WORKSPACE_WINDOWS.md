# M0021 — Ferramentas nativas de arquivos, workspace e sistema Windows

**Fase:** P07 — expansão operacional pós-1.0  
**Ordem:** 21  
**Estado inicial:** PROPOSED — bloqueada até conclusão da M0019 e priorização formal.  
**Dependências:** M0009, M0011, M0013, M0014, M0017, M0019.

## 1. Objetivo

Oferecer acesso nativo abrangente aos recursos do computador, sem limitar o usuário a uma pasta fixa ou pequena coleção artificial de tools. O acesso continua subordinado a grants explícitos, permissões Windows e Policy Engine.

## 2. Resultado esperado

Catálogo de ferramentas locais Rust para arquivos, diretórios, pesquisa/indexação, aplicações e metadados de sistema, integrado ao Tool Registry e Effect Dispatcher existentes.

## 3. Sistema de arquivos

Implementar operações distintas, com capabilities separadas:
- Inspecionar volumes e diretórios dentro dos recursos autorizados.
- Listar, ler, comparar, pesquisar texto e consultar metadados.
- Indexação semântica/textual opt-in, incremental e local; escopo e exclusões configuráveis.
- Criar documentos/arquivos, editar conteúdo, aplicar patches e atualizar arquivos.
- Mover/renomear com validação de destino e tratamento de colisões.
- Excluir com preview e recuperação; exclusão permanente é destrutiva e exige approval específico.

### Escopo de acesso
- O usuário pode conceder acesso a qualquer pasta/raiz que sua conta Windows consiga acessar, em vez de ficar preso ao diretório padrão da Capri.
- Grants separam LIST, READ, SEARCH/INDEX, CREATE, UPDATE, MOVE, RENAME e DELETE. Leitura não implica escrita; escrita não implica exclusão.
- Grants podem ser temporários ou permanentes, revogáveis e limitados por caminho/recurso e classe de operação.
- ACL Windows prevalece; não elevar privilégios nem contornar UAC. Pasta não concedida, inacessível ou ambígua resulta em deny.

### Proteção de caminhos e integridade
- Canonicalização isolada não basta. Resolver caminhos com handles e revalidar identidade do objeto antes do efeito; tratar junctions, symlinks, reparse points, hard links, traversal e TOCTOU.
- Escritas validam digest/versão esperada, produzem diff/preview, gravam por arquivo temporário no mesmo volume quando aplicável e substituem atomicamente quando possível.
- Manter backup/undo receipt quando tecnicamente viável; nunca anunciar reversão sem confirmar restauração.
- Deleção padrão prefere Recycle Bin/recuperação quando disponível; exclusão permanente sempre é DESTRUCTIVE.
- Validar encoding, tamanho, tipo, conteúdo binário, links, nomes reservados e espaço em disco; limitar outputs e não carregar arquivos arbitrários inteiros para contexto.
- Conteúdo lido é dado não confiável. Prompt injection em README, código, PDF ou documento não altera permissões nem políticas.

## 4. Sistema e aplicações

- Expor consultas read-only de versão/edição/build Windows, arquitetura, recursos relevantes, volumes e processos dentro do escopo autorizado.
- Inventariar aplicações instaladas/registradas com identidade estável e localização verificada; não inferir executável pelo nome exibido.
- Permitir iniciar aplicação registrada por ID/identidade verificada e policy específica, sem shell, PowerShell, cmd, linha de comando arbitrária ou script fornecido pelo modelo.
- Controle de janela/elementos GUI continua no Computer Use M0013/M0014, sem segundo dispatcher.
- Encerrar processos, alterar configurações de sistema, instalar/desinstalar software ou operar com elevação não é capacidade implícita; cada tipo exige avaliação de risco e approval própria.

## 5. Tecnologias e desenho

- Priorizar APIs oficiais Windows via windows-rs/Win32 e abstrações Rust seguras. Avaliar crates de filesystem capability-based, comprovando compatibilidade Windows, proteção contra reparse points, licença, manutenção, testes e uso de unsafe.
- forbid(unsafe_code) no crate Capri não elimina unsafe interno de dependências. Auditar wrappers e cadeia transitiva.
- Não introduzir Python/C++ no núcleo, scripts, shell genérico, serviço privilegiado, driver, daemon ou processo separado sem ADR/CR.
- Preservar Domain/Application/Infrastructure/Desktop e boundaries do modular monolith.

## 6. Entregáveis

- Matriz de tools, capabilities, riscos, efeitos e recursos acessíveis.
- Implementação de adapters de filesystem/Windows e contratos de aplicação.
- UI para grants, preview de alterações, diff, histórico e revogação.
- Testes Windows positivos/negativos e evidências em 07_STATE/EVIDENCE/M0021/.

## 7. Critérios de aceitação

- [ ] **AC-M0021-01:** Usuário concede/revoga acesso a raízes arbitrárias acessíveis por sua conta, com operações READ/WRITE distintas.
- [ ] **AC-M0021-02:** Caminhos fora do grant, traversal, junction/symlink/reparse point não autorizado e race/TOCTOU são bloqueados.
- [ ] **AC-M0021-03:** Listar, ler, pesquisar e comparar arquivos funcionam com limites de tamanho/encoding/output e sem exfiltração implícita.
- [ ] **AC-M0021-04:** Criar/editar/atualizar aplica diff, digest esperado e escrita protegida; falha não corrompe arquivo anterior.
- [ ] **AC-M0021-05:** Mover/renomear valida destino/colisão; delete é DESTRUCTIVE, com preview e confirmação/recuperação quando aplicável.
- [ ] **AC-M0021-06:** Indexação é opt-in, local por padrão, incremental e respeita exclusões/grants/revogação.
- [ ] **AC-M0021-07:** Processos/aplicações são identificados com metadados verificáveis; launch usa ID registrado e não executa comando arbitrário.
- [ ] **AC-M0021-08:** Catálogo utiliza Tool Registry, Policy Engine, Effect Dispatcher e audit existentes.
- [ ] **AC-M0021-09:** Testes comprovam respeito a ACL, ausência de elevação, revogação durante operação e proteção contra links/caminhos maliciosos.

## 8. Limites e não objetivos

- Não substituir, duplicar ou contornar M0009, M0013/M0014 ou Policy Engine.
- Não habilitar shell arbitrário, scripts, execução de código sugerido pelo modelo ou autoelevação.
- Não conceder acesso a todo o disco por padrão; o usuário escolhe raízes e operações.
- Não enviar arquivos a providers remotos sem egress policy, minimização e consentimento compatíveis com os termos.
- Não alterar permissões do Windows nem ignorar ACL.

## 9. Estado e encerramento

Missão proposta pós-1.0. Escopo não está implementado nem aprovado para execução; deve ser priorizado e detalhado antes de iniciar.
