# Stops Microsoft Teams only if you are not actively focused on it or using the microphone (in a call).
$ErrorActionPreference = 'SilentlyContinue'

$teamsProcs = Get-Process -Name 'ms-teams' -ErrorAction SilentlyContinue
if (-not $teamsProcs) {
    exit 0
}

Add-Type @"
using System;
using System.Runtime.InteropServices;
public static class WinFocusCheck {
    [DllImport("user32.dll")]
    public static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")]
    public static extern uint GetWindowThreadProcessId(IntPtr hWnd, out uint lpdwProcessId);
}
"@

function Test-ProcessFocused([string]$ProcessName) {
    $hwnd = [WinFocusCheck]::GetForegroundWindow()
    if ($hwnd -eq [IntPtr]::Zero) { return $false }
    [uint32]$fgPid = 0
    [void][WinFocusCheck]::GetWindowThreadProcessId($hwnd, [ref]$fgPid)
    if ($fgPid -eq 0) { return $false }
    $fgProc = Get-Process -Id $fgPid -ErrorAction SilentlyContinue
    return ($fgProc -and $fgProc.ProcessName -ieq $ProcessName)
}

function Test-MicActive([string]$NamePattern) {
    $roots = @(
        'HKCU:\Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\microphone',
        'HKCU:\Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\microphone\NonPackaged'
    )
    foreach ($root in $roots) {
        if (-not (Test-Path $root)) { continue }
        foreach ($key in (Get-ChildItem $root -ErrorAction SilentlyContinue)) {
            if ($key.PSChildName -imatch $NamePattern) {
                $props = Get-ItemProperty $key.PSPath -ErrorAction SilentlyContinue
                if ($props -and $props.LastUsedTimeStart -gt 0 -and $props.LastUsedTimeStop -eq 0) {
                    return $true
                }
            }
        }
    }
    return $false
}

if ((Test-ProcessFocused 'ms-teams') -or (Test-MicActive 'MSTeams|ms-teams')) {
    # Actively in use or on a call — skip stopping
    exit 0
}

Stop-Process -Name 'ms-teams' -Force -ErrorAction SilentlyContinue
