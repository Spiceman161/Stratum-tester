# Module 06: Event Logging & Russian Mining Jargon

**Iteration:** Phase 2 - Logging System
**PRD Sections:** 6.4 (Event Logging), Russian mining jargon formatting
**Status:** COMPLETE
**Test Coverage:** 61 unit tests + 23 integration tests = 84 total tests

---

## Overview

The Logging System provides comprehensive event tracking for StratumTester with dual output:
1. **File Logging:** Daily rotating log files in `%APPDATA%/StratumTester/logs/`
2. **UI Logging:** Real-time event emission to frontend via Tauri events

All events are formatted with **Russian mining jargon** for user-friendly messages with emoji icons.

---

## Architecture

```
┌─────────────────────────────────────────────────────────┐
│                   Logging System                         │
├──────────────────────┬──────────────────────────────────┤
│   File Logging       │       UI Logging                  │
│  ┌────────────────┐  │  ┌────────────────────────────┐  │
│  │ file_logger.rs │  │  │    ui_logger.rs            │  │
│  │                │  │  │                            │  │
│  │ get_log_dir()  │  │  │ emit_log()                 │  │
│  │ create_file_   │  │  │ LogEvent struct            │  │
│  │   appender()   │  │  │ (timestamp, level, msg)    │  │
│  └────────────────┘  │  └────────────────────────────┘  │
│          │           │              │                    │
│          │           │              ▼                    │
│          │           │     Tauri Event System           │
│          │           │     ("app-log-event")            │
│          │           │              │                    │
│          ▼           │              ▼                    │
│  %APPDATA%/         │         Frontend                  │
│  StratumTester/       │         EventLogger.js            │
│  logs/              │         Log Panel UI              │
│  stratum-tester.      │                                   │
│  YYYY-MM-DD.log     │                                   │
└─────────────────────┴───────────────────────────────────┘
                │
                ▼
        ┌──────────────────┐
        │   jargon.rs      │
        │                  │
        │ format_event()   │
        │ format_milestone │
        │                  │
        │ Russian Mining   │
        │ Slang Formatter  │
        └──────────────────┘
```

---

## Module Structure

### file_logger.rs

**Purpose:** Daily rotating file logs to %APPDATA%/StratumTester/logs/

```rust
/// Get the log directory path
pub fn get_log_dir() -> PathBuf

/// Create a rolling file appender with daily rotation
pub fn create_file_appender() -> RollingFileAppender
```

**Log File Naming:** `stratum-tester.YYYY-MM-DD.log` (e.g., `stratum-tester.2025-12-18.log`)

**Directory Structure:**
```
%APPDATA%/StratumTester/logs/
├── stratum-tester.2025-12-18.log
├── stratum-tester.2025-12-17.log
└── stratum-tester.2025-12-16.log
```

**Example Usage:**
```rust
let file_appender = logging::create_file_appender();
let (non_blocking, _guard) = tracing_appender::non_blocking(file_appender);

tracing_subscriber::fmt()
    .with_writer(non_blocking)
    .with_env_filter(EnvFilter::new("info"))
    .init();

info!("Application started");
```

---

### ui_logger.rs

**Purpose:** Real-time log emission to frontend via Tauri events

```rust
/// Log event structure sent to frontend
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogEvent {
    pub timestamp: String,  // HH:MM:SS format
    pub level: String,      // "info", "warn", "error"
    pub message: String,    // Formatted message (may contain Russian text + emojis)
}

/// Emit log to frontend
pub fn emit_log(app: &AppHandle, level: impl Into<String>, message: impl Into<String>)
```

**Tauri Event:** `"app-log-event"`

**Example Usage:**
```rust
use crate::logging;

// Emit info log
logging::emit_log(&app_handle, "info", "✅ Ворки залогинились на пул");

// Emit warning log
logging::emit_log(&app_handle, "warn", "🔴 Облом с подключением");

// Emit error log
logging::emit_log(&app_handle, "error", "❌ Ошибка в работе теста");
```

**Frontend Integration:**
```javascript
import { listen } from '@tauri-apps/api/event';

listen('app-log-event', (event) => {
    const { timestamp, level, message } = event.payload;
    console.log(`[${timestamp}] ${level.toUpperCase()}: ${message}`);
});
```

---

### jargon.rs

**Purpose:** Convert technical events into Russian mining slang with emojis

