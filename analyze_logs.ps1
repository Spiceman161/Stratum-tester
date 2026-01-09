# StratumTester Log Analyzer
# Quick analysis of diagnostic logs

param(
    [Parameter(Mandatory = $false)]
    [string]$LogFile
)

Write-Host "=== StratumTester Log Analyzer ===" -ForegroundColor Cyan
Write-Host ""

# If file not specified, find the latest diagnostic-log
if (-not $LogFile) {
    $logFiles = Get-ChildItem -Path . -Filter "diagnostic-log_*.txt" | Sort-Object LastWriteTime -Descending
    if ($logFiles.Count -eq 0) {
        Write-Host "[ERROR] No diagnostic logs found" -ForegroundColor Red
        Write-Host "Run first: .\run_diagnostic.ps1" -ForegroundColor Yellow
        exit 1
    }
    $LogFile = $logFiles[0].FullName
    Write-Host "Using latest log: $($logFiles[0].Name)" -ForegroundColor Green
}

if (-not (Test-Path $LogFile)) {
    Write-Host "[ERROR] File not found: $LogFile" -ForegroundColor Red
    exit 1
}

Write-Host ""
Write-Host "============================================" -ForegroundColor Yellow
Write-Host "LOG ANALYSIS" -ForegroundColor Yellow
Write-Host "============================================" -ForegroundColor Yellow
Write-Host ""

# 1. Pool Connection
Write-Host "[1] Pool Connection Check:" -ForegroundColor Cyan
$subscribeLines = Select-String -Path $LogFile -Pattern 'mining.subscribe' -Context 0, 2 | Select-Object -First 5
if ($subscribeLines) {
    Write-Host "[OK] Found mining.subscribe requests" -ForegroundColor Green
    $subscribeLines | ForEach-Object { Write-Host "  $_" -ForegroundColor Gray }
}
else {
    Write-Host "[FAIL] mining.subscribe requests NOT found" -ForegroundColor Red
}
Write-Host ""

# 2. Authorization
Write-Host "[2] Authorization Check:" -ForegroundColor Cyan
$authorizeLines = Select-String -Path $LogFile -Pattern 'mining.authorize' -Context 0, 1 | Select-Object -First 3
if ($authorizeLines) {
    Write-Host "[OK] Found mining.authorize requests" -ForegroundColor Green
    $authorizeLines | ForEach-Object { Write-Host "  $_" -ForegroundColor Gray }
}
else {
    Write-Host "[FAIL] mining.authorize requests NOT found" -ForegroundColor Red
}
Write-Host ""

# 3. Receiving Jobs
Write-Host "[3] Job Reception Check (mining.notify):" -ForegroundColor Cyan

# Search for multiple patterns:
# 1. Incoming Stratum notification messages
# 2. Job reception debug messages
# 3. Raw mining.notify in JSON
$jobPatterns = @(
    'Received Stratum notification: method="mining.notify"',
    'Received Stratum notification: method=mining.notify',
    'Job #\d+ received from pool',
    'mining.notify'
)

$jobMatches = @()
foreach ($pattern in $jobPatterns) {
    $searchResults = Select-String -Path $LogFile -Pattern $pattern -AllMatches
    if ($searchResults) {
        $jobMatches += $searchResults
    }
}

$notifyCount = $jobMatches.Count
Write-Host "  Count of job-related messages: $notifyCount" -ForegroundColor White

if ($notifyCount -gt 0) {
    Write-Host "[OK] Jobs are being received!" -ForegroundColor Green
    $jobMatches | Select-Object -First 5 | ForEach-Object { Write-Host "  $_" -ForegroundColor Gray }
}
else {
    Write-Host "[FAIL] PROBLEM: Jobs NOT received (0 job messages)" -ForegroundColor Red
    Write-Host "  TIP: Check if Stratum logging is enabled (RUST_LOG=debug)" -ForegroundColor Yellow
}
Write-Host ""

