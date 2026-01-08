# Product Requirements Document: StratumTester

**Version:** 1.2  
**Date:** December 11, 2025  
**Author:** Product Team  
**Status:** Draft

-----

## 1. Overview

### 1.1 Product Summary

StratumTester — десктопное приложение для Windows, предназначенное для диагностики качества соединения с майнинг-пулами без нагрузки на видеокарту. Приложение эмулирует работу Stratum-клиента, измеряет задержки и стабильность соединения, предоставляя пользователю наглядный отчёт с цветовой маркировкой качества связи.

### 1.2 Problem Statement

Майнеры часто сталкиваются с проблемами stale shares и потерей доходности из-за нестабильного соединения с пулом. Диагностика таких проблем затруднена, поскольку:

- Стандартный ICMP ping не отражает реальную задержку Stratum-протокола
- Для тестирования приходится запускать реальный майнер с нагрузкой на оборудование
- Нет простого инструмента для длительного мониторинга стабильности соединения

### 1.3 Solution

StratumTester решает эти проблемы, предоставляя:

- Эмуляцию Stratum V1/V2 клиента без вычислительной нагрузки
- Двойной мониторинг: сетевой ping и application-level latency
- Длительное тестирование (до 24 часов) с детальным логированием
- Наглядный отчёт с оценкой качества соединения

### 1.4 Goals & Success Metrics

|Goal                       |Metric                              |Target     |
|---------------------------|------------------------------------|-----------|
|Простота использования     |Время от запуска до начала теста    |< 30 секунд|
|Точность диагностики       |Корреляция с реальными stale shares |> 85%      |
|Adoption в сообществе      |GitHub stars за первый месяц        |100+       |
|Маркетинговая эффективность|CTR на баннер Whatsminer Manager Bot|> 2%       |

-----

## 2. Target Audience

### 2.1 Primary Users

**Владельцы небольших Bitcoin-ферм (1-10 ASIC)**

- Технический уровень: средний
- Основное оборудование: Whatsminer, Antminer
- Потребности: диагностика проблем со stale shares, выбор оптимального пула
- Поведение: активны в Telegram-сообществах, следят за форумами

### 2.2 User Personas

**Persona 1: Домашний майнер Алексей**

- 3 Whatsminer M30S в гараже
- Периодически замечает повышенный процент stale shares
- Хочет понять: проблема в его интернете или в пуле
- Ценит простые инструменты без сложной настройки

**Persona 2: Администратор Дмитрий**

- Обслуживает 5 клиентских площадок с майнерами
- Нужен инструмент для быстрой диагностики при жалобах клиентов
- Хочет получать отчёты для предоставления клиентам
- Готов рекомендовать полезные инструменты клиентам

-----

## 3. Core Features

### 3.1 Stratum Client Emulation

**Description:** Полноценная эмуляция Stratum-клиента без выполнения вычислений.

**Functional Requirements:**

|ID  |Requirement                                                                       |Priority |
|----|----------------------------------------------------------------------------------|---------|
|F1.1|Подключение к пулу по TCP с указанием адреса и порта                              |Must Have|
|F1.2|Поддержка Stratum V1 протокола (mining.subscribe, mining.authorize, mining.notify)|Must Have|
|F1.3|Поддержка Stratum V2 протокола с шифрованием                                      |Must Have|
|F1.4|Автоматический keep-alive для поддержания сессии                                  |Must Have|
|F1.5|Автоматический реконнект при разрыве соединения                                   |Must Have|
|F1.6|Логирование всех событий соединения                                               |Must Have|

**Stratum V1 Protocol Flow:**

```
Client → Pool: {"id": 1, "method": "mining.subscribe", "params": []}
Pool → Client: {"id": 1, "result": [[["mining.notify", "subscription_id"]], "extranonce1", extranonce2_size]}

Client → Pool: {"id": 2, "method": "mining.authorize", "params": ["worker_name", "password"]}
Pool → Client: {"id": 2, "result": true}

Pool → Client: {"method": "mining.notify", "params": [job_id, prevhash, coinbase1, coinbase2, merkle_branches, version, nbits, ntime, clean_jobs]}
```

**Stratum V2 Considerations:**

- Бинарный протокол вместо JSON
- Noise Protocol Framework для шифрования
- Три sub-протокола: Mining, Job Declaration, Template Distribution
- Для MVP достаточно Mining sub-протокола

**Acceptance Criteria:**

- [ ] Успешное подключение к популярным пулам (ViaBTC, F2Pool, Antpool, Braiins)
- [ ] Сессия остаётся активной в течение всего времени теста
- [ ] Корректная обработка разрывов соединения с автореконнектом
- [ ] Поддержка как Stratum V1, так и V2

-----

### 3.2 Dual Latency Monitoring

**Description:** Одновременное измерение сетевой и application-level задержки.

**Functional Requirements:**

|ID  |Requirement                                                     |Priority   |
|----|----------------------------------------------------------------|-----------|
|F2.1|ICMP ping к серверу пула с интервалом 1 секунда                 |Must Have  |
|F2.2|Измерение Stratum response time (время между запросом и ответом)|Must Have  |
|F2.3|Расчёт min/avg/max для обоих типов задержки                     |Must Have  |
|F2.4|Расчёт jitter (стандартное отклонение задержки)                 |Must Have  |
|F2.5|Подсчёт packet loss для ICMP                                    |Must Have  |
|F2.6|Fallback на TCP ping если ICMP заблокирован                     |Should Have|

**Measurement Algorithm:**

```
Every 1 second:
  1. Send ICMP echo request → measure round-trip time
  2. If Stratum idle > 30s: send mining.ping (V2) or dummy subscribe (V1)
  3. Record: timestamp, icmp_latency, stratum_latency, connection_status

On job received (mining.notify):
  1. Record timestamp and job_id
  2. Update "last activity" timestamp

On connection event:
  1. Record: timestamp, event_type (connect/disconnect/error), details
```

**Threshold Values (based on mining community recommendations):**

|Metric     |Excellent|Good    |Acceptable|Poor   |
|-----------|---------|--------|----------|-------|
|Latency    |< 50ms   |50-100ms|100-200ms |> 200ms|
|Packet Loss|0%       |< 0.5%  |0.5-1%    |> 1%   |
|Jitter     |< 10ms   |10-20ms |20-50ms   |> 50ms |
|Uptime     |> 99.9%  |99-99.9%|95-99%    |< 95%  |

**Acceptance Criteria:**

- [ ] ICMP ping работает корректно для серверов, не блокирующих ICMP
- [ ] Stratum latency измеряется с точностью до миллисекунды
- [ ] Все метрики обновляются в реальном времени в UI
- [ ] Корректный расчёт jitter по формуле стандартного отклонения

-----

### 3.3 Test Configuration

**Description:** Настройка параметров тестирования.

**Functional Requirements:**

|ID  |Requirement                                |Priority    |
|----|-------------------------------------------|------------|
|F3.1|Ввод адреса пула (hostname или IP)         |Must Have   |
|F3.2|Ввод порта пула                            |Must Have   |
|F3.3|Ввод имени воркера                         |Must Have   |
|F3.4|Ввод пароля (опционально, по умолчанию “x”)|Must Have   |
|F3.5|Выбор протокола: Stratum V1 / Stratum V2   |Must Have   |
|F3.6|Выбор длительности теста: 1 мин - 24 часа  |Must Have   |
|F3.7|Валидация введённых данных перед стартом   |Must Have   |
|F3.8|Пресеты популярных пулов (опционально)     |Nice to Have|

**Test Duration Options:**

- 1 minute (quick check)
- 5 minutes
- 15 minutes
- 30 minutes
- 1 hour
- 6 hours
- 12 hours
- 24 hours
- Custom (ручной ввод)

**Input Validation:**

```
pool_address: 
  - Required
  - Valid hostname or IPv4/IPv6 address
  - Max length: 253 characters

port:
  - Required  
  - Integer 1-65535
  - Default: 3333 (V1) or 3336 (V2)

worker:
  - Required
  - Format: wallet_address.worker_name or just worker_name
  - Max length: 128 characters

password:
  - Optional
  - Default: "x"
  - Max length: 64 characters
```

**Acceptance Criteria:**

- [ ] Все поля валидируются с понятными сообщениями об ошибках
- [ ] Невозможно начать тест с невалидными данными
- [ ] Выбор длительности интуитивно понятен (слайдер или dropdown)

-----

### 3.4 Real-time Dashboard

**Description:** Отображение метрик в реальном времени во время теста.

**Functional Requirements:**

|ID  |Requirement                                 |Priority |
|----|--------------------------------------------|---------|
|F4.1|Отображение текущего статуса соединения     |Must Have|
|F4.2|Текущие значения ICMP ping и Stratum latency|Must Have|
|F4.3|Счётчик времени теста (прошло / осталось)   |Must Have|
|F4.4|Счётчик полученных заданий от пула          |Must Have|
|F4.5|Счётчик разрывов соединения                 |Must Have|
|F4.6|Текущий uptime сессии                       |Must Have|
|F4.7|Live график latency                         |Must Have|
|F4.8|Кнопка досрочной остановки теста            |Must Have|

**Dashboard Layout:**

