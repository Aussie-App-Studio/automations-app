# Removes stale files (>7 days) from user %TEMP% and CrashDumps.
$ErrorActionPreference = 'SilentlyContinue'
$cutoff = (Get-Date).AddDays(-7)
$targets = @($env:TEMP, "$env:LOCALAPPDATA\CrashDumps")

foreach ($dir in $targets) {
    if (-not (Test-Path $dir)) { continue }
    Get-ChildItem -Path $dir -Recurse -Force -ErrorAction SilentlyContinue |
        Where-Object { -not $_.PSIsContainer -and $_.LastWriteTime -lt $cutoff } |
        Remove-Item -Force -ErrorAction SilentlyContinue
}
