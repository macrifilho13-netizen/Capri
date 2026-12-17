[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)]
    [ValidateScript({ Test-Path -LiteralPath $_ -PathType Leaf })]
    [string]$OllamaExecutablePath,
    [Parameter(Mandatory = $true)]
    [ValidateScript({ Test-Path -LiteralPath $_ -PathType Leaf })]
    [string]$SmokeExecutablePath,
    [string]$FirstModel = "qwen3.5:2b",
    [string]$SecondModel = "qwen3.5:0.8b"
)

$ErrorActionPreference = "Stop"
Set-StrictMode -Version Latest

$OllamaExecutablePath = (Resolve-Path -LiteralPath $OllamaExecutablePath).Path
$SmokeExecutablePath = (Resolve-Path -LiteralPath $SmokeExecutablePath).Path
$evidencePath = Join-Path $env:RUNNER_TEMP "capri-ollama-live-evidence.txt"
$serverStdout = Join-Path $env:RUNNER_TEMP "capri-ollama-server.stdout.log"
$serverStderr = Join-Path $env:RUNNER_TEMP "capri-ollama-server.stderr.log"
$modelDirectory = Join-Path $env:RUNNER_TEMP "capri-ollama-models"

New-Item -ItemType Directory -Path $modelDirectory -Force | Out-Null
$env:OLLAMA_HOST = "127.0.0.1:11434"
$env:OLLAMA_MODELS = $modelDirectory
$env:OLLAMA_NOHISTORY = "1"

# The adapter rejects configured proxies. Clear proxy variables only for this
# isolated live smoke; the provider endpoint is loopback-only.
foreach ($name in @("HTTP_PROXY", "HTTPS_PROXY", "ALL_PROXY", "http_proxy", "https_proxy", "all_proxy")) {
    [Environment]::SetEnvironmentVariable($name, $null, "Process")
}

$server = $null
try {
    $version = (& $OllamaExecutablePath version 2>&1 | Out-String).Trim()
    if ($LASTEXITCODE -ne 0) {
        throw "Ollama CLI version check failed."
    }

    $serverArguments = @{
        FilePath = $OllamaExecutablePath
        ArgumentList = "serve"
        PassThru = $true
        NoNewWindow = $true
        RedirectStandardOutput = $serverStdout
        RedirectStandardError = $serverStderr
    }
    $server = Start-Process @serverArguments

    $ready = $false
    $deadline = [DateTime]::UtcNow.AddMinutes(3)
    while ([DateTime]::UtcNow -lt $deadline) {
        $server.Refresh()
        if ($server.HasExited) {
            throw ("Ollama server exited during startup with code {0}." -f $server.ExitCode)
        }
        try {
            $null = Invoke-RestMethod -Uri "http://127.0.0.1:11434/api/tags" -Method Get -TimeoutSec 5
            $ready = $true
            break
        }
        catch {
            Start-Sleep -Seconds 2
        }
    }
    if (-not $ready) {
        throw "Ollama API did not become ready within three minutes."
    }
    Write-Host "PASS: local Ollama server responds on 127.0.0.1:11434."

    Write-Host ("Pulling required first model: {0}" -f $FirstModel)
    & $OllamaExecutablePath pull $FirstModel
    if ($LASTEXITCODE -ne 0) {
        throw ("Ollama failed to pull model {0}." -f $FirstModel)
    }

    Write-Host ("Pulling second model for switch validation: {0}" -f $SecondModel)
    & $OllamaExecutablePath pull $SecondModel
    if ($LASTEXITCODE -ne 0) {
        throw ("Ollama failed to pull model {0}." -f $SecondModel)
    }

    & $SmokeExecutablePath $FirstModel $SecondModel
    if ($LASTEXITCODE -ne 0) {
        throw "Capri OllamaProviderAdapter/model-selection live smoke failed."
    }

    $body = @{
        model = $FirstModel
        prompt = "Reply with exactly this marker and nothing else: CAPRI_OLLAMA_OK"
        stream = $false
        options = @{ num_predict = 32 }
    } | ConvertTo-Json -Depth 5

    $generateArguments = @{
        Uri = "http://127.0.0.1:11434/api/generate"
        Method = "Post"
        ContentType = "application/json"
        Body = $body
        TimeoutSec = 600
    }
    $generation = Invoke-RestMethod @generateArguments
    if (-not $generation.done -or $generation.response -notmatch "CAPRI_OLLAMA_OK") {
        throw "Real Ollama inference did not return the expected marker."
    }
    Write-Host "PASS: Ollama completed a real local inference request."

    @(
        "OllamaVersion=$version",
        "FirstModel=$FirstModel",
        "SecondModel=$SecondModel",
        "CatalogEnumeration=PASS",
        "ModelMetadataAndSelection=PASS",
        "ModelSwitchAndRequestSnapshot=PASS",
        "RealInference=PASS",
        "InferenceResponseCharacters=$($generation.response.Length)",
        "Endpoint=127.0.0.1:11434"
    ) | Set-Content -LiteralPath $evidencePath -Encoding utf8
    Write-Host ("PASS: evidence written to {0}" -f $evidencePath)
}
finally {
    if ($null -ne $server) {
        $server.Refresh()
        if (-not $server.HasExited) {
            Stop-Process -Id $server.Id -Force -ErrorAction SilentlyContinue
        }
        $server.Dispose()
    }
}
