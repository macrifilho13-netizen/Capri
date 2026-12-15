# M0005 — Smoke test manual e automatizado da janela GPUI no Windows

O workflow valida a aplicação em Windows x64 MSVC e executa smoke adicional no Windows 11 Enterprise ARM64, utilizando o binário x64 sob emulação. O teste encontra o HWND superior pertencente ao PID da Capri, confere o título **Capri**, tenta ativá-lo, captura o HWND via Win32 `PrintWindow`, salva PNG e fecha com `WM_CLOSE`. A imagem precisa ser inspecionada; OOBE, overlay, tela preta, uniforme ou outra janela não comprovam a UI Capri.

## Pré-requisitos para teste manual

- Windows 11 x64 ou Windows 10 22H2 x64 em desktop interativo.
- Visual Studio Build Tools 2022 com MSVC x64/x64 e Windows SDK.
- Rust/Cargo 1.100.1, target `x86_64-pc-windows-msvc`, rustfmt e clippy.
- Repositório Capri na branch/commit em revisão.

## Execução manual

Na raiz do repositório, em PowerShell:

```powershell
cargo +1.100.1 run --locked -p capri-desktop --target x86_64-pc-windows-msvc
```

Resultado esperado: abre janela nativa com título **Capri** e conteúdo centralizado. Feche pelo X ou Alt+F4. O processo `capri.exe` deve encerrar sem crash nem processo órfão.

Após build Release:

```powershell
cargo +1.100.1 build --locked -p capri-desktop --release --target x86_64-pc-windows-msvc
./scripts/dev/test-window-lifecycle.ps1 -ExecutablePath ./target/x86_64-pc-windows-msvc/release/capri.exe
```

Para capturar PNG do HWND:

```powershell
./scripts/dev/test-window-lifecycle.ps1 -ExecutablePath ./target/x86_64-pc-windows-msvc/release/capri.exe -ScreenshotPath ./artifacts/capri-window.png
```

O script verifica janela por PID/título, tenta foreground (best-effort), renderiza o HWND específico com `PrintWindow`, rejeita falha ou imagem uniforme, salva PNG e exige ExitCode 0. O foco de janela não é requisito porque runners podem bloquear foreground; a identidade do HWND e o conteúdo do PNG são obrigatórios.

## Registro obrigatório

Anote commit, edição/versão/build Windows, arquitetura do sistema e binário, Rust/Cargo, MSVC/SDK, inspeção visual do PNG, fechamento X/Alt+F4 e saída do processo. Exemplo:

```powershell
Get-ComputerInfo | Select-Object WindowsProductName, WindowsVersion, OsBuildNumber, OsArchitecture
rustc +1.100.1 -vV
cargo +1.100.1 --version
```

## Limites de evidência

- Windows Server 2022 e TestApp headless não comprovam observação visual desktop.
- Windows 11 Enterprise ARM64 com app x64 emulado não é hardware x64 nativo.
- Não declarar Windows 10 22H2 sem executar nesse sistema.
- Screenshot #45 foi rejeitada por mostrar OOBE/privacidade do Windows; #51 falhou na ativação foreground antes de PrintWindow. A nova tentativa #53 é a verificação de PrintWindow sem exigir foreground; AC-01 segue NOT_VERIFIED até inspeção.