```
┌─────────────────────────────────────────────────────────┐
│  StratumTester                                    [—][□][×]│
├─────────────────────────────────────────────────────────┤
│  Pool: stratum+tcp://eu.stratum.slushpool.com:3333      │
│  Worker: wallet.worker1          Protocol: Stratum V1   │
│  Status: ● Connected             Duration: 15:42 / 1:00:00│
├─────────────────────────────────────────────────────────┤
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐   │
│  │  ICMP Ping   │  │Stratum Delay │  │   Uptime     │   │
│  │    47 ms     │  │    52 ms     │  │   99.8%      │   │
│  │   ● Good     │  │   ● Good     │  │  ● Excellent │   │
│  └──────────────┘  └──────────────┘  └──────────────┘   │
├─────────────────────────────────────────────────────────┤
│  Jobs: 847    Disconnects: 1    Jitter: 8ms             │
├─────────────────────────────────────────────────────────┤
│  [            Latency Graph over time               ]   │
│  [    ----____----^^^^----____----____----          ]   │
│  [         |← disconnect                            ]   │
├─────────────────────────────────────────────────────────┤
│              [ ■ Stop Test ]                            │
├─────────────────────────────────────────────────────────┤
│  🤖 Whatsminer Manager Bot — Управляйте майнерами      │
│     через Telegram → t.me/whatsminer_manager_bot       │
└─────────────────────────────────────────────────────────┘
```

**Acceptance Criteria:**

- [ ] Все метрики обновляются каждую секунду
- [ ] График скроллится/масштабируется для длительных тестов
- [ ] Разрывы соединения отмечены на графике красными вертикальными линиями
- [ ] Цветовая индикация метрик соответствует пороговым значениям

-----

### 3.5 Test Report

**Description:** Итоговый отчёт по завершении теста с цветовой маркировкой.

**Functional Requirements:**

|ID  |Requirement                                   |Priority   |
|----|----------------------------------------------|-----------|
|F5.1|Генерация отчёта по завершении теста          |Must Have  |
|F5.2|Цветовая маркировка каждого параметра         |Must Have  |
|F5.3|Общая оценка качества соединения              |Must Have  |
|F5.4|График latency за весь период теста           |Must Have  |
|F5.5|Список всех разрывов соединения с timestamps  |Must Have  |
|F5.6|Экспорт в PNG                                 |Must Have  |
|F5.7|Экспорт в PDF                                 |Must Have  |
|F5.8|Экспорт в HTML                                |Must Have  |
|F5.9|Рекомендации по улучшению (если есть проблемы)|Should Have|

**Report Structure:**

```
╔═══════════════════════════════════════════════════════════╗
║                    StratumTester REPORT                      ║
║                    Connection Quality Analysis             ║
╠═══════════════════════════════════════════════════════════╣
║  Test Date: 2025-12-10 14:30:00 - 15:30:00                ║
║  Pool: stratum+tcp://eu.stratum.slushpool.com:3333        ║
║  Worker: bc1q...xyz.rig01                                  ║
║  Protocol: Stratum V1                                      ║
║  Duration: 1 hour                                          ║
╠═══════════════════════════════════════════════════════════╣
║                                                            ║
║  ████████████████████████████████████                     ║
║  OVERALL SCORE: GOOD (78/100)                             ║
║                                                            ║
╠═══════════════════════════════════════════════════════════╣
║  NETWORK QUALITY                                          ║
║  ─────────────────────────────────────────────────────    ║
║  ICMP Ping                          Stratum Latency       ║
║  ● Min: 42ms                        ● Min: 48ms           ║
║  ● Avg: 67ms  [GOOD]                ● Avg: 73ms  [GOOD]   ║
║  ● Max: 156ms                       ● Max: 198ms          ║
║                                                            ║
║  Jitter: 12ms [GOOD]                Packet Loss: 0.2% [GOOD]║
║                                                            ║
║  Network Rating: GOOD                                      ║
╠═══════════════════════════════════════════════════════════╣
║  POOL SERVER ASSESSMENT                                   ║
║  ─────────────────────────────────────────────────────    ║
║  Server Response Analysis                                  ║
║  ● Network RTT (ICMP):        45ms                        ║
║  ● Stratum Response:          78ms                        ║
║  ● Server Processing Time:    33ms  [EXCELLENT]           ║
║                                                            ║
║  Protocol Support                                          ║
║  ┌─────────────────────────────────────────────────────┐  ║
║  │ Protocol Version:     Stratum V1                    │  ║
║  │ Server Software:      ckpool/1.0 (detected)         │  ║
║  ├─────────────────────────────────────────────────────┤  ║
║  │ Extensions:                                         │  ║
║  │   ✓ mining.set_difficulty    (vardiff)             │  ║
║  │   ✓ mining.suggest_difficulty                      │  ║
║  │   ✓ client.reconnect                               │  ║
║  │   ✗ mining.set_extranonce                          │  ║
║  └─────────────────────────────────────────────────────┘  ║
║                                                            ║
║  Server Rating: EXCELLENT                                  ║
╠═══════════════════════════════════════════════════════════╣
║  CONNECTION STABILITY                                     ║
║  ─────────────────────────────────────────────────────    ║
║  Uptime: 99.7% [GOOD]                                     ║
║  Jobs Received: 3,847                                     ║
║  Avg Time Between Jobs: 0.94s                             ║
║                                                            ║
║  Disconnections by Type:                                   ║
║  ┌─────────────────────────────────────────────────────┐  ║
║  │ 🔴 Network Errors:        1  (affects rating)       │  ║
║  │ 🟡 Pool Idle Timeouts:    2  (expected behavior)    │  ║
║  │ 🔵 Pool Requested:        0  (planned reconnects)   │  ║
║  │ ─────────────────────────────────────────────────── │  ║
║  │    Total Disconnections:  3                         │  ║
║  └─────────────────────────────────────────────────────┘  ║
║                                                            ║
║  Stability Rating: GOOD                                    ║
║  (Based on network errors only; idle timeouts excluded)    ║
╠═══════════════════════════════════════════════════════════╣
║  LATENCY GRAPH                                            ║
║  ┌─────────────────────────────────────────────────────┐  ║
║  │200ms ┤                                              │  ║
║  │150ms ┤        ╭╮                           ╭──╮     │  ║
║  │100ms ┤    ╭───╯╰───╮    ╭╮            ╭────╯  │     │  ║
║  │ 50ms ┤────╯        ╰────╯╰────────────╯       ╰──── │  ║
║  │  0ms ┼─────────────────────────────────────────────│  ║
║  │      0:00    0:15    0:30    0:45    1:00           │  ║
║  │         🔴        🟡              🟡                 │  ║
║  │      network   idle           idle                  │  ║
║  └─────────────────────────────────────────────────────┘  ║
║  Legend: 🔴 Network Error  🟡 Pool Idle  🔵 Pool Request   ║
╠═══════════════════════════════════════════════════════════╣
║  DISCONNECTION LOG                                        ║
║  ─────────────────────────────────────────────────────    ║
║  #1  14:42:17  🔴 Network Error                           ║
║      Duration offline: 3.2s                               ║
║      Reason: TCP connection timeout                       ║
║      Time since last job: 45s                             ║
║                                                            ║
║  #2  15:02:33  🟡 Pool Idle Timeout (Expected)            ║
║      Duration offline: 1.8s                               ║
║      Reason: No shares submitted (normal for this tool)   ║
║      Time since last job: 612s (10.2 min)                 ║
║                                                            ║
║  #3  15:18:03  🟡 Pool Idle Timeout (Expected)            ║
║      Duration offline: 2.1s                               ║
║      Reason: No shares submitted (normal for this tool)   ║
║      Time since last job: 598s (10.0 min)                 ║
╠═══════════════════════════════════════════════════════════╣
║                                                            ║
║  🤖 Whatsminer Manager Bot                                ║
║  Удобное управление майнерами через Telegram              ║
║  → t.me/whatsminer_manager_bot                            ║
║                                                            ║
╚═══════════════════════════════════════════════════════════╝
```

**Color Coding (CSS/UI):**

```css
.rating-excellent { color: #22c55e; } /* Green */
.rating-good      { color: #84cc16; } /* Lime */
.rating-acceptable{ color: #eab308; } /* Yellow */
.rating-poor      { color: #ef4444; } /* Red */
```

**Acceptance Criteria:**

- [ ] Отчёт генерируется автоматически по завершении теста
- [ ] Все метрики имеют цветовую маркировку согласно пороговым значениям
- [ ] Общая оценка рассчитывается как взвешенное среднее всех метрик
- [ ] Разрывы соединения классифицированы по типам с цветовой маркировкой
- [ ] Pool Idle Timeouts не влияют на stability rating
- [ ] Server Processing Time отображается отдельно от network latency
- [ ] Protocol capabilities определены и отображены
- [ ] Экспорт работает во все три формата без ошибок
- [ ] В экспортированных файлах сохраняется баннер Whatsminer Manager Bot

-----

### 3.6 Disconnection Classification

**Description:** Интеллектуальная классификация разрывов соединения для точной диагностики.

**Background:**
Поскольку StratumTester не отправляет шары (результаты вычислений), пул может разорвать соединение для экономии ресурсов. Типичный таймаут на пулах составляет ~600 секунд (10 минут) без активности. Такие разрывы являются ожидаемым поведением и не должны влиять на оценку качества сети.

**Functional Requirements:**

