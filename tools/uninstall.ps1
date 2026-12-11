# Go EV-typing. Chay trong PowerShell quyen Administrator:
#   powershell -ExecutionPolicy Bypass -File tools\uninstall.ps1
#Requires -RunAsAdministrator
$ErrorActionPreference = 'Stop'
$base = Join-Path $env:ProgramFiles 'EVtyping'
if (-not (Test-Path $base)) { Write-Host 'EV-typing chua duoc cai.'; return }
Get-ChildItem $base -Directory | ForEach-Object {
    $dll = Join-Path $_.FullName 'ev_tsf.dll'
    if (Test-Path $dll) { Start-Process regsvr32.exe -ArgumentList '/s', '/u', "`"$dll`"" -Wait }
}
Remove-Item $base -Recurse -Force -ErrorAction SilentlyContinue
if (Test-Path $base) {
    Write-Warning "Mot so file con bi ung dung giu; dang xuat roi xoa $base."
} else {
    Write-Host 'Da go EV-typing.'
}
