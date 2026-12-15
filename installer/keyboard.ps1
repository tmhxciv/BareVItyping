# Adds or removes the EV-typing keyboards in the current user's Windows language list.
#   keyboard.ps1 -Add Vni,Telex   adds Vietnamese if missing (with EV-typing keyboards only)
#   keyboard.ps1 -Remove          removes every EV-typing keyboard
# The installer runs it; it can also be run by hand in a normal (not elevated) PowerShell.
param([string[]]$Add = @(), [switch]$Remove)
$ErrorActionPreference = 'Stop'

$clsid = '{6887DDFF-07C1-444C-BDD2-9B0C95ADF68D}'
$profiles = @{
    Vni   = '{D27EBF84-4B50-49C1-8F7D-704480E76BDA}'
    Telex = '{417737CC-0643-421C-9544-1EEA55A067E6}'
}
$ours = @($profiles.Values | ForEach-Object { "042A:$clsid$_" })
$list = Get-WinUserLanguageList

if ($Remove) {
    $changed = $false
    foreach ($lang in @($list)) {
        $removed = $false
        foreach ($tip in @($lang.InputMethodTips)) {
            if ($ours -contains $tip) {
                [void]$lang.InputMethodTips.Remove($tip)
                $removed = $true
            }
        }
        # A language with no keyboard left cannot stay in the list.
        if ($removed -and $lang.InputMethodTips.Count -eq 0) { [void]$list.Remove($lang) }
        $changed = $changed -or $removed
    }
    if ($changed) { Set-WinUserLanguageList $list -Force }
    Write-Host 'EV-typing keyboards removed.'
    return
}

$methods = @($Add | ForEach-Object { $_ -split ',' } | ForEach-Object { $_.Trim() } | Where-Object { $_ })
if ($methods.Count -eq 0) { throw 'Use -Add Vni,Telex or -Remove.' }
foreach ($m in $methods) {
    if (-not $profiles.ContainsKey($m)) { throw "Unknown input method '$m' (use Vni or Telex)." }
}

$vi = $list | Where-Object { $_.LanguageTag -like 'vi*' } | Select-Object -First 1
if (-not $vi) {
    $list.Add('vi')
    $vi = $list | Where-Object { $_.LanguageTag -like 'vi*' } | Select-Object -First 1
    # Only EV-typing, not the default Microsoft Vietnamese keyboard.
    $vi.InputMethodTips.Clear()
}
foreach ($m in $methods) {
    $tip = "042A:$clsid$($profiles[$m])"
    if (-not ($vi.InputMethodTips -contains $tip)) { $vi.InputMethodTips.Add($tip) }
}
Set-WinUserLanguageList $list -Force
Write-Host "EV-typing keyboards added: $($methods -join ', ')."
