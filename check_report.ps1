# Quick Report Checker
# Быстрая проверка ключевых метрик в HTML отчетах

param(
    [Parameter(Mandatory = $false)]
    [string]$ReportPath
)

Write-Host "=== StratumTester Report Checker ===" -ForegroundColor Cyan
Write-Host ""

# Если путь не указан, использовать последний отчет
if (-not $ReportPath) {
    $reports = Get-ChildItem -Path .\reports -Filter "*.html" -ErrorAction SilentlyContinue | Sort-Object LastWriteTime -Descending
    if ($reports.Count -eq 0) {
        Write-Host "[ERROR] Не найдено отчетов в папке reports\" -ForegroundColor Red
        exit 1
    }
    $ReportPath = $reports[0].FullName
    Write-Host "Проверяется последний отчет: $($reports[0].Name)" -ForegroundColor Green
}

if (-not (Test-Path $ReportPath)) {
    Write-Host "[ERROR] Файл не найден: $ReportPath" -ForegroundColor Red
    exit 1
}

Write-Host "Файл: $ReportPath" -ForegroundColor White
Write-Host ""

# Читаем содержимое HTML
$content = Get-Content -Path $ReportPath -Raw

Write-Host "============================================" -ForegroundColor Yellow
Write-Host "КЛЮЧЕВЫЕ МЕТРИКИ" -ForegroundColor Yellow
Write-Host "============================================" -ForegroundColor Yellow
Write-Host ""

# Извлекаем значения через regex

# 1. Jobs Received
if ($content -match 'Jobs Received:.*?<span>(\d+)</span>') {
    $jobsReceived = $matches[1]
    Write-Host "[1] Jobs Received: $jobsReceived" -ForegroundColor White
    if ([int]$jobsReceived -eq 0) {
        Write-Host "    ❌ ПРОБЛЕМА: Jobs = 0 (должно быть > 0)" -ForegroundColor Red
    }
    else {
        Write-Host "    ✓ OK" -ForegroundColor Green
    }
}
else {
    Write-Host "[1] Jobs Received: НЕ НАЙДЕНО" -ForegroundColor Red
}
Write-Host ""

# 2. ICMP Ping
if ($content -match 'ICMP Ping \(avg\):.*?(\d+\.?\d*)\s*ms') {
    $icmpPing = [double]$matches[1]
    Write-Host "[2] ICMP Ping (avg): $icmpPing ms" -ForegroundColor White
    Write-Host "    ✓ OK" -ForegroundColor Green
}
else {
    Write-Host "[2] ICMP Ping: НЕ НАЙДЕНО" -ForegroundColor Red
}
Write-Host ""

# 3. Stratum Latency
if ($content -match 'Stratum Latency \(avg\):.*?(\d+\.?\d*)\s*ms') {
    $stratumLatency = [double]$matches[1]
    Write-Host "[3] Stratum Latency (avg): $stratumLatency ms" -ForegroundColor White
    
    if ($stratumLatency -lt $icmpPing) {
        Write-Host "    ❌ ПРОБЛЕМА: Stratum ($stratumLatency) < ICMP ($icmpPing) - физически невозможно!" -ForegroundColor Red
    }
    else {
        Write-Host "    ✓ OK (больше чем ICMP)" -ForegroundColor Green
    }
}
else {
    Write-Host "[3] Stratum Latency: НЕ НАЙДЕНО" -ForegroundColor Red
}
Write-Host ""

# 4. Server Processing Time
if ($content -match 'Server Processing Time.*?(\d+\.?\d*)\s*ms') {
    $serverProcessing = [double]$matches[1]
    Write-Host "[4] Server Processing Time: $serverProcessing ms" -ForegroundColor White
    
    if ($serverProcessing -eq 0.0) {
        Write-Host "    ❌ ПРОБЛЕМА: Processing Time = 0 (вероятно ошибка расчета)" -ForegroundColor Red
    }
    elseif ($serverProcessing -lt 0) {
        Write-Host "    ❌ ПРОБЛЕМА: Отрицательное значение!" -ForegroundColor Red
    }
    else {
        Write-Host "    ✓ OK" -ForegroundColor Green
    }
}
else {
    Write-Host "[4] Server Processing Time: НЕ НАЙДЕНО" -ForegroundColor Red
}
Write-Host ""