# 4. Latency Measurement
Write-Host "[4] Latency Measurement Check:" -ForegroundColor Cyan
$latencyLines = Select-String -Path $LogFile -Pattern 'latency|Latency' -CaseSensitive:$false | Select-Object -First 10
if ($latencyLines) {
    Write-Host "[OK] Found latency measurements" -ForegroundColor Green
    $latencyLines | ForEach-Object { Write-Host "  $_" -ForegroundColor Gray }
}
else {
    Write-Host "[WARN] No explicit latency measurements found" -ForegroundColor Yellow
}
Write-Host ""

# 5. ICMP ping
Write-Host "[5] ICMP Ping Check:" -ForegroundColor Cyan
$icmpLines = Select-String -Path $LogFile -Pattern 'ICMP|icmp|ping' -CaseSensitive:$false | Select-Object -First 10
if ($icmpLines) {
    Write-Host "[OK] Found ICMP ping measurements" -ForegroundColor Green
    $icmpLines | ForEach-Object { Write-Host "  $_" -ForegroundColor Gray }
}
else {
    Write-Host "[WARN] No ICMP ping measurements found" -ForegroundColor Yellow
}
Write-Host ""

# 6. Errors and Warnings
Write-Host "[6] Errors and Warnings Check:" -ForegroundColor Cyan
$errors = Select-String -Path $LogFile -Pattern 'ERROR' | Select-Object -First 5
$warnings = Select-String -Path $LogFile -Pattern 'WARN' | Select-Object -First 5

if ($errors) {
    Write-Host "[WARN] Found ERRORS ($($errors.Count)):" -ForegroundColor Red
    $errors | ForEach-Object { Write-Host "  $_" -ForegroundColor Red }
}
else {
    Write-Host "[OK] No ERRORS found" -ForegroundColor Green
}

if ($warnings) {
    Write-Host "[WARN] Found WARNINGS ($($warnings.Count)):" -ForegroundColor Yellow
    $warnings | ForEach-Object { Write-Host "  $_" -ForegroundColor Yellow }
}
else {
    Write-Host "[OK] No WARNINGS found" -ForegroundColor Green
}
Write-Host ""

# 7. Reports Check
Write-Host "[7] Generated Reports Check:" -ForegroundColor Cyan
$reports = Get-ChildItem -Path .\reports -Filter "*.html" -ErrorAction SilentlyContinue | Sort-Object LastWriteTime -Descending | Select-Object -First 3
if ($reports) {
    Write-Host "[OK] Found reports:" -ForegroundColor Green
    $reports | ForEach-Object { 
        Write-Host "  - $($_.Name) ($($_.LastWriteTime))" -ForegroundColor White
    }
}
else {
    Write-Host "[FAIL] No reports found in reports/ folder" -ForegroundColor Red
}

Write-Host ""
Write-Host "============================================" -ForegroundColor Yellow
Write-Host "DIAGNOSTIC SUMMARY" -ForegroundColor Yellow
Write-Host "============================================" -ForegroundColor Yellow
Write-Host ""

# Preliminary conclusions
if ($notifyCount -eq 0) {
    Write-Host "[CRITICAL] PROBLEM: Jobs are not being received!" -ForegroundColor Red
    Write-Host "           This explains why Jobs Received = 0 in the report" -ForegroundColor Red
}

if ($latencyLines.Count -lt 5) {
    Write-Host "[WARN] POSSIBLE ISSUE: Few latency measurements" -ForegroundColor Yellow
}

if ($errors.Count -gt 0) {
    Write-Host "[WARN] Errors detected - detailed analysis required" -ForegroundColor Yellow
}

Write-Host ""
Write-Host "Prepare for analysis:" -ForegroundColor Cyan
Write-Host "1. File: $LogFile" -ForegroundColor White
Write-Host "2. Latest report from reports\" -ForegroundColor White
