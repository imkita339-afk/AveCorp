[CmdletBinding()]
param(
    [switch]$WithPortraits,
    [string]$ExpectedTag
)

$ErrorActionPreference = 'Stop'
Push-Location (Split-Path -Parent $PSScriptRoot)
try {
    $metadata = cargo metadata --format-version 1 --no-deps --locked | ConvertFrom-Json
    if ($LASTEXITCODE -ne 0) { throw 'cargo metadata failed' }
    $version = $metadata.packages[0].version
    if ($version -notmatch '^\d+\.\d+\.\d+$') { throw 'Use an X.Y.Z release version in Cargo.toml.' }
    if ($ExpectedTag -and ($WithPortraits -or $ExpectedTag -cne "v$version")) {
        throw "Public releases require the v$version tag and must exclude portraits."
    }

    $compiler = @(
        "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe"
        "$env:ProgramFiles\Inno Setup 6\ISCC.exe"
        "$([Environment]::GetFolderPath('ProgramFilesX86'))\Inno Setup 6\ISCC.exe"
        (Get-Command ISCC.exe -ErrorAction SilentlyContinue).Source
    ) | Where-Object { $_ -and (Test-Path -LiteralPath $_) } | Select-Object -First 1
    if (-not $compiler) { throw 'Install Inno Setup 6.3 or newer with Russian language support.' }
    $options = @('/Qp', "/DAppVersion=$version")
    $name = 'AveCorp-Setup.exe'
    if ($WithPortraits) {
        $photos = Get-ChildItem -LiteralPath '..\Угадай коллегу' -File | Where-Object Extension -In '.jpg', '.png'
        if (-not $photos) { throw 'No .jpg or .png portraits found.' }
        Write-Warning 'Private installer contains personal photos. Do not publish this file.'
        $options += '/DWithPortraits'
        $name = 'AveCorp-Event-Setup.exe'
    }

    cargo build --release --locked --target-dir target
    if ($LASTEXITCODE -ne 0) { throw 'Rust build failed' }

    $bootstrapper = Join-Path $PWD 'target\MicrosoftEdgeWebview2Setup.exe'
    if (-not (Test-Path -LiteralPath $bootstrapper)) {
        Invoke-WebRequest 'https://go.microsoft.com/fwlink/p/?LinkId=2124703' -OutFile $bootstrapper -TimeoutSec 90
    }
    $signature = Get-AuthenticodeSignature -FilePath $bootstrapper
    if ($signature.Status -ne 'Valid' -or $signature.SignerCertificate.Subject -notmatch '^CN=Microsoft Corporation,') {
        throw "Unexpected WebView2 bootstrapper signature. Check $bootstrapper and retry."
    }

    & $compiler @options (Join-Path $PSScriptRoot 'AveCorp.iss')
    if ($LASTEXITCODE -ne 0) { throw 'Inno Setup build failed' }
    Get-FileHash -LiteralPath "dist\$name" -Algorithm SHA256 | Format-List
}
finally {
    Pop-Location
}