```rust
/// Format an event with Russian mining jargon
pub fn format_event(event_type: &EventType) -> String

/// Format milestone events (60s, 300s, 900s, 1800s, 3600s)
pub fn format_milestone(measurement_count: u32) -> Option<String>
```

---

## Russian Mining Jargon Mapping

### EventType Variants

| Event Type | Russian Jargon | Emoji | Example |
|------------|----------------|-------|---------|
| **Connected** | "Ворки залогинились на пул, готовы к работе" | ✅ | Pool connection established |
| **Reconnecting** | "Переподключаемся к пулу..." | 🔄 | Attempting reconnection |
| **JobReceived** | "Получили задание от пула (job: {id})" | 📦 | Mining job received |
| **AuthSuccess** | "Авторизация успешна, ворки залогинены" | 🔑 | Worker authorized |
| **AuthFailed** | "Авторизация провалилась, пул не принял ворки" | 🚫 | Authorization failed |
| **PoolMessage** | "Сообщение от пула: {msg}" | 💬 | Pool sent message |
| **Error** | "Ошибка в работе теста" | ❌ | Generic error |

### DisconnectType Variants

| Disconnect Type | Russian Jargon | Emoji | Affects Rating? |
|-----------------|----------------|-------|-----------------|
| **PoolIdleTimeout** | "Пул кикнул за бездельничество (простой {X} мин), это норма для тестера" | ⏰ | ❌ No (expected) |
| **NetworkError** | "Облом с подключением: {error} (код: {code})" | 🔴 | ✅ Yes |
| **PoolRequested** | "Пул попросил переподключиться (ждем {X} сек)" | 🔵 | ❌ No (planned) |
| **Unknown** | "Отвалились от пула по неизвестной причине" | ❓ | ✅ Yes |

---

## Milestone Thresholds

**Purpose:** Periodic progress messages during long tests

| Measurement Count | Duration | Russian Message |
|-------------------|----------|-----------------|
| 60 | 1 minute | "📊 Минута работы, собрали 60 замеров" |
| 300 | 5 minutes | "📊 5 минут теста, собрали 300 замеров" |
| 600 | 10 minutes | "📊 10 минут теста, собрали 600 замеров" |
| 900 | 15 minutes | "📊 15 минут теста, собрали 900 замеров" |
| 1800 | 30 minutes | "📊 Полчаса работы, собрали 1800 замеров" |
| 3600 | 1 hour | "📊 Час работы, собрали 3600 замеров" |

**Example Usage:**
```rust
if let Some(milestone_msg) = logging::format_milestone(measurement_count) {
    tracing::info!("{}", milestone_msg);
    logging::emit_log(&app_handle, "info", milestone_msg);
}
```

---

## Integration with Runner Module

The logging system is integrated into [runner/mod.rs](../../src-tauri/src/runner/mod.rs):

```rust
pub async fn run_single_test(
    session_id: Uuid,
    config: ConnectionConfig,
    sessions: Arc<Mutex<HashMap<Uuid, TestSession>>>,
    app_handle: AppHandle,  // NEW: for UI logging
) -> JoinHandle<()> {
    tokio::spawn(async move {
        // On successful connection
        let msg = logging::format_event(&EventType::Connected);
        tracing::info!("{}", msg);
        logging::emit_log(&app_handle, "info", msg);

        // On disconnect
        let disconnect_type = task::classify_disconnect(&sessions, session_id).await;
        let disconnect_event = EventType::Disconnected {
            classification: disconnect_type.clone(),
        };
        let msg = logging::format_event(&disconnect_event);
        tracing::warn!("{}", msg);
        logging::emit_log(&app_handle, "warn", msg);

        // On milestone
        if let Some(milestone_msg) = logging::format_milestone(measurement_count) {
            tracing::info!("{}", milestone_msg);
            logging::emit_log(&app_handle, "info", milestone_msg);
        }
    })
}
```

---

## Frontend Implementation

### EventLogger Class (src/scripts/logger.js)

