# Removes leftover empty folders in Downloads and Desktop.
$ErrorActionPreference = 'SilentlyContinue'
$roots = @(
    (Join-Path $env:USERPROFILE 'Downloads'),
    ([Environment]::GetFolderPath('Desktop'))
)

foreach ($r in $roots) {
    if (-not (Test-Path $r)) { continue }
    Get-ChildItem -Path $r -Directory -ErrorAction SilentlyContinue | Where-Object {
        (Get-ChildItem -LiteralPath $_.FullName -Force -ErrorAction SilentlyContinue | Measure-Object).Count -eq 0
    } | Remove-Item -Force -ErrorAction SilentlyContinue
}
