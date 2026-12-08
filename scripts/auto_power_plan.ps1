# Switches Windows power plan: Power Saver (11 PM - 7:59 AM) / Balanced (8 AM - 10:59 PM).
$ErrorActionPreference = 'SilentlyContinue'
$hour = (Get-Date).Hour
$powerSaver = 'a1841308-3541-4fab-bc81-f71556f20b4a'
$balanced   = '381b4222-f694-41f0-9685-ff5bb260df2e'

$target = if ($hour -ge 23 -or $hour -lt 8) { $powerSaver } else { $balanced }
& powercfg.exe /setactive $target 2>$null | Out-Null
