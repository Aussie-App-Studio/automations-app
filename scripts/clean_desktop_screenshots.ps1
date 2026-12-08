# Moves loose PNG/JPG images older than 14 days from Desktop into Pictures\Screenshots\Archive.
$ErrorActionPreference = 'SilentlyContinue'
$desktop = [Environment]::GetFolderPath('Desktop')
$archive = Join-Path ([Environment]::GetFolderPath('MyPictures')) 'Screenshots\Archive'
$cutoff = (Get-Date).AddDays(-14)

$files = Get-ChildItem -Path $desktop -File | Where-Object {
    ($_.Extension -imatch '^\.(png|jpg|jpeg)$') -and ($_.LastWriteTime -lt $cutoff)
}
if ($files) {
    New-Item -ItemType Directory -Force -Path $archive | Out-Null
    foreach ($f in $files) {
        $dest = Join-Path $archive $f.Name
        if (-not (Test-Path $dest)) {
            Move-Item -LiteralPath $f.FullName -Destination $dest -ErrorAction SilentlyContinue
        }
    }
}