|ID  |Requirement                                 |Priority |
|----|--------------------------------------------|---------|
|F6.1|Классификация разрывов по типу              |Must Have|
|F6.2|Обработка команды `client.reconnect` от пула|Must Have|
|F6.3|Определение Pool Idle Timeout по времени    |Must Have|
|F6.4|Раздельный подсчёт разрывов по типам        |Must Have|
|F6.5|Исключение ожидаемых разрывов из оценки сети|Must Have|
|F6.6|Информативное отображение в UI и отчёте     |Must Have|

**Disconnection Types:**

|Type                 |Color   |Condition                                                                   |Impact on Rating                      |
|---------------------|--------|----------------------------------------------------------------------------|--------------------------------------|
|**Network Error**    |🔴 Red   |Разрыв < 8 мин после последней активности, TCP error, нет `client.reconnect`|Негативное — проблема сети            |
|**Pool Idle Timeout**|🟡 Yellow|Разрыв ≈ 8-12 мин после последней `mining.notify`, нет TCP error            |Нейтральное — ожидаемое поведение     |
|**Pool Requested**   |🔵 Blue  |Получена команда `client.reconnect` от сервера                              |Нейтральное — плановое переподключение|

**Classification Algorithm:**

```
On disconnection:
  1. Check: Was `client.reconnect` received in last 5 seconds?
     → Yes: classify as "Pool Requested Reconnect"
     → Record: hostname, port, wait_time from params
     
  2. Check: Time since last `mining.notify` >= 8 minutes?
     → Yes: classify as "Pool Idle Timeout (Expected)"
     → Note: Typical pool timeout is 10 min (600 sec)
     
  3. Check: TCP error code present?
     → Yes: classify as "Network Error"
     → Record: error code, error message
     
  4. Default: classify as "Network Error (Unknown)"

After classification:
  1. Increment appropriate counter
  2. Log event with classification
  3. Display notification in UI
  4. Auto-reconnect with appropriate delay
```

**Pool Timeout Reference:**

```
Typical pool configurations:
- connectionTimeout: 600 seconds (10 min) — disconnect idle workers
- jobRebroadcastTimeout: 55 seconds — resend job if no new blocks
- banningTime: 600 seconds — ban for invalid shares

StratumTester behavior:
- Will receive mining.notify every ~30-60 seconds (new blocks)
- Or job rebroadcast every ~55 seconds
- Expect Pool Idle Timeout if no jobs for 8-12 minutes
```

**UI Notification Examples:**

```
🔴 Network Error: Connection lost (TCP timeout)
   Reconnecting in 5 seconds...

🟡 Pool Idle Timeout: Connection closed by pool (expected behavior)
   Note: Pool disconnects miners that don't submit shares
   Reconnecting in 3 seconds...

🔵 Pool Requested: Server requested reconnection
   Reconnecting to eu2.pool.com:3333 in 10 seconds...
```

**Acceptance Criteria:**

- [ ] Корректная классификация всех типов разрывов
- [ ] Pool Idle Timeout не влияет на оценку качества сети
- [ ] В отчёте отображается breakdown по типам разрывов
- [ ] Пользователю понятно, какие разрывы являются проблемой

-----

### 3.7 Pool Server Assessment

**Description:** Оценка производительности и возможностей сервера пула.

**Rationale:**
Помимо качества сети пользователя, важно оценить работу самого сервера пула. Это помогает понять, является ли проблема локальной или на стороне пула.

**Functional Requirements:**

|ID  |Requirement                                      |Priority   |
|----|-------------------------------------------------|-----------|
|F7.1|Расчёт Server Processing Time                    |Must Have  |
|F7.2|Определение поддерживаемых Stratum extensions    |Must Have  |
|F7.3|Отображение версии протокола                     |Must Have  |
|F7.4|Получение информации о софте пула (если доступно)|Should Have|
|F7.5|Оценка производительности сервера                |Must Have  |
|F7.6|Отображение в отчёте                             |Must Have  |

**Server Processing Time Calculation:**

```
Server Processing Time = Stratum Response Time − Network RTT (ICMP)

Example:
- ICMP ping: 45ms (network round-trip)
- Stratum response: 78ms (full request-response cycle)
- Server processing: 78 - 45 = 33ms (pool software processing)

Note: If ICMP is blocked, use TCP handshake time as baseline
```

**Server Processing Time Thresholds:**

|Processing Time|Rating    |Interpretation             |
|---------------|----------|---------------------------|
|< 20ms         |Excellent |Fast, low-load server      |
|20-50ms        |Good      |Normal operation           |
|50-100ms       |Acceptable|Server under load          |
|> 100ms        |Poor      |Overloaded server or issues|

**Protocol Capability Detection:**

**Stratum V1 Extensions:**

```rust
struct StratumV1Capabilities {
    // Core (always supported)
    mining_subscribe: bool,      // Required
    mining_authorize: bool,      // Required
    mining_notify: bool,         // Required (server→client)
    
    // Extensions (test by sending request)
    mining_set_difficulty: bool,      // Vardiff support
    mining_set_extranonce: bool,      // Extranonce change without reconnect
    mining_suggest_difficulty: bool,  // Client can suggest difficulty
    mining_suggest_target: bool,      // Client can suggest target
    client_reconnect: bool,           // Graceful reconnection
    client_get_version: bool,         // Version request
    client_show_message: bool,        // Pool messages
}
```

**Stratum V2 Capabilities:**

```rust
struct StratumV2Capabilities {
    // Sub-protocols
    mining_protocol: bool,              // Basic mining
    job_declaration_protocol: bool,     // Custom block templates
    template_distribution_protocol: bool, // Direct template access
    
    // Features
    noise_encryption: String,           // Noise protocol version
    header_only_mining: bool,           // Reduced bandwidth mode
}
```

**Capability Detection Method:**

```
For Stratum V1:
1. Send: {"id": 10, "method": "mining.suggest_difficulty", "params": [1024]}
   - If result: true or no error → supported
   - If error: "Unknown method" → not supported

2. Send: {"id": 11, "method": "mining.extranonce.subscribe", "params": []}
   - Check response similarly

3. Observe: client.reconnect, client.get_version, client.show_message
   - If received during session → supported

4. Check mining.subscribe response for supported extensions list

For Stratum V2:
1. Parse SetupConnection.Success for supported protocols
2. Check feature flags in protocol negotiation
```

**Server Software Detection:**

```
Methods to detect pool software:
1. client.get_version response (if supported)
2. User-Agent in mining.subscribe params from pool
3. Error message format patterns
4. Protocol quirks/variations

Known pool software signatures:
- "ckpool/1.x" — CKPool (Slush Pool, Solo CK)
- "nomp/x.x" — Node Open Mining Portal
- "miningcore/x.x" — Miningcore
- Custom implementations (F2Pool, ViaBTC, etc.)
```

**Report Section:**

```
╠═══════════════════════════════════════════════════════════╣
║  POOL SERVER ASSESSMENT                                   ║
║  ─────────────────────────────────────────────────────    ║
║                                                            ║
║  Server Response Analysis                                  ║
║  ● Network RTT (ICMP):        45ms                        ║
║  ● Stratum Response:          78ms                        ║
║  ● Server Processing Time:    33ms  [EXCELLENT]           ║
║  ● Processing Time Jitter:    8ms   [GOOD]                ║
║                                                            ║
║  Protocol Information                                      ║
║  ┌─────────────────────────────────────────────────────┐  ║
║  │ Protocol Version:     Stratum V1                    │  ║
║  │ Stratum V2 Support:   Not available on this port    │  ║
║  │ Server Software:      ckpool/1.0 (detected)         │  ║
║  ├─────────────────────────────────────────────────────┤  ║
║  │ Supported Extensions:                               │  ║
║  │   ✓ mining.set_difficulty    (variable difficulty) │  ║
║  │   ✓ mining.suggest_difficulty (client suggestion)  │  ║
║  │   ✓ client.reconnect         (graceful reconnect)  │  ║
║  │   ✓ client.get_version       (version request)     │  ║
║  │   ✗ mining.set_extranonce    (extranonce update)   │  ║
║  │   ✗ client.show_message      (pool messages)       │  ║
║  └─────────────────────────────────────────────────────┘  ║
║                                                            ║
║  Server Performance Rating: EXCELLENT                      ║
║  The pool server responds quickly with minimal processing  ║
║  delay. No server-side issues detected.                    ║
║                                                            ║
╠═══════════════════════════════════════════════════════════╣
```

**Acceptance Criteria:**

- [ ] Server Processing Time рассчитывается корректно
- [ ] Все доступные extensions определяются автоматически
- [ ] Версия протокола отображается в отчёте
- [ ] Оценка сервера не зависит от качества сети пользователя
- [ ] При недоступности ICMP используется альтернативный метод расчёта

-----

### 3.8 Multi-Pool Testing

**Description:** Параллельное тестирование до 10 пулов/серверов одновременно для сравнения их качества.

**Use Cases:**

- Сравнение нескольких пулов для выбора лучшего
- Тестирование разных серверов одного пула (EU, US, Asia)
- Тестирование разных портов (разные difficulty)
- Мониторинг failover серверов

**Functional Requirements:**