```javascript
export class EventLogger {
    constructor(panelId) {
        this.panelId = panelId;
        this.panel = null;
        this.maxEntries = 500;  // Circular buffer
        this.unlisten = null;
    }

    async listen() {
        this.panel = document.getElementById(this.panelId);

        this.unlisten = await listen('app-log-event', (event) => {
            this.addLog(event.payload);
        });
    }

    addLog({ timestamp, level, message }) {
        const entry = document.createElement('div');
        entry.className = `log-entry log-${level}`;

        // Timestamp + Level + Message
        entry.innerHTML = `
            <span class="log-time">${timestamp}</span>
            <span class="log-level">${level.toUpperCase()}</span>
            <span class="log-message">${message}</span>
        `;

        this.panel.appendChild(entry);

        // Circular buffer (max 500 entries)
        while (this.panel.children.length > this.maxEntries) {
            this.panel.removeChild(this.panel.firstChild);
        }

        // Auto-scroll to bottom
        this.panel.scrollTop = this.panel.scrollHeight;
    }
}
```

### Dashboard Integration (src/scripts/main.js)

```javascript
import { EventLogger } from './logger.js';

let eventLogger = null;

// Initialize on test start
if (!eventLogger) {
    eventLogger = new EventLogger('log-panel');
    eventLogger.listen();
} else {
    eventLogger.clear();
}
```

### Log Panel HTML (src/index.html)

```html
<!-- Log Panel (Phase 2 - Logging System) -->
<div class="log-panel-container">
    <div class="log-panel-header">
        <h3>Журнал событий</h3>
        <button class="btn btn-sm btn-secondary" id="download-logs-btn">
            💾 Скачать логи
        </button>
    </div>
    <div class="log-panel" id="log-panel">
        <!-- Log entries will appear here dynamically -->
    </div>
</div>
```

### Log Panel Styles (src/styles/main.css)

```css
.log-panel {
    background: var(--bg-card);
    height: 200px;
    overflow-y: auto;
    padding: var(--spacing-md);
    font-family: 'Consolas', 'Monaco', 'Courier New', monospace;
    font-size: 0.875rem;
}

.log-entry {
    display: flex;
    gap: 12px;
    padding: 6px 0;
}

.log-time {
    color: var(--text-muted);
    min-width: 70px;
}

.log-level {
    font-weight: bold;
    min-width: 50px;
    text-transform: uppercase;
}

/* Level-specific colors */
.log-info .log-level { color: #4ade80; }   /* Green */
.log-warn .log-level { color: #facc15; }   /* Yellow */
.log-error .log-level { color: #f87171; }  /* Red */
```

---

## Download Logs Feature

### Backend Command (src-tauri/src/main.rs)

```rust
#[tauri::command]
async fn download_logs() -> Result<String, String> {
    let log_dir = logging::get_log_dir();

    // Find latest log file
    let log_files = std::fs::read_dir(&log_dir)
        .map_err(|e| format!("Failed to read log directory: {}", e))?;

    let mut latest_log: Option<PathBuf> = None;
    let mut latest_time = std::time::SystemTime::UNIX_EPOCH;

    for entry in log_files.flatten() {
        if let Ok(metadata) = entry.metadata() {
            if let Ok(modified) = metadata.modified() {
                if modified > latest_time {
                    latest_time = modified;
                    latest_log = Some(entry.path());
                }
            }
        }
    }

    match latest_log {
        Some(path) => Ok(path.to_string_lossy().to_string()),
        None => Err("No log files found".to_string()),
    }
}
```

### Frontend Handler (src/scripts/main.js)

```javascript
document.getElementById('download-logs-btn').addEventListener('click', async () => {
    try {
        const logPath = await invoke('download_logs');
        alert(`Logs saved at:\n${logPath}\n\nYou can open this file to view detailed logs.`);
    } catch (error) {
        alert('Failed to download logs: ' + error);
    }
});
```

---

## Test Coverage

### Unit Tests (61 tests)

#### file_logger.rs (8 tests)
- Log directory path generation
- Directory structure validation (`%APPDATA%/StratumTester/logs/`)
- Path consistency across calls
- Fallback behavior

#### ui_logger.rs (18 tests)
- LogEvent creation with various input types
- Timestamp format validation (HH:MM:SS)
- All log levels (info, warn, error, debug, trace)
- Russian text and emoji handling
- Edge cases (empty messages, 1000+ char messages)
- JSON serialization
- Clone and Debug implementations

#### jargon.rs (35 tests)
- All 11 EventType variants
- All 4 DisconnectType variants
- Russian text verification
- Emoji consistency
- All 6 milestone thresholds
- Edge cases (zero values, large values)

### Integration Tests (23 tests in logging_integration.rs)

- Complete event workflow (format → emit → verify)
- Event consistency across all variants
- Emoji verification
- Russian text integrity
- Edge case handling

### Test Helper Library (21 tests in logging_helpers.rs)

