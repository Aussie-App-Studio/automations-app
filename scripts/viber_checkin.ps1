# Briefly launches Viber to sync messages/notifications, then closes it if you aren't actively using it.
# If Viber is already running, closes it only if it's sitting idle in the background (not focused and not on a call).
$ErrorActionPreference = 'SilentlyContinue'

$viberExe = "$env:LOCALAPPDATA\Viber\Viber.exe"
if (-not (Test-Path $viberExe)) {
    exit 0
}

Add-Type @"
using System;
using System.Runtime.InteropServices;
public static class WinFocusCheckViber {
    [DllImport("user32.dll")]
    public static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")]
    public static extern uint GetWindowThreadProcessId(IntPtr hWnd, out uint lpdwProcessId);
}
"@

function Test-ProcessFocused([string]$ProcessName) {
    $hwnd = [WinFocusCheckViber]::GetForegroundWindow()
    if ($hwnd -eq [IntPtr]::Zero) { return $false }
    [uint32]$fgPid = 0
    [void][WinFocusCheckViber]::GetWindowThreadProcessId($hwnd, [ref]$fgPid)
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

function Test-ViberActive {
    return ((Test-ProcessFocused 'Viber') -or (Test-MicActive 'Viber'))
}

$existing = Get-Process -Name 'Viber' -ErrorAction SilentlyContinue
if ($existing) {
    # Already running: only close if it's idle in the background
    if (-not (Test-ViberActive)) {
        Stop-Process -Name 'Viber' -Force -ErrorAction SilentlyContinue
    }
    exit 0
}

# Not running: launch minimized briefly so notifications/messages sync
Start-Process -FilePath $viberExe -WindowStyle Minimized
Start-Sleep -Seconds 75

# Close only if the user didn't click into Viber or start a call
if (-not (Test-ViberActive)) {
    Stop-Process -Name 'Viber' -Force -ErrorAction SilentlyContinue
}