|ID  |Requirement                                 |Priority |
|----|--------------------------------------------|---------|
|F8.1|Добавление до 10 тестов одновременно        |Must Have|
|F8.2|Независимый запуск/остановка каждого теста  |Must Have|
|F8.3|Групповой запуск/остановка всех тестов      |Must Have|
|F8.4|Сводная таблица сравнения в реальном времени|Must Have|
|F8.5|Comparative Report с рейтингом пулов        |Must Have|
|F8.6|Shared ICMP Pinger для всех тестов          |Must Have|
|F8.7|UI throttling для производительности        |Must Have|
|F8.8|Memory management для длительных тестов     |Must Have|

**Resource Analysis (10 parallel tests):**

|Resource         |Per Test|10 Tests|Status         |
|-----------------|--------|--------|---------------|
|TCP Connections  |1       |10      |✅ OK           |
|Bandwidth        |~5 KB/s |~50 KB/s|✅ OK           |
|ICMP Requests    |1/sec   |10/sec  |⚠️ Shared socket|
|Memory (1 hour)  |~8 MB   |~80 MB  |✅ OK           |
|Memory (24 hours)|~86 MB  |~860 MB |⚠️ Downsampling |
|UI Updates       |1/sec   |10/sec  |⚠️ Batching     |
|CPU              |< 1%    |< 5%    |✅ OK           |

**Architecture: Shared Services**

```
┌─────────────────────────────────────────────────────────────────┐
│                      Multi-Pool Test Manager                     │
├─────────────────────────────────────────────────────────────────┤
│                                                                  │
│  ┌──────────────────────────────────────────────────────────┐   │
│  │                    Shared Services                        │   │
│  │  ┌─────────────────┐  ┌─────────────────┐  ┌───────────┐ │   │
│  │  │  ICMP Pinger    │  │  UI Batcher     │  │  Memory   │ │   │
│  │  │  (single socket)│  │  (500ms batch)  │  │  Manager  │ │   │
│  │  │                 │  │                 │  │           │ │   │
│  │  │  • Request queue│  │  • Collect all  │  │  • Down-  │ │   │
│  │  │  • Seq# demux   │  │  • Push 2/sec   │  │    sample │ │   │
│  │  └────────┬────────┘  └────────┬────────┘  └─────┬─────┘ │   │
│  └───────────┼────────────────────┼─────────────────┼───────┘   │
│              │                    │                 │            │
│  ┌───────────▼────────────────────▼─────────────────▼───────┐   │
│  │                    Tokio Async Runtime                    │   │
│  │  ┌─────────┐ ┌─────────┐ ┌─────────┐     ┌─────────┐     │   │
│  │  │ Test 1  │ │ Test 2  │ │ Test 3  │ ... │ Test 10 │     │   │
│  │  │ Pool A  │ │ Pool A  │ │ Pool B  │     │ Pool E  │     │   │
│  │  │ :3333   │ │ :3334   │ │ :3333   │     │ :3333   │     │   │
│  │  └─────────┘ └─────────┘ └─────────┘     └─────────┘     │   │
│  └──────────────────────────────────────────────────────────┘   │
│                                                                  │
└─────────────────────────────────────────────────────────────────┘
```

**Shared ICMP Pinger Design:**

```rust
struct SharedIcmpPinger {
    socket: RawSocket,
    pending_requests: DashMap<(IpAddr, u16), oneshot::Sender<Duration>>,
    sequence_counter: AtomicU16,
}

impl SharedIcmpPinger {
    // Called by each test task
    async fn ping(&self, target: IpAddr) -> Result<Duration, PingError> {
        let seq = self.sequence_counter.fetch_add(1, Ordering::SeqCst);
        let (tx, rx) = oneshot::channel();
        
        self.pending_requests.insert((target, seq), tx);
        self.send_icmp_request(target, seq).await?;
        
        // Wait for response with timeout
        timeout(Duration::from_secs(5), rx).await??
    }
    
    // Background task: receives all ICMP replies
    async fn receive_loop(&self) {
        loop {
            let (source, seq, rtt) = self.receive_icmp_reply().await;
            if let Some((_, tx)) = self.pending_requests.remove(&(source, seq)) {
                let _ = tx.send(rtt);
            }
        }
    }
}
```

**UI Batcher Design:**

```rust
struct UiBatcher {
    pending_updates: Mutex<HashMap<Uuid, TestMetrics>>,
    update_interval: Duration, // 500ms
}

impl UiBatcher {
    // Called by test tasks (non-blocking)
    fn submit_update(&self, test_id: Uuid, metrics: TestMetrics) {
        self.pending_updates.lock().insert(test_id, metrics);
    }
    
    // Background task: pushes to UI periodically
    async fn flush_loop(&self, app_handle: AppHandle) {
        let mut interval = tokio::time::interval(self.update_interval);
        loop {
            interval.tick().await;
            let updates: Vec<_> = self.pending_updates.lock().drain().collect();
            if !updates.is_empty() {
                app_handle.emit("batch-metrics-update", updates).ok();
            }
        }
    }
}
```

**Memory Manager (Downsampling):**

```rust
struct MemoryManager {
    max_points_per_test: usize,  // e.g., 3600 (1 hour at 1/sec)
    downsample_policy: DownsamplePolicy,
}

enum DownsamplePolicy {
    // After 1 hour: aggregate to 10-second intervals
    // After 6 hours: aggregate to 1-minute intervals
    Adaptive,
    // Fixed max points, oldest dropped
    RingBuffer { size: usize },
}

struct AggregatedMeasurement {
    timestamp: DateTime<Utc>,
    period_seconds: u32,
    icmp_ping: AggregatedStats,    // min, avg, max, samples
    stratum_latency: AggregatedStats,
    packet_loss_percent: f64,
    disconnects: u32,
}
```

**Comparison Table UI:**

```
┌─────────────────────────────────────────────────────────────────────────────┐
│  MULTI-POOL TEST                                          [▶ Start All]    │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│  ┌─────┬────────────────────────┬────────┬────────┬────────┬───────┬─────┐ │
│  │  #  │ Pool                   │ Ping   │ Stratum│ Server │ Status│ Ctrl│ │
│  ├─────┼────────────────────────┼────────┼────────┼────────┼───────┼─────┤ │
│  │  1  │ eu.braiins.com:3333    │  45ms  │  52ms  │  7ms   │ ● Run │ ⏹   │ │
│  │     │                        │ [GOOD] │ [GOOD] │ [EXCL] │       │     │ │
│  ├─────┼────────────────────────┼────────┼────────┼────────┼───────┼─────┤ │
│  │  2  │ us.braiins.com:3333    │ 142ms  │ 156ms  │  14ms  │ ● Run │ ⏹   │ │
│  │     │                        │ [POOR] │ [POOR] │ [EXCL] │       │     │ │
│  ├─────┼────────────────────────┼────────┼────────┼────────┼───────┼─────┤ │
│  │  3  │ btc.f2pool.com:3333    │  38ms  │  89ms  │  51ms  │ ● Run │ ⏹   │ │
│  │     │                        │ [EXCL] │ [GOOD] │ [ACPT] │       │     │ │
│  ├─────┼────────────────────────┼────────┼────────┼────────┼───────┼─────┤ │
│  │  4  │ btc.viabtc.com:3333    │  52ms  │  61ms  │   9ms  │ ● Run │ ⏹   │ │
│  │     │                        │ [GOOD] │ [GOOD] │ [EXCL] │       │     │ │
│  ├─────┼────────────────────────┼────────┼────────┼────────┼───────┼─────┤ │
│  │  +  │ [Add another pool...]  │        │        │        │       │     │ │
│  └─────┴────────────────────────┴────────┴────────┴────────┴───────┴─────┘ │
│                                                                             │
│  Legend: [EXCL] Excellent  [GOOD] Good  [ACPT] Acceptable  [POOR] Poor     │
│                                                                             │
│  Selected: #1 eu.braiins.com:3333           [View Details] [Remove]         │
│                                                                             │
├─────────────────────────────────────────────────────────────────────────────┤
│  Combined Latency Graph (all tests)                                         │
│  ┌───────────────────────────────────────────────────────────────────────┐ │
│  │ 200ms┤                                                                │ │
│  │ 150ms┤  ─────────── us.braiins (red)                                 │ │
│  │ 100ms┤       ╭─╮                                                      │ │
│  │  50ms┤───────────── eu.braiins (green)                               │ │
│  │      ┤─·─·─·─·─·─·─ f2pool (blue)                                    │ │
│  │   0ms┼────────────────────────────────────────────────────────────── │ │
│  └───────────────────────────────────────────────────────────────────────┘ │
│                                                                             │
├─────────────────────────────────────────────────────────────────────────────┤
│  Test Progress: 15:42 / 1:00:00                    [■ Stop All] [📊 Report] │
├─────────────────────────────────────────────────────────────────────────────┤
│  🤖 Whatsminer Manager Bot — t.me/whatsminer_manager_bot                   │
└─────────────────────────────────────────────────────────────────────────────┘
```

**Comparative Report:**

