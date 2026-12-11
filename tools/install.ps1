# Cai EV-typing (DLL TSF) cho may ca nhan. Chay trong PowerShell quyen Administrator:
#   powershell -ExecutionPolicy Bypass -File tools\install.ps1
# Moi lan cai la mot thu muc phien ban moi, vi DLL cu co the dang bi cac ung dung giu.
#   Them -SkipBuild neu da build san bang `cargo build --release -p ev-tsf`.
#Requires -RunAsAdministrator
param([switch]$SkipBuild)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$base = Join-Path $env:ProgramFiles 'EVtyping'

if (-not $SkipBuild) {
    Push-Location $root
    try { cargo build --release -p ev-tsf; if ($LASTEXITCODE -ne 0) { throw 'cargo build that bai' } }
    finally { Pop-Location }
}

$dll = Join-Path $root 'target\release\ev_tsf.dll'
$version = Get-Date -Format 'yyyyMMdd-HHmmss'
$dest = Join-Path $base $version
New-Item -ItemType Directory -Force $dest | Out-Null
Copy-Item $dll $dest

# Cho phep ung dung Store/UWP (Notepad Win11, o tim kiem Start...) nap DLL.
icacls $base /grant '*S-1-15-2-1:(OI)(CI)(RX)' /T /Q | Out-Null

# Thu muc cau hinh dung chung (danh sach app go tieng Viet/Anh). Moi ung dung, ke ca app Store
# chay sandbox (integrity thap), deu phai doc ghi duoc.
$cfg = Join-Path $env:ProgramData 'EVtyping'
New-Item -ItemType Directory -Force $cfg | Out-Null
icacls $cfg /grant '*S-1-5-32-545:(OI)(CI)M' '*S-1-15-2-1:(OI)(CI)M' /Q | Out-Null
icacls $cfg /setintegritylevel '(OI)(CI)low' /Q | Out-Null

# Go dang ky cac phien ban cu (cung CLSID) truoc khi dang ky ban moi.
Get-ChildItem $base -Directory | Where-Object Name -ne $version | ForEach-Object {
    $old = Join-Path $_.FullName 'ev_tsf.dll'
    if (Test-Path $old) { Start-Process regsvr32.exe -ArgumentList '/s', '/u', "`"$old`"" -Wait }
}

$p = Start-Process regsvr32.exe -ArgumentList '/s', "`"$(Join-Path $dest 'ev_tsf.dll')`"" -Wait -PassThru
if ($p.ExitCode -ne 0) { throw "regsvr32 that bai, ma loi $($p.ExitCode)" }
Write-Host "Da cai EV-typing vao $dest"

# Don thu muc cu; thu muc nao con bi ung dung giu thi de lan sau.
Get-ChildItem $base -Directory | Where-Object Name -ne $version | ForEach-Object {
    Remove-Item $_.FullName -Recurse -Force -ErrorAction SilentlyContinue
}

$hasVi = (Get-WinUserLanguageList) | Where-Object { $_.LanguageTag -like 'vi*' }
if (-not $hasVi) {
    Write-Warning 'Chua co ngon ngu Tieng Viet trong Windows. Vao Settings > Time & language > Language & region > Add a language > Tieng Viet, roi them ban phim EV-typing.'
} else {
    Write-Host 'Bat bo go: Settings > Time & language > Language & region > Tieng Viet > Language options > Add a keyboard > EV-typing. Doi ban phim bang Win+Space.'
}
