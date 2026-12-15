# Builds the EV-typing installer: dist\BareVItyping-Setup-<version>.exe
#   powershell -ExecutionPolicy Bypass -File tools\build-installer.ps1 [-SkipBuild]
# Needs Rust (MSVC) and Inno Setup 6.7 or later: winget install --id JRSoftware.InnoSetup -e
# Does not need Administrator.
param([switch]$SkipBuild)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot

function Find-Iscc {
    $cmd = Get-Command ISCC.exe -ErrorAction SilentlyContinue
    if ($cmd) { return $cmd.Source }
    $bases = @($env:ProgramFiles, ${env:ProgramFiles(x86)}, (Join-Path $env:LOCALAPPDATA 'Programs')) |
        Where-Object { $_ }
    foreach ($base in $bases) {
        $dirs = Get-ChildItem $base -Directory -Filter 'Inno Setup*' -ErrorAction SilentlyContinue |
            Sort-Object Name -Descending
        foreach ($dir in $dirs) {
            $exe = Join-Path $dir.FullName 'ISCC.exe'
            if (Test-Path $exe) { return $exe }
        }
    }
    return $null
}

$iscc = Find-Iscc
if (-not $iscc) {
    Write-Error 'Inno Setup was not found. Install it with: winget install --id JRSoftware.InnoSetup -e'
    exit 1
}

if (-not $SkipBuild) {
    Push-Location $root
    try {
        cargo build --release -p ev-tsf -p ev-uninstall
        if ($LASTEXITCODE -ne 0) { throw 'cargo build failed' }
    } finally { Pop-Location }
}

$cargo = Get-Content (Join-Path $root 'Cargo.toml') -Raw
if ($cargo -notmatch '(?m)^version\s*=\s*"([^"]+)"') { throw 'No version found in Cargo.toml' }
$version = $Matches[1]
$stamp = Get-Date -Format 'yyyyMMddHHmmss'

& $iscc "/DAppVersion=$version" "/DBuildStamp=$stamp" (Join-Path $root 'installer\evtyping.iss')
if ($LASTEXITCODE -ne 0) { throw "Inno Setup failed with exit code $LASTEXITCODE" }
$out = Join-Path $root "dist\BareVItyping-Setup-$version.exe"
Write-Host "Installer: $out"
