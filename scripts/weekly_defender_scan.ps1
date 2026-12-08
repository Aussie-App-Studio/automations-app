# Runs a low-priority Windows Defender Quick Scan.
$ErrorActionPreference = 'SilentlyContinue'
Start-MpScan -ScanType QuickScan
