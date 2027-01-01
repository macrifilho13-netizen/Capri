# HANDOFF — M0007 / avaliação do candidato R5 — 2027-01-01

## Estado confirmado
- Repositório desta linha: https://github.com/macrifilho13-netizen/Capri
- Branch: `mission/M0007-provider-lifecycle`.
- HEAD observado antes das atualizações documentais desta sessão: `e6434a1aba7fed72c3dc6bdaa5adc47542bdd67a`.
- Main: `0b805d71ac73e3bd6a1b22853a8bda08132be8f1`, inalterada.
- PR #15: aberta, Draft, sem merge.
- M0007: IN_PROGRESS; 4/6 AC PASS (01,04,05,06); AC-02/03 NOT_VERIFIED; 0 FAIL.
- M0008 BLOCKED; M0001–M0006 DONE e não reabrir.

## CI e testes
- CI #252: SUCCESS 3/3 jobs em HEAD antigo; não cobre reparse point, hard link ou TOCTOU.
- CI #255, run #53191412108, terminou CANCELLED na tentativa 3. Tentativa 1 concluiu fmt/Clippy/testes workspace no job Windows 11 ARM64 host/x64 target com suites 19,14,3,17 sem falhas reportadas, mas foi cancelada durante compilação posterior e não fez captura GUI. Tentativa 2 concluiu fmt, Clippy e checagem arquitetural no Windows x64, mas cargo test foi cancelado antes dos resultados; GUI também cancelada. Tentativa 3 foi cancelada durante instalação/build/teste; Ollama live SUCCESS. Nenhuma tentativa executou R5.
- Nenhum cargo fmt, Clippy, build ou teste local foi executado nesta sessão. Working tree local: NOT_VERIFIED.

## Trabalho desta sessão
- Confirmado que o código de produção continua em `provider_configuration_file.rs` baseado em caminho.
- Pesquisada estaticamente a crate upstream `bcode_confined_fs 0.0.1-alpha.1`: API pública `Dir` usa handles retidos, operações relativas, identidade do objeto e `link_count()`; `as_file()` fornece `std::fs::File`.
- Inspecionado backend Windows: `SHARE_ALL` inclui `FILE_SHARE_DELETE`, e `OpenOptions` não expõe share_mode; portanto não prova bloqueio de rename/delete concorrente. A biblioteca diz classificar apenas name-surrogate reparse points como links. O atributo completo `FILE_ATTRIBUTE_REPARSE_POINT` precisaria ser verificado em todos os handles, inclusive raízes/arquivos finais.
- Workspace upstream declara version `0.0.1-alpha.1` e licença `MPL-2.0`; política Capri exige review formal de licença/supply chain antes de dependência.
- Decisão: não adotar nem adicionar dependência; nenhum código, Cargo.toml ou Cargo.lock foi modificado.
- M0007-R5 continua OPEN; AC-02/03 NOT_VERIFIED.

## Próximo passo obrigatório
Encontrar ou prototipar uma solução que reúna: abertura relativa por handles; recusa de todos os reparse points via atributos do handle; identidade/link count no mesmo objeto; share mode que impeça rename/delete concorrente durante validação e uso; publicação atômica sem corrida de substituição; testes Windows reais para junction, outros reparse tags, hard link e rename/remove adversarial. Avaliar licença, MSRV, dependências, FFI encapsulado e APIs antes de adotar.
Preservar Rust + GPUI, `#![forbid(unsafe_code)]` nas crates Capri, Policy Engine e deny-by-default. Não fazer merge, não alterar main, não iniciar M0008 e não promover AC sem evidência.

