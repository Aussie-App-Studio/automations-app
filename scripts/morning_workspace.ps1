# Launches your chosen morning apps/URLs staggered a few seconds apart.
# Edit the $items list below to customize what opens on weekday mornings.
$ErrorActionPreference = 'SilentlyContinue'

$items = @(
    'shell:AppsFolder\MSTeams_8wekyb3d8bbwe!MSTeams'
    # Add your own URLs or app paths below, e.g.:
    # 'https://mail.google.com'
    # 'https://calendar.google.com'
)

foreach ($item in $items) {
    Start-Process $item
    Start-Sleep -Seconds 3
}
