# StratumTester Log Analyzer
# Быстрый анализ diagnostic логов

param(
    [Parameter(Mandatory = $false)]
    [string]$LogFile
)

Write-Host "=== StratumTester Log Analyzer ===" -ForegroundColor Cyan
Write-Host ""

# Если файл не указан, найти последний diagnostic-log
if (-not $LogFile) {
    $logFiles = Get-ChildItem -Path . -Filter "diagnostic-log_*.txt" | Sort-Object LastWriteTime -Descending
    if ($logFiles.Count -eq 0) {
        Write-Host "[ERROR] Не найдено diagnostic логов" -ForegroundColor Red
        Write-Host "Сначала запустите: .\run_diagnostic.ps1" -ForegroundColor Yellow
        exit 1
    }
    $LogFile = $logFiles[0].FullName
    Write-Host "Используется последний лог: $($logFiles[0].Name)" -ForegroundColor Green
}

if (-not (Test-Path $LogFile)) {
    Write-Host "[ERROR] Файл не найден: $LogFile" -ForegroundColor Red
    exit 1
}

Write-Host ""
Write-Host "============================================" -ForegroundColor Yellow
Write-Host "АНАЛИЗ ЛОГОВ" -ForegroundColor Yellow
Write-Host "============================================" -ForegroundColor Yellow
Write-Host ""

# 1. Подключение к пулу
Write-Host "[1] Проверка подключения к пулу:" -ForegroundColor Cyan
$subscribeLines = Select-String -Path $LogFile -Pattern 'mining.subscribe' -Context 0, 2 | Select-Object -First 5
if ($subscribeLines) {
    Write-Host "✓ Найдены запросы mining.subscribe" -ForegroundColor Green
    $subscribeLines | ForEach-Object { Write-Host "  $_" -ForegroundColor Gray }
}
else {
    Write-Host "✗ НЕ найдены запросы mining.subscribe" -ForegroundColor Red
}
Write-Host ""

# 2. Авторизация
Write-Host "[2] Проверка авторизации:" -ForegroundColor Cyan
$authorizeLines = Select-String -Path $LogFile -Pattern 'mining.authorize' -Context 0, 1 | Select-Object -First 3
if ($authorizeLines) {
    Write-Host "✓ Найдены запросы mining.authorize" -ForegroundColor Green
    $authorizeLines | ForEach-Object { Write-Host "  $_" -ForegroundColor Gray }
}
else {
    Write-Host "✗ НЕ найдены запросы mining.authorize" -ForegroundColor Red
}
Write-Host ""

# 3. Получение jobs
Write-Host "[3] Проверка получения jobs (mining.notify):" -ForegroundColor Cyan
$notifyCount = (Select-String -Path $LogFile -Pattern 'mining.notify' -AllMatches).Matches.Count
Write-Host "  Количество mining.notify сообщений: $notifyCount" -ForegroundColor White

if ($notifyCount -gt 0) {
    Write-Host "✓ Jobs получаются!" -ForegroundColor Green
    $notifyLines = Select-String -Path $LogFile -Pattern 'mining.notify' | Select-Object -First 3
    $notifyLines | ForEach-Object { Write-Host "  $_" -ForegroundColor Gray }
}
else {
    Write-Host "✗ ПРОБЛЕМА: Jobs НЕ получаются (0 mining.notify)" -ForegroundColor Red
}
Write-Host ""

# 4. Измерение latency
Write-Host "[4] Проверка измерения latency:" -ForegroundColor Cyan
$latencyLines = Select-String -Path $LogFile -Pattern 'latency|Latency' -CaseSensitive:$false | Select-Object -First 10
if ($latencyLines) {
    Write-Host "✓ Найдены измерения latency" -ForegroundColor Green
    $latencyLines | ForEach-Object { Write-Host "  $_" -ForegroundColor Gray }
}
else {
    Write-Host "⚠ Не найдены явные измерения latency" -ForegroundColor Yellow
}
Write-Host ""

# 5. ICMP ping
Write-Host "[5] Проверка ICMP ping:" -ForegroundColor Cyan
$icmpLines = Select-String -Path $LogFile -Pattern 'ICMP|icmp|ping' -CaseSensitive:$false | Select-Object -First 10
if ($icmpLines) {
    Write-Host "✓ Найдены ICMP ping измерения" -ForegroundColor Green
    $icmpLines | ForEach-Object { Write-Host "  $_" -ForegroundColor Gray }
}
else {
    Write-Host "⚠ Не найдены ICMP ping измерения" -ForegroundColor Yellow
}
Write-Host ""

# 6. Ошибки и предупреждения
Write-Host "[6] Ошибки и предупреждения:" -ForegroundColor Cyan
$errors = Select-String -Path $LogFile -Pattern 'ERROR' | Select-Object -First 5
$warnings = Select-String -Path $LogFile -Pattern 'WARN' | Select-Object -First 5

if ($errors) {
    Write-Host "⚠ Найдены ошибки ($($errors.Count)):" -ForegroundColor Red
    $errors | ForEach-Object { Write-Host "  $_" -ForegroundColor Red }
}
else {
    Write-Host "✓ Ошибок не найдено" -ForegroundColor Green
}

if ($warnings) {
    Write-Host "⚠ Найдены предупреждения ($($warnings.Count)):" -ForegroundColor Yellow
    $warnings | ForEach-Object { Write-Host "  $_" -ForegroundColor Yellow }
}
else {
    Write-Host "✓ Предупреждений не найдено" -ForegroundColor Green
}
Write-Host ""

# 7. Поиск отчета
Write-Host "[7] Проверка сгенерированных отчетов:" -ForegroundColor Cyan
$reports = Get-ChildItem -Path .\reports -Filter "*.html" -ErrorAction SilentlyContinue | Sort-Object LastWriteTime -Descending | Select-Object -First 3
if ($reports) {
    Write-Host "✓ Найдены отчеты:" -ForegroundColor Green
    $reports | ForEach-Object { 
        Write-Host "  - $($_.Name) ($($_.LastWriteTime))" -ForegroundColor White
    }
}
else {
    Write-Host "✗ Отчеты не найдены в папке reports\" -ForegroundColor Red
}

Write-Host ""
Write-Host "============================================" -ForegroundColor Yellow
Write-Host "РЕЗЮМЕ ДИАГНОСТИКИ" -ForegroundColor Yellow
Write-Host "============================================" -ForegroundColor Yellow
Write-Host ""

# Предварительные выводы
if ($notifyCount -eq 0) {
    Write-Host "❌ КРИТИЧЕСКАЯ ПРОБЛЕМА: Jobs не получаются!" -ForegroundColor Red
    Write-Host "   Это объясняет почему Jobs Received = 0 в отчете" -ForegroundColor Red
}

if ($latencyLines.Count -lt 5) {
    Write-Host "⚠  ВОЗМОЖНАЯ ПРОБЛЕМА: Мало измерений latency" -ForegroundColor Yellow
}

if ($errors.Count -gt 0) {
    Write-Host "⚠  Обнаружены ошибки - требуется детальный анализ" -ForegroundColor Yellow
}

Write-Host ""
Write-Host "Для отправки на анализ подготовьте:" -ForegroundColor Cyan
Write-Host "1. Файл: $LogFile" -ForegroundColor White
Write-Host "2. Последний отчет из reports\" -ForegroundColor White
