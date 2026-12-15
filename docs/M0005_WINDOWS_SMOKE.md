# M0005 — Smoke test manual da janela GPUI no Windows

O workflow executa também `scripts/dev/test-window-lifecycle.ps1` no runner Windows. Esse teste inicia o binário, procura uma janela superior visível com título nativo **Capri**, envia `WM_CLOSE` e exige que o processo termine com código zero. Ele comprova a criação e o encerramento de uma janela Win32 naquele runner; não comprova que um operador humano a viu nem substitui a validação nas versões desktop alvo.

## Pré-requisitos

- Windows 10 22H2 x64 ou Windows 11 x64.
- Visual Studio Build Tools 2022 com MSVC x64/x64 e Windows SDK 10.0.26100.0.
- Rust/Cargo 1.100.1, target `x86_64-pc-windows-msvc`, componentes rustfmt e clippy.
- Repositório Capri na branch/commit em revisão.

## Execução

No PowerShell, na raiz do repositório:

```powershell
cargo +1.100.1 run --locked -p capri-desktop --target x86_64-pc-windows-msvc
```

Resultado esperado: abre uma janela nativa com o título **Capri** e o conteúdo Capri centralizado. Feche pelo botão nativo **X** ou por **Alt+F4**. O processo `capri.exe` deve encerrar sem crash nem processo órfão.

O teste automatizado pode ser executado após o build Release:

```powershell
cargo +1.100.1 build --locked -p capri-desktop --release --target x86_64-pc-windows-msvc
./scripts/dev/test-window-lifecycle.ps1 -ExecutablePath ./target/x86_64-pc-windows-msvc/release/capri.exe
```

O teste usa Win32 `EnumWindows`, verifica um HWND visível pertencente ao PID iniciado, confere o título `Capri`, envia `WM_CLOSE` e aguarda saída limpa.

## Registro obrigatório da evidência desktop

Anote, sem omitir falhas:

- commit exato testado;
- edição, nome, versão e build do Windows;
- arquitetura, versão do Rust/Cargo, MSVC e Windows SDK;
- confirmação visual humana de que a janela abriu e exibiu Capri;
- confirmação de fechamento pelo X/Alt+F4 e término do processo;
- stderr/logs relevantes, sanitizados.

Exemplo para identificar o ambiente:

```powershell
Get-ComputerInfo | Select-Object WindowsProductName, WindowsVersion, OsBuildNumber, OsArchitecture
rustc +1.100.1 -vV
cargo +1.100.1 --version
```

## Limite

Não declarar a compatibilidade visual Windows 10 22H2 ou Windows 11 sem executar este procedimento em cada ambiente desktop. O teste CI automatizado comprova um HWND visível e lifecycle no runner windows-2022 (Windows Server 2022), não a experiência visual interativa nas edições desktop.
