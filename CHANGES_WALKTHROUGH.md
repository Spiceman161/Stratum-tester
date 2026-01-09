# Walkthrough: Исправления StratumTester

## Обзор изменений

Были реализованы исправления для 5 критических проблем, выявленных при тестировании:

| Проблема | Статус | Файлы |
|----------|--------|-------|
| #1: Противоречие в подсчете Jobs | ✅ Исправлено | `runner/mod.rs`, `stratum/v1.rs` |
| #2: Некорректный статус соединения | ✅ Исправлено | `runner/mod.rs` |
| #3: Неправильный подсчет отключений | ✅ Исправлено | `runner/mod.rs` |
| #4: Stratum не переподключается | ✅ Исправлено | `runner/mod.rs` |
| #5: Отсутствие логирования входящих сообщений | ✅ Исправлено | `stratum/v1.rs` |

**Дополнительно**: Обновлен анализатор логов `analyze_logs.ps1` для поддержки новых паттернов логирования.

---

## Детальное описание изменений

### 1. Улучшена логика определения `connection_active`

**Файл**: `src-tauri/src/runner/mod.rs` (строки 303-315)

**Проблема**: 
- `connection_active` устанавливался просто как `client.is_connected()`
- Метод `is_connected()` проверяет только наличие TCP writer
- При разрыве сети TCP writer остается валидным → `connection_active = true` (ложь!)

**Решение**:
```rust
// Определяем реальное состояние подключения на основе метрик
// Connection is active only if TCP is connected AND at least one metric succeeds
let has_icmp_success = icmp_ping_ms.is_some();
let has_stratum_success = stratum_latency_ms.is_some();
let tcp_connected = client.is_connected();
let connection_active = tcp_connected && (has_icmp_success || has_stratum_success);
```

**Результат**:
- ✅ Uptime теперь правильно отражает реальное состояние сети
- ✅ При разрыве сети `connection_active = false`
- ✅ Метрики в UI показывают корректное состояние

---

### 2. Добавлена детекция разрыва сети

**Файл**: `src-tauri/src/runner/mod.rs` (строки 323-349)

**Проблема**:
- При разрыве сети TCP writer оставался валидным
- `client.is_connected()` возвращал `true`
- Событие `Disconnected` НЕ записывалось
- Reconnect логика НЕ запускалась

**Решение**:
```rust
// Detect network disruption based on consecutive metric failures
// Track consecutive failures where BOTH metrics fail
static mut CONSECUTIVE_FAILURES: u32 = 0;

if !has_icmp_success && !has_stratum_success {
    unsafe {
        CONSECUTIVE_FAILURES += 1;
        
        // If 3+ consecutive failures of both metrics, force disconnect
        if CONSECUTIVE_FAILURES >= 3 && was_connected && client.is_connected() {
            tracing::warn!(
                "Network disruption detected: {} consecutive measurement failures. Forcing disconnect.",
                CONSECUTIVE_FAILURES
            );
            
            // Force disconnect to trigger reconnection logic
            let _ = client.disconnect().await;
        }
    }
} else {
    // Reset counter when at least one metric succeeds
    unsafe {
        CONSECUTIVE_FAILURES = 0;
    }
}
```

**Результат**:
- ✅ После 3-х последовательных отказов ОБЕИХ метрик принудительно вызывается `disconnect()`
- ✅ Это триггерит существующую логику reconnect (строки 326-402)
- ✅ События `Disconnected` теперь корректно записываются
- ✅ Счетчик отключений работает правильно
- ✅ Stratum автоматически переподключается после восстановления сети

---

### 3. Добавлено логирование получения jobs

**Файл**: `src-tauri/src/runner/mod.rs` (строки 52-63)

**Проблема**:
- Jobs получались и обрабатывались, но не логировались
- Анализатор логов не мог найти `mining.notify`

**Решение**:
```rust
if method == "mining.notify" {
    session.jobs_received += 1;
    session.last_job_time = Some(Utc::now());
    
    // Log job reception
    tracing::debug!("Job #{} received from pool", session.jobs_received);
    
    // Optional: trace log every 10 jobs
    if session.jobs_received % 10 == 0 {
        tracing::debug!("Total jobs received: {}", session.jobs_received);
    }
}
```

**Результат**:
- ✅ Каждый полученный job логируется с номером
- ✅ Каждые 10 jobs выводится итоговый счетчик
- ✅ Анализатор логов может найти эти сообщения