```
╔═══════════════════════════════════════════════════════════════════════════╗
║                    StratumTester COMPARATIVE REPORT                          ║
║                    Multi-Pool Connection Analysis                          ║
╠═══════════════════════════════════════════════════════════════════════════╣
║  Test Date: 2025-12-11 14:30:00 - 15:30:00                                ║
║  Duration: 1 hour                                                          ║
║  Pools Tested: 4                                                           ║
╠═══════════════════════════════════════════════════════════════════════════╣
║                                                                            ║
║  🏆 RANKING BY OVERALL SCORE                                               ║
║  ═══════════════════════════════════════════════════════════════════════  ║
║                                                                            ║
║  #1  ⭐ eu.braiins.com:3333                              Score: 92/100     ║
║      ├─ Network: 45ms avg [EXCELLENT]                                      ║
║      ├─ Server:  7ms processing [EXCELLENT]                                ║
║      └─ Stability: 100% uptime, 0 network errors                           ║
║                                                                            ║
║  #2     btc.viabtc.com:3333                              Score: 85/100     ║
║      ├─ Network: 52ms avg [GOOD]                                           ║
║      ├─ Server:  9ms processing [EXCELLENT]                                ║
║      └─ Stability: 99.9% uptime, 0 network errors                          ║
║                                                                            ║
║  #3     btc.f2pool.com:3333                              Score: 71/100     ║
║      ├─ Network: 38ms avg [EXCELLENT]                                      ║
║      ├─ Server: 51ms processing [ACCEPTABLE]                               ║
║      └─ Stability: 99.5% uptime, 1 network error                           ║
║                                                                            ║
║  #4     us.braiins.com:3333                              Score: 58/100     ║
║      ├─ Network: 142ms avg [POOR]                                          ║
║      ├─ Server: 14ms processing [EXCELLENT]                                ║
║      └─ Stability: 99.8% uptime, 0 network errors                          ║
║                                                                            ║
╠═══════════════════════════════════════════════════════════════════════════╣
║  DETAILED COMPARISON                                                       ║
║  ─────────────────────────────────────────────────────────────────────    ║
║                                                                            ║
║  ┌──────────────────────┬─────────┬─────────┬─────────┬─────────────────┐ ║
║  │ Metric               │ Braiins │ ViaBTC  │ F2Pool  │ Braiins US      │ ║
║  │                      │ EU      │         │         │                 │ ║
║  ├──────────────────────┼─────────┼─────────┼─────────┼─────────────────┤ ║
║  │ ICMP Ping (avg)      │   45ms  │   52ms  │   38ms  │  142ms          │ ║
║  │ Stratum Latency      │   52ms  │   61ms  │   89ms  │  156ms          │ ║
║  │ Server Processing    │    7ms  │    9ms  │   51ms  │   14ms          │ ║
║  │ Jitter               │    8ms  │   11ms  │   23ms  │   18ms          │ ║
║  │ Packet Loss          │   0.0%  │   0.1%  │   0.3%  │   0.2%          │ ║
║  │ Uptime               │  100.0% │  99.9%  │  99.5%  │  99.8%          │ ║
║  │ Network Errors       │       0 │       0 │       1 │       0         │ ║
║  │ Idle Timeouts        │       1 │       2 │       1 │       2         │ ║
║  ├──────────────────────┼─────────┼─────────┼─────────┼─────────────────┤ ║
║  │ Protocol             │ V1      │ V1      │ V1      │ V1 + V2         │ ║
║  │ Vardiff              │   ✓     │   ✓     │   ✓     │   ✓             │ ║
║  │ Suggest Difficulty   │   ✓     │   ✗     │   ✓     │   ✓             │ ║
║  └──────────────────────┴─────────┴─────────┴─────────┴─────────────────┘ ║
║                                                                            ║
╠═══════════════════════════════════════════════════════════════════════════╣
║  RECOMMENDATION                                                            ║
║  ─────────────────────────────────────────────────────────────────────    ║
║                                                                            ║
║  Based on your location and test results:                                  ║
║                                                                            ║
║  ✅ PRIMARY POOL: eu.braiins.com:3333                                      ║
║     Best overall performance with excellent latency and server response.   ║
║                                                                            ║
║  ✅ FAILOVER POOL: btc.viabtc.com:3333                                     ║
║     Good backup option with reliable connectivity.                         ║
║                                                                            ║
║  ⚠️  NOT RECOMMENDED: us.braiins.com:3333                                  ║
║     High latency from your location. Use only if EU servers unavailable.   ║
║                                                                            ║
╠═══════════════════════════════════════════════════════════════════════════╣
║                                                                            ║
║  🤖 Whatsminer Manager Bot                                                ║
║  Автоматический мониторинг и переключение между пулами                    ║
║  → t.me/whatsminer_manager_bot                                            ║
║                                                                            ║
╚═══════════════════════════════════════════════════════════════════════════╝
```

**Acceptance Criteria:**

- [ ] Поддержка до 10 одновременных тестов
- [ ] Shared ICMP pinger работает без конфликтов
- [ ] UI обновляется плавно без лагов (batch updates)
- [ ] Memory usage < 1GB для 10 тестов по 24 часа
- [ ] Comparative Report корректно ранжирует пулы
- [ ] Рекомендации учитывают все метрики

-----

## 4. Technical Stack

### 4.1 Technology Choices

|Component   |Technology             |Rationale                                               |
|------------|-----------------------|--------------------------------------------------------|
|Framework   |Tauri 2.x              |Нативный .exe, малый размер (~10MB), Rust backend       |
|Backend     |Rust                   |Производительность, безопасность, хорошая работа с сетью|
|Frontend    |HTML + CSS + JavaScript|Простота, интеграция с Tauri                            |
|UI Framework|Vanilla JS или Vue 3   |Лёгкий вес, достаточно для простого UI                  |
|Charts      |Chart.js или uPlot     |Лёгкие библиотеки для графиков                          |
|PDF Export  |printpdf (Rust)        |Нативная генерация PDF                                  |
|PNG Export  |html2canvas (JS)       |Screenshot UI в PNG                                     |

### 4.2 Rust Dependencies (Cargo.toml)

```toml
[dependencies]
tauri = { version = "2", features = ["shell-open"] }
tokio = { version = "1", features = ["full"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"

# Networking
surge-ping = "0.8"          # ICMP ping
tokio-tungstenite = "0.21"  # WebSocket (if needed)

# Stratum V2
noise-protocol = "0.2"      # Noise Framework encryption

# Export
printpdf = "0.7"            # PDF generation
chrono = "0.4"              # Timestamps

# Logging
tracing = "0.1"
tracing-subscriber = "0.3"

# Multi-pool support (Section 3.8)
dashmap = "5"               # Concurrent HashMap for shared ICMP pinger
uuid = { version = "1", features = ["v4"] }
parking_lot = "0.12"        # Fast mutexes for UI batcher
```

### 4.3 Frontend Dependencies (package.json)

```json
{
  "dependencies": {
    "@tauri-apps/api": "^2.0.0",
    "chart.js": "^4.4.0"
  },
  "devDependencies": {
    "@tauri-apps/cli": "^2.0.0",
    "vite": "^5.0.0"
  }
}
```

### 4.4 Architecture Diagram

```
┌───────────────────────────────────────────────────────────────────────────┐
│                              TAURI APP                                     │
├───────────────────────────────┬───────────────────────────────────────────┤
│      Frontend (WebView)       │              Backend (Rust)                │
│  ┌─────────────────────────┐  │  ┌─────────────────────────────────────┐  │
│  │   UI Components         │  │  │         Test Manager                │  │
│  │  ├─ MultiPoolConfig     │  │  │  ├─ add_test()                      │  │
│  │  ├─ ComparisonTable     │◄─┼──┼─►├─ remove_test()                   │  │
│  │  ├─ CombinedGraph       │  │  │  ├─ start_all() / stop_all()        │  │
│  │  ├─ SingleTestDetails   │  │  │  └─ get_comparison()                │  │
│  │  └─ ComparativeReport   │  │  ├─────────────────────────────────────┤  │
│  ├─────────────────────────┤  │  │         Shared Services             │  │
│  │   Chart.js / uPlot      │  │  │  ┌─────────────────────────────┐    │  │
│  │   Multi-line graphs     │◄─┼──┼─►│ SharedIcmpPinger            │    │  │
│  └─────────────────────────┘  │  │  │  • Single raw socket        │    │  │
│                               │  │  │  • Request queue            │    │  │
│  Tauri Events ◄───────────────┼──┼──│  • Seq# demultiplexer       │    │  │
│  (batch-metrics-update)       │  │  └─────────────────────────────┘    │  │
│                               │  │  ┌─────────────────────────────┐    │  │
│                               │  │  │ UiBatcher                   │    │  │
│                               │  │  │  • Collect updates          │    │  │
│                               │  │  │  • Batch emit (500ms)       │    │  │
│                               │  │  └─────────────────────────────┘    │  │
│                               │  │  ┌─────────────────────────────┐    │  │
│                               │  │  │ MemoryManager               │    │  │
│                               │  │  │  • Downsampling policy      │    │  │
│                               │  │  │  • Max memory limit         │    │  │
│                               │  │  └─────────────────────────────┘    │  │
│                               │  ├─────────────────────────────────────┤  │
│                               │  │     Tokio Async Runtime             │  │
│                               │  │  ┌───────┐ ┌───────┐   ┌───────┐   │  │
│                               │  │  │Test 1 │ │Test 2 │...│Test 10│   │  │
│                               │  │  │PoolA  │ │PoolB  │   │PoolE  │   │  │
│                               │  │  │Stratum│ │Stratum│   │Stratum│   │  │
│                               │  │  │Client │ │Client │   │Client │   │  │
│                               │  │  └───┬───┘ └───┬───┘   └───┬───┘   │  │
│                               │  └──────┼─────────┼───────────┼───────┘  │
└───────────────────────────────┴─────────┼─────────┼───────────┼──────────┘
                                          │         │           │
                                          ▼         ▼           ▼
                                    ┌──────────┬──────────┬──────────┐
                                    │ Pool A   │ Pool B   │ Pool E   │
                                    │ TCP:3333 │ TCP:3333 │ TCP:3333 │
                                    └──────────┴──────────┴──────────┘
```

