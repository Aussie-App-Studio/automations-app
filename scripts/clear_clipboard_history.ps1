# Clears the current Windows clipboard and clipboard history overnight.
$ErrorActionPreference = 'SilentlyContinue'
Set-Clipboard -Value $null
try {
    [Windows.ApplicationModel.DataTransfer.Clipboard, Windows.ApplicationModel.DataTransfer, ContentType = WindowsRuntime] | Out-Null
    [Windows.ApplicationModel.DataTransfer.Clipboard]::ClearHistory() | Out-Null
} catch {}
