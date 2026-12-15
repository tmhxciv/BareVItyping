# Checks that EV-typing is installed (default) or fully removed (-ExpectRemoved). Read-only.
#   powershell -ExecutionPolicy Bypass -File tools\verify-install.ps1 [-ExpectRemoved]
# Exit code = number of failed checks.
param([switch]$ExpectRemoved)

$clsid = '{6887DDFF-07C1-444C-BDD2-9B0C95ADF68D}'
$profiles = @('{D27EBF84-4B50-49C1-8F7D-704480E76BDA}', '{417737CC-0643-421C-9544-1EEA55A067E6}')
$uninstallKey = 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\{6888E801-FC12-41E0-B50E-0EE5EA13FF25}_is1'
$base = Join-Path $env:ProgramFiles 'EVtyping'
$cfg = Join-Path $env:ProgramData 'EVtyping'
$script:failed = 0

function Check([string]$name, [bool]$ok) {
    if ($ok) { Write-Host "PASS  $name" } else { Write-Host "FAIL  $name"; $script:failed++ }
}

function Has-Sid([string]$path, [string]$sid, [string]$right) {
    if (-not (Test-Path $path)) { return $false }
    # Read rules as SIDs: names such as ALL APPLICATION PACKAGES cannot be translated back.
    $rules = (Get-Acl $path).GetAccessRules($true, $true, [Security.Principal.SecurityIdentifier])
    foreach ($rule in $rules) {
        if ($rule.IdentityReference.Value -eq $sid -and $rule.AccessControlType -eq 'Allow' -and
            $rule.FileSystemRights.ToString() -match $right) { return $true }
    }
    return $false
}

$pending = (Get-ItemProperty 'HKLM:\SYSTEM\CurrentControlSet\Control\Session Manager' -ErrorAction SilentlyContinue).PendingFileRenameOperations -join "`n"
$dlls = @(Get-ChildItem $base -Recurse -Filter 'ev_tsf.dll' -ErrorAction SilentlyContinue |
    Where-Object { $pending -notlike "*$($_.FullName)*" })
$inproc = (Get-ItemProperty "HKLM:\SOFTWARE\Classes\CLSID\$clsid\InprocServer32" -ErrorAction SilentlyContinue).'(default)'
$tipRoot = "HKLM:\SOFTWARE\Microsoft\CTF\TIP\$clsid\LanguageProfile\0x0000042a"
$uninstall = Get-ItemProperty $uninstallKey -ErrorAction SilentlyContinue
$tips = @((Get-WinUserLanguageList).InputMethodTips | Where-Object { $_ -like "*$clsid*" })

if ($ExpectRemoved) {
    Check 'COM registration removed' (-not $inproc)
    Check 'Keyboard profiles removed' (-not (Test-Path $tipRoot))
    Check 'Apps & features entry removed' (-not $uninstall)
    Check 'No DLL left (except ones deleted at restart)' ($dlls.Count -eq 0)
    Check 'No EV-typing keyboard in the language list' ($tips.Count -eq 0)
    Write-Host ("INFO  Settings file kept: {0}" -f (Test-Path (Join-Path $cfg 'config.toml')))
} else {
    Check 'COM registration points to an existing DLL' ($inproc -and (Test-Path $inproc))
    $newest = $dlls | Sort-Object { $_.Directory.CreationTime } | Select-Object -Last 1
    Check 'Registered DLL is the newest build' ($newest -and $inproc -eq $newest.FullName)
    foreach ($p in $profiles) { Check "Keyboard profile $p registered" (Test-Path "$tipRoot\$p") }
    Check 'uninstall-BareVItyping.exe present' (Test-Path (Join-Path $base 'uninstall-BareVItyping.exe'))
    Check 'Apps & features entry present' ($uninstall -and $uninstall.DisplayVersion)
    if ($uninstall) { Write-Host "INFO  Installed version: $($uninstall.DisplayVersion)" }
    Check 'Only one build folder left (others deleted or pending restart)' ($dlls.Count -eq 1)
    Check 'Store apps can read the install folder' (Has-Sid $base 'S-1-15-2-1' 'Read')
    Check 'Users can modify the settings folder' (Has-Sid $cfg 'S-1-5-32-545' 'Modify')
    Check 'Store apps can modify the settings folder' (Has-Sid $cfg 'S-1-15-2-1' 'Modify')
    Check 'Settings folder has low integrity' ((icacls $cfg | Out-String) -match 'Low Mandatory Level')
    Write-Host "INFO  EV-typing keyboards in the language list: $($tips.Count)"
}
exit $script:failed