**Data Flow for Multi-Pool Testing:**

```
┌─────────────────────────────────────────────────────────────────────────┐
│                                                                          │
│  Test Task (one per pool)                                               │
│  ┌────────────────────────────────────────────────────────────────┐    │
│  │                                                                 │    │
│  │  loop every 1 second:                                          │    │
│  │    1. Request ICMP ping via SharedIcmpPinger.ping(pool_ip)     │    │
│  │    2. If idle > 30s: send stratum keepalive                    │    │
│  │    3. Record metrics: { timestamp, icmp_ms, stratum_ms, ... }  │    │
│  │    4. Submit to UiBatcher.submit_update(test_id, metrics)      │    │
│  │    5. Check memory limit → trigger downsampling if needed      │    │
│  │                                                                 │    │
│  │  on stratum event:                                             │    │
│  │    1. Parse mining.notify / disconnect / etc                   │    │
│  │    2. Classify disconnects (Network/Idle/Requested)            │    │
│  │    3. Log event                                                │    │
│  │    4. Auto-reconnect if disconnected                           │    │
│  │                                                                 │    │
│  └────────────────────────────────────────────────────────────────┘    │
│                                                                          │
│  SharedIcmpPinger (singleton)                                           │
│  ┌────────────────────────────────────────────────────────────────┐    │
│  │  ping(target) → oneshot::Receiver<Duration>                    │    │
│  │    1. Get next sequence number (atomic)                        │    │
│  │    2. Register (target, seq) → oneshot::Sender in DashMap      │    │
│  │    3. Send ICMP echo request                                   │    │
│  │    4. Return receiver (caller awaits)                          │    │
│  │                                                                 │    │
│  │  receive_loop (background task)                                │    │
│  │    1. Receive ICMP reply                                       │    │
│  │    2. Extract (source_ip, seq, rtt)                            │    │
│  │    3. Find sender in DashMap, send rtt                         │    │
│  └────────────────────────────────────────────────────────────────┘    │
│                                                                          │
│  UiBatcher (singleton)                                                  │
│  ┌────────────────────────────────────────────────────────────────┐    │
│  │  submit_update(test_id, metrics)                               │    │
│  │    1. Lock pending_updates (parking_lot::Mutex)                │    │
│  │    2. Insert/update metrics for test_id                        │    │
│  │                                                                 │    │
│  │  flush_loop (background task, every 500ms)                     │    │
│  │    1. Drain all pending updates                                │    │
│  │    2. Emit single "batch-metrics-update" event to WebView      │    │
│  └────────────────────────────────────────────────────────────────┘    │
│                                                                          │
└─────────────────────────────────────────────────────────────────────────┘
```

-----

## 5. Data Model

### 5.1 Core Entities

```rust
// Connection configuration
struct ConnectionConfig {
    pool_address: String,      // "eu.stratum.slushpool.com"
    port: u16,                 // 3333
    worker: String,            // "wallet.worker1"
    password: String,          // "x"
    protocol: ProtocolVersion, // V1 or V2
    test_duration: Duration,   // 1min - 24h
}

enum ProtocolVersion {
    StratumV1,
    StratumV2,
}

// Test session state
struct TestSession {
    id: Uuid,
    config: ConnectionConfig,
    start_time: DateTime<Utc>,
    end_time: Option<DateTime<Utc>>,
    status: SessionStatus,
    measurements: Vec<LatencyMeasurement>,
    events: Vec<ConnectionEvent>,
}

enum SessionStatus {
    Running,
    Completed,
    Stopped,
    Failed(String),
}

// Individual measurements (every 1 second)
struct LatencyMeasurement {
    timestamp: DateTime<Utc>,
    icmp_ping_ms: Option<f64>,     // None if ICMP blocked
    stratum_latency_ms: Option<f64>, // None if no response
    connection_active: bool,
}

// Connection events
struct ConnectionEvent {
    timestamp: DateTime<Utc>,
    event_type: EventType,
    details: Option<String>,
}

enum EventType {
    Connected,
    Disconnected { classification: DisconnectType },
    Reconnecting,
    JobReceived { job_id: String },
    AuthSuccess,
    AuthFailed,
    PoolMessage { message: String },
    Error,
}

// Disconnection classification (Section 3.6)
enum DisconnectType {
    NetworkError {
        error_code: Option<i32>,
        error_message: String,
    },
    PoolIdleTimeout {
        idle_duration_sec: u64,
    },
    PoolRequested {
        new_host: Option<String>,
        new_port: Option<u16>,
        wait_time_sec: u32,
    },
    Unknown,
}

// Disconnection statistics
struct DisconnectStats {
    network_errors: u32,
    pool_idle_timeouts: u32,
    pool_requested: u32,
    total: u32,
}

// Pool server assessment (Section 3.7)
struct ServerAssessment {
    // Server processing time
    server_processing_min_ms: f64,
    server_processing_avg_ms: f64,
    server_processing_max_ms: f64,
    server_processing_jitter_ms: f64,
    server_processing_rating: Rating,
    
    // Protocol info
    protocol_version: ProtocolVersion,
    server_software: Option<String>,  // e.g., "ckpool/1.0"
    
    // Capabilities
    capabilities: ProtocolCapabilities,
}

enum ProtocolCapabilities {
    V1(StratumV1Capabilities),
    V2(StratumV2Capabilities),
}

struct StratumV1Capabilities {
    // Core (always true)
    mining_subscribe: bool,
    mining_authorize: bool,
    
    // Extensions
    mining_set_difficulty: bool,
    mining_set_extranonce: bool,
    mining_suggest_difficulty: bool,
    mining_suggest_target: bool,
    client_reconnect: bool,
    client_get_version: bool,
    client_show_message: bool,
}

struct StratumV2Capabilities {
    mining_protocol: bool,
    job_declaration_protocol: bool,
    template_distribution_protocol: bool,
    noise_version: String,
    header_only_mining: bool,
}

// Aggregated report data
struct TestReport {
    session: TestSession,
    
    // Latency stats
    icmp_min_ms: f64,
    icmp_avg_ms: f64,
    icmp_max_ms: f64,
    stratum_min_ms: f64,
    stratum_avg_ms: f64,
    stratum_max_ms: f64,
    
    // Stability stats
    jitter_ms: f64,
    packet_loss_percent: f64,
    uptime_percent: f64,
    total_jobs_received: u32,
    
    // Disconnection stats (Section 3.6)
    disconnect_stats: DisconnectStats,
    disconnect_log: Vec<DisconnectEvent>,
    
    // Server assessment (Section 3.7)
    server_assessment: ServerAssessment,
    
    // Ratings
    network_rating: Rating,      // Based on latency, jitter, packet loss
    stability_rating: Rating,    // Based on network errors only (not idle timeouts)
    server_rating: Rating,       // Based on server processing time
    overall_rating: Rating,
    overall_score: u8, // 0-100
}

struct DisconnectEvent {
    timestamp: DateTime<Utc>,
    disconnect_type: DisconnectType,
    duration_offline_ms: u64,
    time_since_last_job_sec: u64,
}

enum Rating {
    Excellent,
    Good,
    Acceptable,
    Poor,
}

// ==========================================
// Multi-Pool Testing (Section 3.8)
// ==========================================

// Manager for multiple concurrent tests
struct MultiTestManager {
    tests: DashMap<Uuid, TestSession>,
    shared_pinger: Arc<SharedIcmpPinger>,
    ui_batcher: Arc<UiBatcher>,
    memory_manager: Arc<MemoryManager>,
    max_concurrent_tests: usize,  // Default: 10
}

// Shared ICMP Pinger (singleton)
struct SharedIcmpPinger {
    socket: RawSocket,
    pending_requests: DashMap<(IpAddr, u16), oneshot::Sender<Duration>>,
    sequence_counter: AtomicU16,
}

// UI Update Batcher (singleton)
struct UiBatcher {
    pending_updates: Mutex<HashMap<Uuid, TestMetrics>>,
    update_interval_ms: u64,  // Default: 500
}

// Memory Manager for long tests
struct MemoryManager {
    max_points_per_test: usize,       // Default: 7200 (2 hours at 1/sec)
    downsample_policy: DownsamplePolicy,
    total_memory_limit_mb: usize,     // Default: 512
}

enum DownsamplePolicy {
    Adaptive {
        // 0-1h: 1 sec intervals
        // 1-6h: 10 sec intervals  
        // 6-24h: 60 sec intervals
    },
    RingBuffer {
        max_points: usize,
    },
}

// Aggregated measurement (for downsampled data)
struct AggregatedMeasurement {
    timestamp: DateTime<Utc>,
    period_seconds: u32,              // 1, 10, or 60
    icmp_ping: AggregatedStats,
    stratum_latency: AggregatedStats,
    server_processing: AggregatedStats,
    packet_loss_percent: f64,
    disconnects_in_period: u32,
}

struct AggregatedStats {
    min: f64,
    avg: f64,
    max: f64,
    sample_count: u32,
}

// Comparative report for multiple pools
struct ComparativeReport {
    test_date: DateTime<Utc>,
    duration: Duration,
    pools_tested: usize,
    
    // Individual reports
    pool_reports: Vec<TestReport>,
    
    // Ranking (sorted by overall_score descending)
    ranking: Vec<PoolRanking>,
    
    // Recommendations
    recommended_primary: Option<Uuid>,
    recommended_failover: Option<Uuid>,
    not_recommended: Vec<Uuid>,
}

struct PoolRanking {
    test_id: Uuid,
    pool_address: String,
    rank: u8,              // 1 = best
    overall_score: u8,     // 0-100
    network_score: u8,
    server_score: u8,
    stability_score: u8,
}

// Real-time comparison data (for UI table)
struct ComparisonTableRow {
    test_id: Uuid,
    pool_address: String,
    port: u16,
    status: SessionStatus,
    
    // Live metrics
    current_ping_ms: Option<f64>,
    current_stratum_ms: Option<f64>,
    current_server_ms: Option<f64>,
    
    // Aggregated metrics  
    avg_ping_ms: f64,
    avg_stratum_ms: f64,
    avg_server_ms: f64,
    
    // Ratings
    ping_rating: Rating,
    stratum_rating: Rating,
    server_rating: Rating,
    
    // Stats
    uptime_percent: f64,
    network_errors: u32,
}
```

