# Silently upgrades installed apps via winget once a week and logs the summary.
$ErrorActionPreference = 'SilentlyContinue'

$logDir = "$env:LOCALAPPDATA\Automations\logs"
New-Item -ItemType Directory -Force -Path $logDir | Out-Null
$logFile = Join-Path $logDir "winget_updates.log"

$stamp = (Get-Date).ToString("yyyy-MM-dd HH:mm:ss")
Add-Content -Path $logFile -Value "=== Winget Upgrade Run: $stamp ==="

$output = & winget upgrade --all --silent --accept-package-agreements --accept-source-agreements --disable-interactivity 2>&1
if ($output) {
    $clean = $output | ForEach-Object { [string]$_ } | Where-Object { $_ -notmatch '^\s*[-\\|/]\s*$' -and $_.Trim().Length -gt 0 }
    Add-Content -Path $logFile -Value $clean
}
Add-Content -Path $logFile -Value ""

# Keep log file compact (last 400 lines)
$lines = Get-Content -Path $logFile -ErrorAction SilentlyContinue
if ($lines.Count -gt 400) {
    $lines | Select-Object -Last 400 | Set-Content -Path $logFile
}
