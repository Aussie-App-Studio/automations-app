# Alerts via Windows toast only if any fixed drive drops below 15% free space.
$ErrorActionPreference = 'SilentlyContinue'
function Show-AutoToast([string]$Title, [string]$Body) {
    try {
        [Windows.UI.Notifications.ToastNotificationManager, Windows.UI.Notifications, ContentType = WindowsRuntime] | Out-Null
        [Windows.Data.Xml.Dom.XmlDocument, Windows.Data.Xml.Dom.XmlDocument, ContentType = WindowsRuntime] | Out-Null
        $t = [System.Security.SecurityElement]::Escape($Title)
        $b = [System.Security.SecurityElement]::Escape($Body)
        $xml = New-Object Windows.Data.Xml.Dom.XmlDocument
        $xml.LoadXml("<toast><visual><binding template='ToastGeneric'><text>$t</text><text>$b</text></binding></visual></toast>")
        $toast = New-Object Windows.UI.Notifications.ToastNotification $xml
        $appId = '{1AC14E77-02E7-4E5D-B744-2EB1AE5198B7}\WindowsPowerShell\v1.0\powershell.exe'
        [Windows.UI.Notifications.ToastNotificationManager]::CreateToastNotifier($appId).Show($toast)
    } catch {}
}

$alerts = @()
Get-CimInstance Win32_LogicalDisk -Filter "DriveType=3" | ForEach-Object {
    if ($_.Size -gt 0) {
        $pct = [math]::Round(($_.FreeSpace / $_.Size) * 100, 1)
        $freeGB = [math]::Round($_.FreeSpace / 1GB, 1)
        if ($pct -lt 15) {
            $alerts += "$($_.DeviceID) has ${freeGB} GB free (${pct}%)"
        }
    }
}

if ($alerts.Count -gt 0) {
    Show-AutoToast "Low Disk Space" ($alerts -join "; ")
}