### 5.2 Tauri Commands (IPC)

```rust
// ==========================================
// Single Test Commands
// ==========================================

// Start test with configuration
#[tauri::command]
async fn start_test(config: ConnectionConfig) -> Result<Uuid, String>;

// Stop running test
#[tauri::command]
async fn stop_test(session_id: Uuid) -> Result<(), String>;

// Get current metrics (called every second from frontend)
#[tauri::command]
async fn get_current_metrics(session_id: Uuid) -> Result<CurrentMetrics, String>;

// Get final report
#[tauri::command]
async fn get_report(session_id: Uuid) -> Result<TestReport, String>;

// Export report
#[tauri::command]
async fn export_report(session_id: Uuid, format: ExportFormat, path: String) -> Result<(), String>;

enum ExportFormat {
    Png,
    Pdf,
    Html,
}

// ==========================================
// Multi-Pool Testing Commands (Section 3.8)
// ==========================================

// Add a new test to the manager (does not start it)
#[tauri::command]
async fn add_test(config: ConnectionConfig) -> Result<Uuid, String>;

// Remove a test from the manager
#[tauri::command]
async fn remove_test(session_id: Uuid) -> Result<(), String>;

// Start all tests simultaneously
#[tauri::command]
async fn start_all_tests() -> Result<Vec<Uuid>, String>;

// Stop all tests simultaneously
#[tauri::command]
async fn stop_all_tests() -> Result<(), String>;

// Get comparison table data (for UI)
#[tauri::command]
async fn get_comparison_table() -> Result<Vec<ComparisonTableRow>, String>;

// Get comparative report (after tests complete)
#[tauri::command]
async fn get_comparative_report() -> Result<ComparativeReport, String>;

// Export comparative report
#[tauri::command]
async fn export_comparative_report(format: ExportFormat, path: String) -> Result<(), String>;

// Get current test count and limits
#[tauri::command]
async fn get_test_limits() -> Result<TestLimits, String>;

struct TestLimits {
    current_tests: usize,
    max_tests: usize,           // 10
    memory_used_mb: usize,
    memory_limit_mb: usize,     // 512
}
```

### 5.3 Frontend Events (Tauri → WebView)

```javascript
// ==========================================
// Single Test Events
// ==========================================

// Listen for real-time metric updates (single test mode)
listen('metrics-update', (event) => {
  // { icmp_ping: 47, stratum_latency: 52, status: "connected", ... }
  updateDashboard(event.payload);
  updateChart(event.payload);
});

// Listen for connection events
listen('connection-event', (event) => {
  // { test_id: "...", type: "disconnected", classification: "network_error", ... }
  addToEventLog(event.payload);
  markOnChart(event.payload);
});

// Listen for test completion
listen('test-complete', (event) => {
  showReport(event.payload);
});

// ==========================================
// Multi-Pool Testing Events (Section 3.8)
// ==========================================

// Batched metrics update (every 500ms, all tests combined)
listen('batch-metrics-update', (event) => {
  // Array of { test_id, pool_address, metrics: {...} }
  // [
  //   { test_id: "uuid1", pool: "eu.braiins.com:3333", ping: 45, stratum: 52, ... },
  //   { test_id: "uuid2", pool: "us.braiins.com:3333", ping: 142, stratum: 156, ... },
  //   ...
  // ]
  updateComparisonTable(event.payload);
  updateCombinedChart(event.payload);
});

// Test added to manager
listen('test-added', (event) => {
  // { test_id: "...", config: {...} }
  addRowToTable(event.payload);
});

// Test removed from manager
listen('test-removed', (event) => {
  // { test_id: "..." }
  removeRowFromTable(event.payload.test_id);
});

// All tests completed
listen('all-tests-complete', (event) => {
  // { comparative_report: {...} }
  showComparativeReport(event.payload.comparative_report);
});

// Memory warning (approaching limit)
listen('memory-warning', (event) => {
  // { used_mb: 450, limit_mb: 512, message: "..." }
  showMemoryWarning(event.payload);
});
```

-----

## 6. UI/UX Design

### 6.1 Design Principles

- **Simplicity First:** Минимум элементов, максимум информации
- **Dark Theme:** Комфортно для длительного мониторинга
- **Color Semantics:** Зелёный = хорошо, Красный = плохо
- **Responsive:** Корректное отображение при разных размерах окна
- **Modern Look:** Скруглённые углы, subtle shadows, градиенты

### 6.2 Color Palette

```css
:root {
  /* Background */
  --bg-primary: #0f172a;    /* Dark blue */
  --bg-secondary: #1e293b;  /* Lighter blue */
  --bg-card: #334155;       /* Card background */
  
  /* Text */
  --text-primary: #f8fafc;
  --text-secondary: #94a3b8;
  
  /* Accent */
  --accent-blue: #3b82f6;
  --accent-purple: #8b5cf6;
  
  /* Status colors */
  --status-excellent: #22c55e;
  --status-good: #84cc16;
  --status-acceptable: #eab308;
  --status-poor: #ef4444;
  
  /* Chart */
  --chart-line: #3b82f6;
  --chart-disconnect: #ef4444;
}
```

### 6.3 Window Specifications

- **Default Size:** 800 x 600 px
- **Minimum Size:** 640 x 480 px
- **Resizable:** Yes
- **Title:** “StratumTester v1.0”

### 6.4 UI States

**State 1: Configuration (Initial)**

- Form for pool connection details
- Protocol selector (V1/V2)
- Duration slider/dropdown
- “Start Test” button (primary, prominent)

**State 2: Testing (Running)**

- Real-time metrics cards
- Live latency graph
- Event log (collapsible)
- Progress indicator (time remaining)
- “Stop Test” button (secondary)

**State 3: Report (Complete)**

- Full report with all metrics
- Latency graph (full test duration)
- Disconnection log
- Export buttons (PNG, PDF, HTML)
- “New Test” button

### 6.5 Banner Specifications

**Location:** Footer of main window (always visible)
**Size:** Full width, 48px height
**Content:**

- Robot emoji 🤖
- Text: “Whatsminer Manager Bot — Управляйте майнерами через Telegram”
- Link: t.me/whatsminer_manager_bot
  **Behavior:** Clickable, opens link in default browser
  **Style:** Subtle gradient background, не отвлекает от основного контента

-----

## 7. Security Considerations

### 7.1 Data Privacy

|Aspect            |Implementation                                         |
|------------------|-------------------------------------------------------|
|Credential Storage|Пароль воркера хранится только в памяти во время сессии|
|Data Transmission |Данные отправляются только на указанный пул            |
|Telemetry         |Никакой телеметрии, никаких внешних запросов           |
|Local Storage     |Отчёты сохраняются только по запросу пользователя      |

### 7.2 Network Security

- Stratum V2 использует Noise Protocol для шифрования
- Stratum V1 передаёт данные в открытом виде (особенность протокола)
- Приложение не принимает входящих соединений
- Нет уязвимостей типа remote code execution

### 7.3 Open Source Considerations

- Код будет публичным на GitHub
- Лицензия: MIT (для максимального распространения)
- Отсутствие secrets/credentials в репозитории
- Reproducible builds (можно проверить соответствие бинарника исходникам)

-----

## 8. Development Phases

### Phase 1: MVP (2 weeks)

**Goals:** Базовая функциональность для демонстрации концепции

**Deliverables:**

- [ ] Tauri проект со структурой
- [ ] Stratum V1 клиент (connect, authorize, receive jobs)
- [ ] ICMP ping измерения
- [ ] Базовый UI (форма + простой dashboard)
- [ ] Таймер теста (фиксированные интервалы)
- [ ] Консольный вывод метрик

**Technical Tasks:**

1. Setup Tauri 2.x project
1. Implement TCP connection to pool
1. Implement Stratum V1 JSON-RPC
1. Add surge-ping for ICMP
1. Create basic HTML/CSS UI
1. Wire up Tauri commands

### Phase 2: Full V1 (2 weeks)

