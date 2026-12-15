# M0005 — Smoke test manual da janela GPUI no Windows

Este procedimento complementa a CI. O runner Windows hospedado valida compilação e testes headless, mas não substitui a abertura de uma janela desktop na sessão interativa do Windows.

## Pré-requisitos

- Windows 10 22H2 x64 ou Windows 11 x64.
- Visual Studio Build Tools 2022 com MSVC x64/x64 e Windows SDK 10.0.26100.0.
- Rust/Cargo 1.100.1, target x86_64-pc-windows-msvc, componentes rustfmt e clippy.
- Repositório Capri na branch/commit em revisão.

## Execução

No PowerShell, na raiz do repositório:

\`\`\`powershell
rustc +1.100.1 -vV
cargo +1.100.1 run --locked -p capri-desktop --target x86_64-pc-windows-msvc
\`\`\`

Resultado esperado: uma janela nativa GPUI é aberta e exibe o nome **Capri**.

Feche a janela pelo botão nativo **X** ou por **Alt+F4**. O processo capri.exe deve encerrar sem crash nem processo órfão.

## Registro obrigatório da evidência

Anote, sem omitir falhas:

- commit exato testado;
- edição, nome, versão e build do Windows;
- arquitetura, versão do Rust/Cargo, MSVC e Windows SDK;
- se a janela abriu e exibiu Capri;
- se o encerramento normal concluiu e o processo terminou;
- stderr/logs relevantes, sanitizados.

Exemplo para identificar o ambiente:

\`\`\`powershell
Get-ComputerInfo | Select-Object WindowsProductName, WindowsVersion, OsBuildNumber, OsArchitecture
rustc +1.100.1 -vV
cargo +1.100.1 --version
\`\`\`

## Limite

Não declarar Windows 10 22H2 ou Windows 11 compatível sem executar este procedimento em cada ambiente. Testes headless de GPUI e build de CI não demonstram, isoladamente, criação de janela nativa nem lifecycle do processo desktop.
