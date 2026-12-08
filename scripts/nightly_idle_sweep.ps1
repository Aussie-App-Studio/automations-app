# Closes idle RAM-heavy background apps late at night (never touches browsers).
# Skips any app that is currently focused, using the microphone, or (for Steam) running/downloading a game.
$ErrorActionPreference = 'SilentlyContinue'

$targetApps = @(
    'steam',
    'Zoom',
    'Discord',
    'Spotify',
    'EpicGamesLauncher',
    'Slack',
    'Telegram',
    'ms-teams',
    'Viber'
)

Add-Type @"
using System;
using System.Runtime.InteropServices;
public static class WinFocusSweep {
    [DllImport("user32.dll")]
    public static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")]
    public static extern uint GetWindowThreadProcessId(IntPtr hWnd, out uint lpdwProcessId);
}
"@

function Get-ForegroundProcessName {
    $hwnd = [WinFocusSweep]::GetForegroundWindow()
    if ($hwnd -eq [IntPtr]::Zero) { return '' }
    [uint32]$fgPid = 0
    [void][WinFocusSweep]::GetWindowThreadProcessId($hwnd, [ref]$fgPid)
    if ($fgPid -eq 0) { return '' }
    $p = Get-Process -Id $fgPid -ErrorAction SilentlyContinue
    if ($p) { return $p.ProcessName }
    return ''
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

function Test-SteamBusy {
    $steamReg = Get-ItemProperty 'HKCU:\Software\Valve\Steam' -ErrorAction SilentlyContinue
    if ($steamReg -and $steamReg.RunningAppID -gt 0) {
        return $true
    }
    if ($steamReg -and $steamReg.SteamPath) {
        $dlDir = Join-Path $steamReg.SteamPath 'steamapps\downloading'
        if ((Test-Path $dlDir) -and (Get-ChildItem $dlDir -ErrorAction SilentlyContinue | Measure-Object).Count -gt 0) {
            return $true
        }
    }
    return $false
}

$fgName = Get-ForegroundProcessName

foreach ($app in $targetApps) {
    $procs = Get-Process -Name $app -ErrorAction SilentlyContinue
    if (-not $procs) { continue }

    if ($fgName -ieq $app) { continue }
    if (Test-MicActive $app) { continue }
    if ($app -ieq 'steam' -and (Test-SteamBusy)) { continue }

    # Try graceful close first, then force-close lingering tray process
    foreach ($p in $procs) {
        try { [void]$p.CloseMainWindow() } catch {}
    }
    Start-Sleep -Seconds 3
    Stop-Process -Name $app -Force -ErrorAction SilentlyContinue
}
