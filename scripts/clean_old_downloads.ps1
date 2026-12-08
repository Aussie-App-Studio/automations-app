# Sends files in Downloads older than 30 days to the Recycle Bin (safe, reversible).
$ErrorActionPreference = 'SilentlyContinue'
Add-Type -AssemblyName Microsoft.VisualBasic
$downloads = Join-Path $env:USERPROFILE 'Downloads'
$cutoff = (Get-Date).AddDays(-30)
if (-not (Test-Path $downloads)) { exit 0 }

Get-ChildItem -Path $downloads -File | Where-Object { $_.LastWriteTime -lt $cutoff } | ForEach-Object {
    try {
        [Microsoft.VisualBasic.FileIO.FileSystem]::DeleteFile(
            $_.FullName,
            [Microsoft.VisualBasic.FileIO.UIOption]::OnlyErrorDialogs,
            [Microsoft.VisualBasic.FileIO.RecycleOption]::SendToRecycleBin
        )
    } catch {}
}