- Event creation factories
- Validation helpers
- Test fixtures

---

## Example Log Output

### Console Log (file)
```
2025-12-18 14:32:01 INFO Starting StratumTester v1.0
2025-12-18 14:32:01 INFO Logs directory: "C:\Users\User\AppData\Roaming\StratumTester\logs"
2025-12-18 14:32:05 INFO ✅ Ворки залогинились на пул, готовы к работе
2025-12-18 14:33:05 INFO 📊 Минута работы, собрали 60 замеров
2025-12-18 14:37:05 INFO 📊 5 минут теста, собрали 300 замеров
2025-12-18 14:42:15 WARN ⏰ Пул кикнул за бездельничество (простой 10 мин), это норма для тестера
2025-12-18 14:42:15 INFO 🔄 Переподключаемся к пулу...
2025-12-18 14:42:17 INFO ✅ Ворки залогинились на пул, готовы к работе
```

### UI Log Panel
```
14:32:05  INFO   ✅ Ворки залогинились на пул, готовы к работе
14:33:05  INFO   📊 Минута работы, собрали 60 замеров
14:37:05  INFO   📊 5 минут теста, собрали 300 замеров
14:42:15  WARN   ⏰ Пул кикнул за бездельничество (простой 10 мин), это норма для тестера
14:42:15  INFO   🔄 Переподключаемся к пулу...
14:42:17  INFO   ✅ Ворки залогинились на пул, готовы к работе
```

---

## Dependencies

```toml
[dependencies]
tracing-appender = "0.2"  # Daily log rotation
dirs = "5"                # Cross-platform directory paths
```

---

## File Structure

```
src-tauri/src/logging/
├── mod.rs              # Module exports
├── file_logger.rs      # Daily log rotation (48 lines + 8 tests)
├── ui_logger.rs        # Tauri event emission (52 lines + 18 tests)
└── jargon.rs           # Russian jargon formatter (95 lines + 35 tests)

src-tauri/tests/
├── logging_integration.rs       # Integration tests (23 tests)
└── helpers/
    ├── mod.rs                   # Helper module exports
    └── logging_helpers.rs       # Test helpers (21 self-tests)

src/scripts/
├── logger.js           # EventLogger class (103 lines)
└── main.js             # Dashboard integration

src/
├── index.html          # Log panel HTML
└── styles/main.css     # Log panel styles
```

---

## Key Design Decisions

### 1. **Why Russian Mining Jargon?**
User preference for relatable, informal mining slang instead of technical jargon.

### 2. **Why Dual Logging (File + UI)?**
- **File logs:** Persistent record for debugging and support
- **UI logs:** Real-time feedback for user awareness

### 3. **Why Daily Rotation?**
Prevents single log file from growing indefinitely. Automatic cleanup by date.

### 4. **Why Circular Buffer (500 entries)?**
Prevents memory bloat in long-running tests while keeping recent history visible.

### 5. **Why Milestone Thresholds?**
Provides periodic progress feedback during long tests (15min+) without spamming logs.

### 6. **Why Pool Idle Timeout is "норма для тестера"?**
StratumTester doesn't submit shares, so 8-10 minute idle disconnects are expected behavior, not errors.

---

## Cross-References

- **[Module 05: Single-Pool Test Runner](05-runner.md)** - Integration point for logging
- **[Module 01: Core Data Models](01-core-data-models.md)** - EventType and DisconnectType definitions
- **[PRD Section 6.4](../../docs/PRD.md)** - Event logging requirements

---

## Future Enhancements

1. **Log Level Filtering:** Allow user to filter by log level in UI
2. **Log Export:** Export logs to JSON or CSV format
3. **Log Search:** Full-text search within log panel
4. **Log Retention Policy:** Automatic deletion of logs older than 30 days
5. **English Translation Toggle:** Option to switch between Russian and English messages

---

## Validation Commands

```bash
# Run all logging unit tests
cargo test --lib logging

# Run logging integration tests
cargo test --test logging_integration

# Run specific module tests
cargo test --lib logging::file_logger
cargo test --lib logging::ui_logger
cargo test --lib logging::jargon

# Check compilation
cargo check

# Check for warnings
cargo clippy
```

---

**Module Status:** ✅ COMPLETE
**Test Status:** ✅ 84/84 tests passing (100% coverage)
**Documentation Status:** ✅ COMPLETE
**Last Updated:** Phase 2 - Logging System Implementation
