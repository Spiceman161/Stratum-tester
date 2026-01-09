# StratumTester Diagnostic Script
# This script runs the application with full debug logging and retrieves internal logs

Write-Host "=== StratumTester Diagnostic Runner ===" -ForegroundColor Cyan
Write-Host ""

# Set environment variable for debug logs
$env:RUST_LOG = "debug"
Write-Host "[1/4] Environment variable RUST_LOG=debug set" -ForegroundColor Green

# Path to executable
$relExePath = ".\src-tauri\target\debug\stratum-tester.exe"
if (-not (Test-Path $relExePath)) {
    Write-Host "[ERROR] File not found: $relExePath" -ForegroundColor Red
    Write-Host "First run build: cargo build --manifest-path src-tauri\Cargo.toml" -ForegroundColor Yellow
    exit 1
}
$exePath = (Resolve-Path $relExePath).Path
Write-Host "[2/4] Executable found: $exePath" -ForegroundColor Green

# Determine internal log directory
$internalLogDir = Join-Path $env:APPDATA "StratumTester\logs"
Write-Host "[3/4] Internal log directory: $internalLogDir" -ForegroundColor Green

Write-Host ""
Write-Host "============================================" -ForegroundColor Yellow
Write-Host "INSTRUCTIONS:" -ForegroundColor Yellow
Write-Host "1. App will open in a new window" -ForegroundColor White
Write-Host "2. Configure and RUN the test (e.g. 2 mins)" -ForegroundColor White
Write-Host "3. WAIT for test completion" -ForegroundColor White
Write-Host "4. CLOSE the application window to finish this script" -ForegroundColor White
Write-Host "============================================" -ForegroundColor Yellow
Write-Host ""
Write-Host "Press Enter to start..." -ForegroundColor Cyan
$null = Read-Host

# Clear old logs to ensure we get the fresh one (Optional, but helps validation)
# NO, don't delete history. Just find the newest one later.

Write-Host "Starting application..." -ForegroundColor Green
$process = Start-Process -FilePath $exePath -Wait -PassThru

Write-Host "Application closed." -ForegroundColor Green
Write-Host "[4/4] Retrieving logs..." -ForegroundColor Cyan

# Find latest log file in AppData
if (Test-Path $internalLogDir) {
    $latestLog = Get-ChildItem -Path $internalLogDir -Filter "*.log*" | Sort-Object LastWriteTime -Descending | Select-Object -First 1
    
    if ($latestLog) {
        $timestamp = Get-Date -Format "yyyy-MM-dd_HH-mm-ss"
        $destLogFile = "diagnostic-log_$timestamp.txt"
        $destPath = Join-Path (Get-Location) $destLogFile
        
        Copy-Item $latestLog.FullName -Destination $destPath
        Write-Host "✓ Log retrieved successfully!" -ForegroundColor Green
        Write-Host "Saved to: $destPath" -ForegroundColor White
        
        Write-Host ""
        Write-Host "Next steps:" -ForegroundColor Yellow
        Write-Host "1. Check reports/ folder for new report" -ForegroundColor White
        Write-Host "2. Analyze the log:" -ForegroundColor White
        Write-Host "  .\analyze_logs.ps1 -LogFile $destLogFile" -ForegroundColor Cyan
    }
    else {
        Write-Host "[ERROR] No log files found in $internalLogDir" -ForegroundColor Red
    }
}
else {
    Write-Host "[ERROR] Log directory not found: $internalLogDir" -ForegroundColor Red
    Write-Host "Did the application start correctly?" -ForegroundColor Yellow
}
