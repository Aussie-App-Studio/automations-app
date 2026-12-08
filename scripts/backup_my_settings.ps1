# Saves a compact local backup of your automation scripts, scheduled tasks, and browser bookmarks
# into Documents\My PC Backups (keeps the last 4 weekly snapshots).
$ErrorActionPreference = 'SilentlyContinue'

$backupRoot = Join-Path ([Environment]::GetFolderPath('MyDocuments')) 'My PC Backups'
New-Item -ItemType Directory -Force -Path $backupRoot | Out-Null

$stamp = (Get-Date).ToString('yyyy-MM-dd')
$staging = Join-Path $env:TEMP "my_pc_backup_staging_$stamp"
if (Test-Path $staging) { Remove-Item -Recurse -Force $staging }
New-Item -ItemType Directory -Force -Path $staging | Out-Null

# 1. Automation scripts
$scriptsSrc = "$env:LOCALAPPDATA\Automations\scripts"
if (Test-Path $scriptsSrc) {
    Copy-Item -Recurse -Force $scriptsSrc (Join-Path $staging 'scripts')
}

# 2. Export custom root scheduled tasks as XML
$tasksOut = Join-Path $staging 'scheduled_tasks'
New-Item -ItemType Directory -Force -Path $tasksOut | Out-Null
$vendorRegex = '^(MicrosoftEdgeUpdate|BraveSoftwareUpdate|GoogleUpdate|OneDrive |ZoomUpdateTask|NVIDIA App SelfUpdate|NvProfileUpdater|Adobe|Opera |Mozilla )'
Get-ScheduledTask -TaskPath '\' | Where-Object { $_.TaskName -notmatch $vendorRegex } | ForEach-Object {
    $xml = Export-ScheduledTask -TaskName $_.TaskName -TaskPath '\'
    if ($xml) {
        $safe = $_.TaskName -replace '[\\/:*?"<>|]', '_'
        Set-Content -Path (Join-Path $tasksOut "$safe.xml") -Value $xml -Encoding UTF8
    }
}

# 3. Browser bookmarks (Brave & Chrome)
$bmOut = Join-Path $staging 'bookmarks'
New-Item -ItemType Directory -Force -Path $bmOut | Out-Null
$braveBm = "$env:LOCALAPPDATA\BraveSoftware\Brave-Browser\User Data\Default\Bookmarks"
if (Test-Path $braveBm) { Copy-Item -Force $braveBm (Join-Path $bmOut 'Brave_Bookmarks.json') }
$chromeBm = "$env:LOCALAPPDATA\Google\Chrome\User Data\Default\Bookmarks"
if (Test-Path $chromeBm) { Copy-Item -Force $chromeBm (Join-Path $bmOut 'Chrome_Bookmarks.json') }

# 4. Short restore guide
@"
My PC Settings Backup ($stamp)
- scripts/: Copy into %LOCALAPPDATA%\Automations\scripts\
- scheduled_tasks/: Import any .xml file in Task Scheduler (Action -> Import Task)
- bookmarks/: Restore into Brave or Chrome User Data\Default\Bookmarks
"@ | Set-Content -Path (Join-Path $staging 'README.txt') -Encoding UTF8

# Zip it up
$zipPath = Join-Path $backupRoot "My_PC_Settings_$stamp.zip"
if (Test-Path $zipPath) { Remove-Item -Force $zipPath }
Compress-Archive -Path "$staging\*" -DestinationPath $zipPath -CompressionLevel Optimal
Remove-Item -Recurse -Force $staging

# Keep only the 4 most recent backups
Get-ChildItem -Path $backupRoot -Filter 'My_PC_Settings_*.zip' |
    Sort-Object LastWriteTime -Descending |
    Select-Object -Skip 4 |
    Remove-Item -Force