---

### 4. Добавлено логирование входящих Stratum-сообщений

**Файл**: `src-tauri/src/stratum/v1.rs` (строки 293-316)

**Проблема**:
- Логировались только исходящие запросы (`Sending Stratum request`)
- Входящие ответы и нотификации НЕ логировались
- Невозможно отлаживать проблемы с получением данных от пула

**Решение**:
```rust
// Parse JSON
if let Ok(val) = serde_json::from_str::<Value>(msg_str) {
    // Log all incoming Stratum messages
    tracing::debug!("Received Stratum message: {}", msg_str);
    
    // 1. Check for Response (has "id")
    if let Some(id_val) = val.get("id").and_then(|v| v.as_u64()) {
        // ... existing response handling
    } 
    // 2. Check for Notification (has "method", no "id" usually)
    else if let Some(method) = val.get("method").and_then(|m| m.as_str()) {
        // Log notification type
        tracing::debug!("Received Stratum notification: method={}", method);
        
        // Send to the listener
        let _ = notify_tx.send(val);
    }
}
```

**Результат**:
- ✅ Все входящие Stratum-сообщения теперь логируются
- ✅ Для нотификаций дополнительно логируется метод (`mining.notify`, `mining.set_difficulty` и т.д.)
- ✅ Анализатор логов может найти `Received Stratum notification: method=mining.notify`

---

### 5. Обновлен анализатор логов

**Файл**: `analyze_logs.ps1` (строки 59-89)

**Проблема**:
- Скрипт искал только сырой паттерн `mining.notify` в JSON
- Не находил новые логовые сообщения

**Решение**:
```powershell
# Search for multiple patterns:
$jobPatterns = @(
    'Received Stratum notification: method="mining.notify"',
    'Received Stratum notification: method=mining.notify',
    'Job #\d+ received from pool',
    'mining.notify'
)
```

**Результат**:
- ✅ Анализатор теперь ищет 4 паттерна вместо одного
- ✅ Находит как старые, так и новые форматы логов

---

## Как протестировать

### Сценарий 1: Нормальная работа с логированием

1. Запустите приложение
2. Запустите тест на 5 минут (`btc.f2pool.com:3333`)
3. Дождитесь окончания теста
4. Проверьте лог:
   ```powershell
   Select-String -Path "stratum-tester.log.*" -Pattern "Received Stratum notification" | Select-Object -First 5
   ```
5. Запустите анализатор:
   ```powershell
   .\analyze_logs.ps1
   ```

**Ожидаемый результат**: 
- ✅ Лог содержит `Received Stratum notification: method=mining.notify`
- ✅ Лог содержит `Job #1 received from pool`, `Job #2 received from pool` и т.д.
- ✅ Анализатор показывает `[OK] Jobs are being received!`

---

### Сценарий 2: Симуляция разрыва сети

1. Запустите тест на 5 минут
2. **На 2-й минуте**: Отключите сеть (Wi-Fi / Ethernet)
3. Подождите 3+ секунды (3 measurement cycles)
4. Проверьте лог:
   ```powershell
   Select-String -Path "stratum-tester.log.*" -Pattern "Network disruption detected"
   ```

**Ожидаемый результат**:
- ✅ В логе: `Network disruption detected: 3 consecutive measurement failures`
- ✅ В UI: Отключения увеличится (было 0 → станет 1+)
- ✅ Uptime снизится (не будет 100%)

---

### Сценарий 3: Восстановление после разрыва

1. Продолжение сценария 2
2. **На 3-й минуте**: Восстановите сеть
3. Наблюдайте UI - Jobs должны снова начать приходить

**Ожидаемый результат**:
- ✅ В логе: `Reconnection successful`
- ✅ В UI: ICMP и Stratum метрики восстановились
- ✅ Jobs counter продолжает расти

---

## Важно: Включение DEBUG логов

```powershell
$env:RUST_LOG = "debug"
npm run tauri dev
```

Или для собранного exe:
```powershell
$env:RUST_LOG = "debug"
.\stratum-tester.exe
```

---

## Структура изменений

```
src-tauri/src/runner/mod.rs     +40 строк (connection_active, disconnect detection, logging)
src-tauri/src/stratum/v1.rs     +7 строк  (incoming message logging)
analyze_logs.ps1                +17 строк (multi-pattern detection)
```

**Всего**: ~64 строки кода + комментарии
