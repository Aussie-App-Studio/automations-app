# Closes work apps on Friday evening unless focused or on an active call.
$ErrorActionPreference = 'SilentlyContinue'
$workApps = @('ms-teams', 'Zoom', 'OUTLOOK', 'olk', 'Slack')

Add-Type @"
using System;
using System.Runtime.InteropServices;
public static class WinFocusFri {
    [DllImport("user32.dll")]
    public static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")]
    public static extern uint GetWindowThreadProcessId(IntPtr hWnd, out uint lpdwProcessId);
}
"@

$hwnd = [WinFocusFri]::GetForegroundWindow()
[uint32]$fgPid = 0
if ($hwnd -ne [IntPtr]::Zero) { [void][WinFocusFri]::GetWindowThreadProcessId($hwnd, [ref]$fgPid) }
$fgName = if ($fgPid -gt 0) { (Get-Process -Id $fgPid -ErrorAction SilentlyContinue).ProcessName } else { '' }

$micRoots = @(
    'HKCU:\Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\microphone',
    'HKCU:\Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\microphone\NonPackaged'
)

foreach ($app in $workApps) {
    $procs = Get-Process -Name $app -ErrorAction SilentlyContinue
    if (-not $procs) { continue }
    if ($fgName -ieq $app) { continue }

    $micBusy = $false
    foreach ($r in $micRoots) {
        if (-not (Test-Path $r)) { continue }
        foreach ($k in (Get-ChildItem $r -ErrorAction SilentlyContinue)) {
            if ($k.PSChildName -imatch $app) {
                $p = Get-ItemProperty $k.PSPath -ErrorAction SilentlyContinue
                if ($p -and $p.LastUsedTimeStart -gt 0 -and $p.LastUsedTimeStop -eq 0) { $micBusy = $true }
            }
        }
    }
    if ($micBusy) { continue }

    foreach ($p in $procs) { try { [void]$p.CloseMainWindow() } catch {} }
    Start-Sleep -Seconds 2
    Stop-Process -Name $app -Force -ErrorAction SilentlyContinue
}
