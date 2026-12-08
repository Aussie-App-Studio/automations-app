# Cleans bloated cache folders for Teams, Discord, Spotify, and NVIDIA DXCache when those apps are not running.
$ErrorActionPreference = 'SilentlyContinue'

$appCaches = @(
    @{ Proc = 'Discord';  Paths = @("$env:APPDATA\discord\Cache", "$env:APPDATA\discord\Code Cache", "$env:APPDATA\discord\GPUCache") },
    @{ Proc = 'Spotify';  Paths = @("$env:LOCALAPPDATA\Spotify\Storage") },
    @{ Proc = 'ms-teams'; Paths = @("$env:LOCALAPPDATA\Packages\MSTeams_8wekyb3d8bbwe\LocalCache\Microsoft\MSTeams\EBWebView\Default\Cache") }
)

foreach ($entry in $appCaches) {
    if (Get-Process -Name $entry.Proc -ErrorAction SilentlyContinue) { continue }
    foreach ($p in $entry.Paths) {
        if (Test-Path $p) {
            Get-ChildItem -Path $p -Force -ErrorAction SilentlyContinue | Remove-Item -Recurse -Force -ErrorAction SilentlyContinue
        }
    }
}

# Stale NVIDIA DXCache (>14 days)
$dxCache = "$env:LOCALAPPDATA\NVIDIA\DXCache"
if (Test-Path $dxCache) {
    $cutoff = (Get-Date).AddDays(-14)
    Get-ChildItem -Path $dxCache -File -ErrorAction SilentlyContinue |
        Where-Object { $_.LastWriteTime -lt $cutoff } |
        Remove-Item -Force -ErrorAction SilentlyContinue
}
