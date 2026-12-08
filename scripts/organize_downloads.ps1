# Sorts loose files in Downloads older than 3 days into subfolders by type.
$ErrorActionPreference = 'SilentlyContinue'
$downloads = Join-Path $env:USERPROFILE 'Downloads'
$cutoff = (Get-Date).AddDays(-3)
if (-not (Test-Path $downloads)) { exit 0 }

$map = @{
    'Installers' = @('.exe', '.msi', '.msix', '.appx', '.dmg')
    'Images'     = @('.png', '.jpg', '.jpeg', '.gif', '.webp', '.svg', '.bmp', '.ico')
    'Documents'  = @('.pdf', '.doc', '.docx', '.xls', '.xlsx', '.ppt', '.pptx', '.txt', '.md', '.csv')
    'Archives'   = @('.zip', '.7z', '.rar', '.tar', '.gz', '.iso')
    'Videos'     = @('.mp4', '.mkv', '.mov', '.avi', '.webm')
    'Audio'      = @('.mp3', '.wav', '.flac', '.m4a', '.ogg')
}

Get-ChildItem -Path $downloads -File | Where-Object { $_.LastWriteTime -lt $cutoff } | ForEach-Object {
    $ext = $_.Extension.ToLower()
    foreach ($folder in $map.Keys) {
        if ($map[$folder] -contains $ext) {
            $destDir = Join-Path $downloads $folder
            New-Item -ItemType Directory -Force -Path $destDir | Out-Null
            $dest = Join-Path $destDir $_.Name
            if (-not (Test-Path $dest)) {
                Move-Item -LiteralPath $_.FullName -Destination $dest -ErrorAction SilentlyContinue
            }
            break
        }
    }
}