# 5. Packet Loss
if ($content -match 'Packet Loss:.*?(\d+\.?\d*)\s*%') {
    $packetLoss = [double]$matches[1]
    Write-Host "[5] Packet Loss: $packetLoss %" -ForegroundColor White
    
    if ($packetLoss -gt 1.0) {
        # Проверяем наличие красной метки
        if ($content -match 'Packet Loss:.*?rating-poor') {
            Write-Host "    ✓ Цветовая маркировка корректна (red для >1%)" -ForegroundColor Green
        }
        else {
            Write-Host "    ⚠️  ПРОБЛЕМА: Нет красной маркировки при Packet Loss > 1%" -ForegroundColor Yellow
        }
    }
    else {
        Write-Host "    ✓ OK" -ForegroundColor Green
    }
}
else {
    Write-Host "[5] Packet Loss: НЕ НАЙДЕНО" -ForegroundColor Red
}
Write-Host ""

# 6. Overall Score
if ($content -match 'OVERALL SCORE:\s*(\d+)/100') {
    $overallScore = $matches[1]
    Write-Host "[6] Overall Score: $overallScore/100" -ForegroundColor White
}
else {
    Write-Host "[6] Overall Score: НЕ НАЙДЕНО" -ForegroundColor Red
}
Write-Host ""

# 7. Проверка графика latency
if ($content -match 'latencyChart|LATENCY GRAPH') {
    Write-Host "[7] Latency Graph: ✓ Присутствует" -ForegroundColor Green
}
else {
    Write-Host "[7] Latency Graph: ❌ ОТСУТСТВУЕТ (PRD требование F5.4)" -ForegroundColor Red
}
Write-Host ""

# 8. Проверка disconnection log
if ($content -match 'DISCONNECTION LOG') {
    Write-Host "[8] Disconnection Log: ✓ Секция присутствует" -ForegroundColor Green
    
    # Проверяем есть ли записи
    if ($content -match 'Total disconnections:\s*(\d+)') {
        $totalDisconnects = $matches[1]
        Write-Host "    Total disconnections: $totalDisconnects" -ForegroundColor White
    }
}
else {
    Write-Host "[8] Disconnection Log: ⚠️  Секция отсутствует" -ForegroundColor Yellow
}
Write-Host ""

# 9. Capabilities
$capabilitiesCount = ([regex]::Matches($content, '✓.*?mining\.|client\.')).Count
Write-Host "[9] Protocol Capabilities (detected): $capabilitiesCount" -ForegroundColor White
if ($capabilitiesCount -eq 0) {
    Write-Host "    ❌ ПРОБЛЕМА: Нет определенных capabilities (все показаны как ✗)" -ForegroundColor Red
}
else {
    Write-Host "    ✓ OK" -ForegroundColor Green
}
Write-Host ""

Write-Host "============================================" -ForegroundColor Yellow
Write-Host "РЕЗЮМЕ" -ForegroundColor Yellow
Write-Host "============================================" -ForegroundColor Yellow
Write-Host ""

$issues = @()

if ([int]$jobsReceived -eq 0) { $issues += "Jobs Received = 0" }
if ($stratumLatency -lt $icmpPing) { $issues += "Stratum Latency < ICMP" }
if ($serverProcessing -eq 0.0) { $issues += "Server Processing Time = 0" }
if ($capabilitiesCount -eq 0) { $issues += "No capabilities detected" }
if ($content -notmatch 'latencyChart') { $issues += "No latency graph" }

if ($issues.Count -gt 0) {
    Write-Host "Обнаружено проблем: $($issues.Count)" -ForegroundColor Red
    $issues | ForEach-Object { Write-Host "  - $_" -ForegroundColor Yellow }
}
else {
    Write-Host "✓ Отчет выглядит корректно!" -ForegroundColor Green
}

Write-Host ""