**Goals:** Полноценная версия со Stratum V1

**Deliverables:**

- [ ] Real-time график latency
- [ ] Цветовая индикация метрик
- [ ] Генерация отчёта в UI
- [ ] Экспорт в PNG, PDF, HTML
- [ ] Баннер Whatsminer Manager Bot
- [ ] Auto-reconnect логика
- [ ] Event logging
- [ ] Disconnection classification (Network Error / Pool Idle / Pool Requested)
- [ ] Pool Server Assessment (processing time, capabilities)

**Technical Tasks:**

1. Integrate Chart.js
1. Implement metrics aggregation
1. Create report view component
1. Add PDF generation (printpdf)
1. Add PNG export (html2canvas)
1. Add HTML export (template)
1. Style banner component
1. Implement disconnection classification logic
1. Add protocol capability detection
1. Calculate server processing time

### Phase 3: Stratum V2 (2 weeks)

**Goals:** Добавление поддержки Stratum V2

**Deliverables:**

- [ ] Stratum V2 Mining Protocol клиент
- [ ] Noise Protocol шифрование
- [ ] Selector V1/V2 в UI
- [ ] Тестирование с Braiins Pool

**Technical Tasks:**

1. Study SV2 specification
1. Implement binary framing
1. Integrate noise-protocol crate
1. Implement SetupConnection, OpenChannel
1. Test with sv2-compatible pools

### Phase 4: Multi-Pool Testing (2 weeks)

**Goals:** Параллельное тестирование до 10 пулов

**Deliverables:**

- [ ] SharedIcmpPinger (single socket, multiplexed)
- [ ] UiBatcher (500ms batch updates)
- [ ] MemoryManager (adaptive downsampling)
- [ ] Multi-pool configuration UI
- [ ] Comparison table view
- [ ] Combined latency graph (multi-line)
- [ ] Comparative Report with ranking
- [ ] Export comparative report

**Technical Tasks:**

1. Implement SharedIcmpPinger with DashMap
1. Implement UiBatcher with parking_lot::Mutex
1. Implement MemoryManager with downsampling
1. Create MultiTestManager
1. Update UI for comparison table
1. Implement multi-line Chart.js graph
1. Create ComparativeReport generator
1. Add pool ranking algorithm
1. Test with 10 concurrent pools
1. Memory profiling and optimization

### Phase 5: Polish & Release (1 week)

**Goals:** Готовность к публичному релизу

**Deliverables:**

- [ ] Тестирование на разных пулах
- [ ] Обработка edge cases
- [ ] README.md для GitHub
- [ ] GitHub Actions для builds
- [ ] Релиз v1.0.0

**Technical Tasks:**

1. Cross-pool testing
1. Error handling improvements
1. Write documentation
1. Setup CI/CD
1. Create GitHub release

-----

## 9. Potential Challenges & Solutions

### Challenge 1: Stratum V2 Complexity

**Problem:** SV2 значительно сложнее V1 — бинарный протокол, шифрование, несколько sub-протоколов.

**Solution:**

- Использовать существующие Rust crates где возможно
- Реализовать только Mining sub-протокол (достаточно для тестирования)
- Изучить референсную имплементацию stratum-mining/stratum

### Challenge 2: ICMP Blocked by Pools

**Problem:** Некоторые пулы блокируют ICMP ping для защиты от DDoS.

**Solution:**

- Реализовать TCP ping как fallback
- Чётко указывать в UI когда ICMP недоступен
- Stratum latency остаётся primary метрикой

### Challenge 3: Pool Protocol Variations

**Problem:** Разные пулы имеют вариации в реализации Stratum.

**Solution:**

- Тестировать на топ-5 популярных пулах
- Гибкая обработка JSON полей
- Логирование для отладки новых пулов

### Challenge 4: Long Test Duration

**Problem:** 24-часовые тесты требуют стабильной работы приложения.

**Solution:**

- Периодический сброс данных в файл (crash recovery)
- Ограничение количества точек на графике (downsampling)
- Memory-efficient хранение измерений

### Challenge 5: PDF Generation Cross-Platform

**Problem:** Генерация PDF в Rust может быть сложной.

**Solution:**

- Использовать printpdf для простых отчётов
- Альтернатива: генерировать HTML и конвертировать через wkhtmltopdf (bundled)

### Challenge 6: Pool Idle Timeout Handling

**Problem:** Пулы отключают клиентов, которые не отправляют шары (~10 минут таймаут). Это ожидаемое поведение для диагностического инструмента, но может запутать пользователей.

**Solution:**

- Интеллектуальная классификация разрывов по времени с последней `mining.notify`
- Отдельный подсчёт Network Errors и Pool Idle Timeouts
- Pool Idle Timeouts не влияют на оценку качества сети
- Информативные сообщения в UI объясняющие причину разрыва
- Автоматический реконнект с минимальной задержкой

### Challenge 7: Server Processing Time Accuracy

**Problem:** Точный расчёт времени обработки на сервере требует вычитания сетевой задержки из общего времени ответа. Если ICMP заблокирован, расчёт усложняется.

**Solution:**

- Primary: Server Processing = Stratum Response − ICMP RTT
- Fallback: Использовать TCP handshake time как baseline
- Усреднение по множеству измерений для уменьшения погрешности
- Отображать confidence level если точность ограничена

### Challenge 8: Multi-Pool Concurrent Testing

**Problem:** Параллельное тестирование до 10 пулов требует эффективного управления ресурсами:

- ICMP сокеты конфликтуют при множественных экземплярах
- UI updates каждую секунду от 10 источников перегружают WebView
- Память растёт линейно с количеством тестов и их длительностью

**Solution:**

**ICMP Sockets:**

- Единый SharedIcmpPinger для всех тестов
- Мультиплексирование по ICMP sequence number
- DashMap для concurrent доступа к pending requests

**UI Performance:**

- UiBatcher собирает updates от всех тестов
- Batch emit каждые 500ms вместо 10 events/sec
- Canvas-based графики вместо SVG для лучшей производительности
- Виртуализация таблицы при большом количестве тестов

**Memory Management:**

- Adaptive downsampling: 1s → 10s → 60s intervals
- Max 512MB total memory limit
- Warning при приближении к лимиту
- Автоматическая агрегация старых данных

-----

## 10. Future Expansion

### Version 1.x (Near-term)

- **Pool Presets:** Встроенные настройки популярных пулов
- **History:** Сохранение истории тестов локально
- **Themes:** Light/Dark theme toggle
- **Import/Export Config:** Сохранение конфигураций multi-pool тестов

### Version 2.x (Mid-term)

- **Auto-detect Protocol:** Автоматическое определение V1/V2
- **Alerts:** Уведомления при превышении пороговых значений
- **CLI Mode:** Запуск из командной строки для автоматизации
- **Scheduled Tests:** Автоматические тесты по расписанию

### Version 3.x (Long-term)

- **Cross-platform:** macOS и Linux версии
- **Integration:** API для интеграции с мониторинг-системами
- **Cloud Reports:** Опциональная загрузка отчётов для sharing
- **Localization:** Мультиязычный интерфейс

-----

## 11. Appendix

### A. Stratum V1 Protocol Reference

```json
// mining.subscribe
→ {"id": 1, "method": "mining.subscribe", "params": ["StratumTester/1.0"]}
← {"id": 1, "result": [[["mining.notify", "ae6812eb4cd7735a302a8a9dd95cf71f"]], "08000002", 4], "error": null}

// mining.authorize  
→ {"id": 2, "method": "mining.authorize", "params": ["wallet.worker", "x"]}
← {"id": 2, "result": true, "error": null}

// mining.notify (from pool)
← {"method": "mining.notify", "params": ["job_id", "prev_hash", "coinbase1", "coinbase2", ["merkle"], "version", "nbits", "ntime", true]}

// mining.set_difficulty (from pool)
← {"method": "mining.set_difficulty", "params": [difficulty]}
```

### B. Stratum V2 Protocol Reference

Documentation: https://stratumprotocol.org/specification/

Key message types for Mining Protocol:

- SetupConnection
- SetupConnection.Success
- OpenStandardMiningChannel
- OpenStandardMiningChannel.Success
- NewMiningJob
- SetNewPrevHash

### C. Recommended Testing Pools

|Pool        |V1 Address                            |V2 Address                            |
|------------|--------------------------------------|--------------------------------------|
|Braiins Pool|stratum+tcp://stratum.braiins.com:3333|stratum+tcp://stratum.braiins.com:3336|
|F2Pool      |stratum+tcp://btc.f2pool.com:3333     |—                                     |
|ViaBTC      |stratum+tcp://btc.viabtc.com:3333     |—                                     |
|Antpool     |stratum+tcp://stratum.antpool.com:3333|—                                     |

### D. References

1. Stratum V1 Protocol: https://en.bitcoin.it/wiki/Stratum_mining_protocol
1. Stratum V2 Protocol: https://stratumprotocol.org/
1. Tauri Documentation: https://tauri.app/
1. 2miners stratum-ping tool: https://github.com/2miners/stratum-ping

-----

## 12. Approval

|Role         |Name|Date|Signature|
|-------------|----|----|---------|
|Product Owner|    |    |         |
|Tech Lead    |    |    |         |
|Developer    |    |    |         |

-----

*This document is version controlled. Last updated: December 11, 2025*.
