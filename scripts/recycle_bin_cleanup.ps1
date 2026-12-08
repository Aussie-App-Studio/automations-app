# Permanently removes Recycle Bin items that have been deleted for more than 30 days.
$ErrorActionPreference = 'SilentlyContinue'

$cutoff = (Get-Date).AddDays(-30)
$shell = New-Object -ComObject Shell.Application
$bin = $shell.NameSpace(0xA) # Recycle Bin

if (-not $bin) { exit 0 }

foreach ($item in @($bin.Items())) {
    $dateDeleted = $item.ExtendedProperty("System.Recycle.DateDeleted")
    if ($dateDeleted -and ($dateDeleted -is [DateTime]) -and ($dateDeleted -lt $cutoff)) {
        try {
            if (Test-Path -LiteralPath $item.Path) {
                Remove-Item -LiteralPath $item.Path -Recurse -Force -ErrorAction SilentlyContinue
            }
        } catch {}
    }
}
