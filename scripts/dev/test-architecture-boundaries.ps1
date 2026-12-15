[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)]
    [string]$CargoPath,
    [Parameter(Mandatory = $true)]
    [string]$RustToolchain,
    [Parameter(Mandatory = $true)]
    [string]$Target,
    [Parameter(Mandatory = $true)]
    [string]$RepoRoot
)

$ErrorActionPreference = "Stop"
Set-StrictMode -Version Latest
$RepoRoot = (Resolve-Path -LiteralPath $RepoRoot).Path

function Get-PackageTree {
    param([Parameter(Mandatory = $true)][string]$PackageName)

    Write-Host ("> cargo +{0} tree --locked --target {1} --package {2} --prefix none" -f $RustToolchain, $Target, $PackageName)
    $output = & $CargoPath "+$RustToolchain" tree --locked --target $Target --package $PackageName --prefix none
    if ($LASTEXITCODE -ne 0) {
        throw ("Não foi possível obter a árvore de dependências de {0}." -f $PackageName)
    }
    return @($output)
}

Push-Location $RepoRoot
try {
    foreach ($package in @("capri-domain", "capri-application", "capri-infrastructure")) {
        $tree = Get-PackageTree -PackageName $package
        $treeText = $tree -join [Environment]::NewLine

        if ($treeText -match '(?m)^gpui(?:_platform)?\s+v') {
            throw ("Violação arquitetural: {0} depende de GPUI." -f $package)
        }
        if ($package -eq "capri-domain" -and $treeText -match '(?m)^capri-(?:application|infrastructure)\s+v') {
            throw "Violação arquitetural: Domain depende de Application ou Infrastructure."
        }
        if ($package -eq "capri-application" -and $treeText -notmatch '(?m)^capri-domain\s+v') {
            throw "Violação arquitetural: Application não referencia capri-domain."
        }

        Write-Host ("PASS: {0} permanece independente de GPUI." -f $package)
    }

    $desktopTree = (Get-PackageTree -PackageName "capri-desktop") -join [Environment]::NewLine
    foreach ($required in @("gpui", "gpui_platform", "capri-application")) {
        if ($desktopTree -notmatch ("(?m)^" + [regex]::Escape($required) + "\s+v")) {
            throw ("A camada Desktop não declara a dependência esperada: {0}." -f $required)
        }
    }
    Write-Host "PASS: GPUI e Application permanecem na composição Desktop."

    $unsafeRoots = @(
        "crates\capri-domain\src\lib.rs",
        "crates\capri-application\src\lib.rs",
        "crates\capri-infrastructure\src\lib.rs",
        "apps\capri-desktop\src\lib.rs",
        "apps\capri-desktop\src\main.rs"
    )
    foreach ($relativePath in $unsafeRoots) {
        $sourcePath = Join-Path $RepoRoot $relativePath
        if (-not (Test-Path -LiteralPath $sourcePath -PathType Leaf)) {
            throw ("Raiz de crate ausente: {0}." -f $relativePath)
        }
        $source = Get-Content -LiteralPath $sourcePath -Raw
        if ($source -notmatch '(?m)^#!\[forbid\(unsafe_code\)\]') {
            throw ("A raiz {0} não proíbe unsafe_code." -f $relativePath)
        }
    }
    Write-Host "PASS: todos os crates Capri proíbem unsafe_code."
}
finally {
    Pop-Location
}
