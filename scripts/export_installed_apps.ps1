# Exports your installed apps list via winget into Documents\My PC Backups\my_installed_apps.json
# so you can reinstall everything on a new PC with: winget import my_installed_apps.json
$ErrorActionPreference = 'SilentlyContinue'
$backupRoot = Join-Path ([Environment]::GetFolderPath('MyDocuments')) 'My PC Backups'
New-Item -ItemType Directory -Force -Path $backupRoot | Out-Null
$outFile = Join-Path $backupRoot 'my_installed_apps.json'
& winget export -o $outFile --accept-source-agreements --disable-interactivity | Out-Null
