# Automatically switches Windows & app theme: Light (7:00 AM - 6:59 PM) / Dark (7:00 PM - 6:59 AM).
$ErrorActionPreference = 'SilentlyContinue'

$hour = (Get-Date).Hour
$useLight = if ($hour -ge 7 -and $hour -lt 19) { 1 } else { 0 }

$regPath = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize'
Set-ItemProperty -Path $regPath -Name 'AppsUseLightTheme' -Value $useLight -Type DWord
Set-ItemProperty -Path $regPath -Name 'SystemUsesLightTheme' -Value $useLight -Type DWord

# Notify Windows Explorer of theme change
Add-Type @"
using System;
using System.Runtime.InteropServices;
public static class ThemeNotify {
    [DllImport("user32.dll", CharSet = CharSet.Auto)]
    public static extern IntPtr SendMessageTimeout(IntPtr hWnd, uint Msg, UIntPtr wParam, string lParam, uint fuFlags, uint uTimeout, out UIntPtr lpdwResult);
}
"@
[UIntPtr]$res = [UIntPtr]::Zero
[void][ThemeNotify]::SendMessageTimeout([IntPtr]0xffff, 0x001A, [UIntPtr]::Zero, "ImmersiveColorSet", 2, 1000, [ref]$res)
