# StratumTester Diagnostic Script
Write-Host "=== StratumTester Diagnostic Runner ===" -ForegroundColor Cyan

$env:RUST_LOG = "debug"
Write-Host "[1/4] RUST_LOG=debug set" -ForegroundColor Green

$relExePath = ".\src-tauri\target\debug\stratum-tester.exe"
if (-not (Test-Path $relExePath)) {
    Write-Host "[ERROR] File not found: $relExePath" -ForegroundColor Red
    exit 1
}
$exePath = (Resolve-Path $relExePath).Path
Write-Host "[2/4] Executable: $exePath" -ForegroundColor Green

$internalLogDir = Join-Path $env:APPDATA "StratumTester\logs"
Write-Host "[3/4] Log directory: $internalLogDir" -ForegroundColor Green

Write-Host ""
Write-Host "INSTRUCTIONS:" -ForegroundColor Yellow
Write-Host "1. App will open in new window" -ForegroundColor White
Write-Host "2. Configure and RUN the test" -ForegroundColor White
Write-Host "3. WAIT for completion" -ForegroundColor White
Write-Host "4. CLOSE the app to continue" -ForegroundColor White
Write-Host ""
Write-Host "Press Enter to start..." -ForegroundColor Cyan
$null = Read-Host

Write-Host "Starting..." -ForegroundColor Green
Start-Process -FilePath $exePath -Wait

Write-Host "App closed" -ForegroundColor Green
Write-Host "[4/4] Retrieving logs..." -ForegroundColor Cyan

if (Test-Path $internalLogDir) {
    $latestLog = Get-ChildItem -Path $internalLogDir -Filter "*.log*" | Sort-Object LastWriteTime -Descending | Select-Object -First 1
    
    if ($latestLog) {
        $timestamp = Get-Date -Format "yyyy-MM-dd_HH-mm-ss"
        $destLogFile = "diagnostic-log_$timestamp.txt"
        $destPath = Join-Path (Get-Location) $destLogFile
        
        Copy-Item $latestLog.FullName -Destination $destPath
        Write-Host "Success! Saved to: $destPath" -ForegroundColor Green
        
        Write-Host ""
        Write-Host "Next steps:" -ForegroundColor Yellow
        Write-Host "1. Check reports/ folder" -ForegroundColor White
        Write-Host "2. Run: .\analyze_logs.ps1 -LogFile $destLogFile" -ForegroundColor Cyan
    }
    else {
        Write-Host "[ERROR] No logs in $internalLogDir" -ForegroundColor Red
    }
}
else {
    Write-Host "[ERROR] Directory not found: $internalLogDir" -ForegroundColor Red
    Write-Host "Did app start correctly?" -ForegroundColor Yellow
}
