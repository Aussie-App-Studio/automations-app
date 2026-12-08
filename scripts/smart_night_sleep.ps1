# Puts PC to sleep at 1:30 AM ONLY if idle 30+ min, no mic is active, and Steam/Tdarr are not busy.
$ErrorActionPreference = 'SilentlyContinue'

Add-Type @"
using System;
using System.Runtime.InteropServices;
public static class IdleCheck {
    [StructLayout(LayoutKind.Sequential)]
    struct LASTINPUTINFO { public uint cbSize; public uint dwTime; }
    [DllImport("user32.dll")]
    static extern bool GetLastInputInfo(ref LASTINPUTINFO plii);
    public static double GetIdleMinutes() {
        LASTINPUTINFO lii = new LASTINPUTINFO();
        lii.cbSize = (uint)Marshal.SizeOf(typeof(LASTINPUTINFO));
        if (!GetLastInputInfo(ref lii)) return 0;
        uint tick = (uint)Environment.TickCount;
        uint diff = unchecked(tick - lii.dwTime);
        return diff / 60000.0;
    }
}
"@

if ([IdleCheck]::GetIdleMinutes() -lt 30) { exit 0 }

# Skip if any app is actively using the microphone
$micRoots = @(
    'HKCU:\Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\microphone',
    'HKCU:\Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\microphone\NonPackaged'
)
foreach ($r in $micRoots) {
    if (-not (Test-Path $r)) { continue }
    foreach ($k in (Get-ChildItem $r -ErrorAction SilentlyContinue)) {
        $p = Get-ItemProperty $k.PSPath -ErrorAction SilentlyContinue
        if ($p -and $p.LastUsedTimeStart -gt 0 -and $p.LastUsedTimeStop -eq 0) { exit 0 }
    }
}

# Skip if Steam is downloading or running a game
$steamReg = Get-ItemProperty 'HKCU:\Software\Valve\Steam' -ErrorAction SilentlyContinue
if ($steamReg) {
    if ($steamReg.RunningAppID -gt 0) { exit 0 }
    if ($steamReg.SteamPath) {
        $dl = Join-Path $steamReg.SteamPath 'steamapps\downloading'
        if ((Test-Path $dl) -and (Get-ChildItem $dl -ErrorAction SilentlyContinue | Measure-Object).Count -gt 0) { exit 0 }
    }
}

# Skip if Tdarr ffmpeg/handbrake transcoding is active
if (Get-Process -Name 'ffmpeg', 'HandBrakeCLI', 'Tdarr_Node' -ErrorAction SilentlyContinue) { exit 0 }

Add-Type -AssemblyName System.Windows.Forms
[System.Windows.Forms.Application]::SetSuspendState([System.Windows.Forms.PowerState]::Suspend, $false, $false) | Out-Null
