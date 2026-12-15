# Go EV-typing. Chay trong PowerShell quyen Administrator:
#   powershell -ExecutionPolicy Bypass -File tools\uninstall.ps1
#Requires -RunAsAdministrator
$ErrorActionPreference = 'Stop'
$base = Join-Path $env:ProgramFiles 'EVtyping'
if (-not (Test-Path $base)) { Write-Host 'EV-typing chua duoc cai.'; return }
# Installed with the setup program: let its uninstaller do the work, so Apps & features stays in sync.
$unins = Get-ChildItem $base -Filter 'unins???.exe' -File -ErrorAction SilentlyContinue | Select-Object -First 1
if ($unins) {
    $p = Start-Process $unins.FullName -ArgumentList '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART' -Wait -PassThru
    Write-Host "Uninstaller finished with exit code $($p.ExitCode)."
    return
}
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
