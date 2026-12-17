[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)]
    [ValidateScript({ Test-Path -LiteralPath $_ -PathType Leaf })]
    [string]$ExecutablePath
)

$ErrorActionPreference = "Stop"
Set-StrictMode -Version Latest

$ExecutablePath = (Resolve-Path -LiteralPath $ExecutablePath).Path
$probeUser = "CapriLogonProbe_{0}" -f ([guid]::NewGuid().ToString("N").Substring(0, 10))
$reference = "ci-logon-{0}" -f ([guid]::NewGuid().ToString("N"))
$randomBytes = [byte[]]::new(32)
[System.Security.Cryptography.RandomNumberGenerator]::Fill($randomBytes)
$passwordText = [Convert]::ToBase64String($randomBytes) + "aA1!"
$password = ConvertTo-SecureString -String $passwordText -AsPlainText -Force
$credential = [System.Management.Automation.PSCredential]::new(
    ("{0}\{1}" -f $env:COMPUTERNAME, $probeUser),
    $password
)
$workingDirectory = Split-Path -Parent $ExecutablePath
$userCreated = $false
$credentialDeleted = $false

function Invoke-CredentialProbe {
    param(
        [Parameter(Mandatory = $true)]
        [ValidateSet("store", "verify", "delete")]
        [string]$Operation
    )

    # Each Start-Process -Credential invocation creates a new logon token.
    # LoadUserProfile makes both processes use the same persistent user profile.
    $startArguments = @{
        FilePath = $ExecutablePath
        ArgumentList = @($Operation, $reference)
        Credential = $credential
        LoadUserProfile = $true
        WorkingDirectory = $workingDirectory
        WindowStyle = "Hidden"
        Wait = $true
        PassThru = $true
    }
    $process = Start-Process @startArguments
    if ($process.ExitCode -ne 0) {
        throw ("SecretStore probe '{0}' failed with exit code {1}." -f $Operation, $process.ExitCode)
    }
}

try {
    $newUserArguments = @{
        Name = $probeUser
        Password = $password
        Description = "Temporary Capri Credential Manager persistence probe"
        PasswordNeverExpires = $true
        AccountNeverExpires = $true
    }
    New-LocalUser @newUserArguments | Out-Null
    $userCreated = $true

    Invoke-CredentialProbe -Operation "store"
    Write-Host "PASS: first authenticated process stored the dummy credential."

    # The first process has exited. A second process authenticates as the same
    # SID with a fresh logon token and loads the same user profile.
    Invoke-CredentialProbe -Operation "verify"
    Write-Host "PASS: a separate logon session retrieved the Local credential."

    Invoke-CredentialProbe -Operation "delete"
    $credentialDeleted = $true
    Write-Host "PASS: temporary credential was deleted."
}
finally {
    if ($userCreated -and -not $credentialDeleted) {
        try {
            Invoke-CredentialProbe -Operation "delete"
        }
        catch {
            Write-Warning "Could not remove temporary credential before deleting the test account."
        }
    }

    if ($userCreated) {
        Remove-LocalUser -Name $probeUser -ErrorAction SilentlyContinue
    }

    [Array]::Clear($randomBytes, 0, $randomBytes.Length)
    $passwordText = $null
    $password = $null
    $credential = $null
}

Write-Host "PASS: Windows Credential Manager persistence verified across fresh logon tokens for one SID."
