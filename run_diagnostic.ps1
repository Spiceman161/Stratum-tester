# StratumTester Diagnostic Script
# Этот скрипт запускает приложение с полным логированием

Write-Host "=== StratumTester Diagnostic Runner ===" -ForegroundColor Cyan
Write-Host ""

# Установка переменной окружения для debug логов
$env:RUST_LOG = "debug"
Write-Host "[1/3] Установлена переменная RUST_LOG=debug" -ForegroundColor Green

# Путь к исполняемому файлу
$exePath = ".\src-tauri\target\debug\stratum-tester.exe"

# Проверка существования файла
if (-not (Test-Path $exePath)) {
    Write-Host "[ERROR] Файл не найден: $exePath" -ForegroundColor Red
    Write-Host "Сначала выполните сборку: cargo build --manifest-path src-tauri\Cargo.toml" -ForegroundColor Yellow
    exit 1
}

Write-Host "[2/3] Найден исполняемый файл: $exePath" -ForegroundColor Green

# Создание имени файла с временной меткой
$timestamp = Get-Date -Format "yyyy-MM-dd_HH-mm-ss"
$logFile = "diagnostic-log_$timestamp.txt"

Write-Host "[3/3] Запуск приложения с логированием в файл: $logFile" -ForegroundColor Green
Write-Host ""
Write-Host "============================================" -ForegroundColor Yellow
Write-Host "ИНСТРУКЦИИ:" -ForegroundColor Yellow
Write-Host "1. Приложение откроется в новом окне" -ForegroundColor White
Write-Host "2. Настройте тест:" -ForegroundColor White
Write-Host "   - Pool: btc.f2pool.com" -ForegroundColor White
Write-Host "   - Port: 3333" -ForegroundColor White
Write-Host "   - Worker: wallet.worker1" -ForegroundColor White
Write-Host "   - Protocol: Stratum V1" -ForegroundColor White
Write-Host "   - Duration: 5 минут" -ForegroundColor White
Write-Host "3. Запустите тест и дождитесь завершения" -ForegroundColor White
Write-Host "4. После завершения закройте приложение" -ForegroundColor White
Write-Host "5. Логи сохранятся в файл: $logFile" -ForegroundColor White
Write-Host "============================================" -ForegroundColor Yellow
Write-Host ""
Write-Host "Нажмите Enter для запуска..." -ForegroundColor Cyan
$null = Read-Host

# Запуск с перенаправлением вывода
Write-Host "Запуск приложения..." -ForegroundColor Green
& $exePath 2>&1 | Tee-Object -FilePath $logFile

Write-Host ""
Write-Host "=== Завершено ===" -ForegroundColor Cyan
Write-Host "Лог сохранен в: $logFile" -ForegroundColor Green
Write-Host ""
Write-Host "Следующие шаги:" -ForegroundColor Yellow
Write-Host "1. Проверьте папку reports\ на наличие нового отчета" -ForegroundColor White
Write-Host "2. Откройте файл $logFile для анализа" -ForegroundColor White
Write-Host ""
Write-Host "Для быстрого анализа выполните:" -ForegroundColor Cyan
Write-Host "  Get-Content $logFile | Select-String 'mining.notify' | Measure-Object" -ForegroundColor White
Write-Host "  Get-Content $logFile | Select-String 'latency' | Select-Object -First 10" -ForegroundColor White
Write-Host "  Get-Content $logFile | Select-String 'ERROR|WARN'" -ForegroundColor White
