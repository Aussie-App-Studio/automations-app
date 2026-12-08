# Creates a Windows System Restore Point (requires Administrator privileges when enabled).
$ErrorActionPreference = 'SilentlyContinue'
$stamp = (Get-Date).ToString('yyyy-MM-dd')
Checkpoint-Computer -Description "Weekly Auto Restore Point ($stamp)" -RestorePointType 'MODIFY_SETTINGS'
