# Checks physical drive health and pops a toast alert only if a drive is degraded or unhealthy.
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

$bad = Get-PhysicalDisk | Where-Object { $_.HealthStatus -ne 'Healthy' }
if ($bad) {
    $names = ($bad | ForEach-Object { "$($_.FriendlyName) ($($_.HealthStatus))" }) -join '; '
    Show-AutoToast "Drive Health Warning" $names
}
