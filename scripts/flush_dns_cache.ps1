# Flushes the Windows DNS resolver cache to prevent stale lookups.
$ErrorActionPreference = 'SilentlyContinue'
& ipconfig.exe /flushdns | Out-Null
