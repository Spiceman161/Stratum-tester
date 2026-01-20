# StratumTester Documentation Index

Navigation guide for StratumTester documentation. Use this index to find relevant modules and architecture documentation.

## Core Implementation (Iteration 1-2)

### Data Models & Architecture
- [**01 - Core Data Models**](modules/01-core-data-models.md)
  - ConnectionConfig (pool settings, validation)
  - ProtocolVersion (V1 vs V2)
  - TestSession (lifecycle, state machine)
  - LatencyMeasurement (network + Stratum latency)
  - ConnectionEvent / EventType (state changes)
  - DisconnectType & DisconnectStats (classification algorithm)
  - Rating (5-point quality scale with all thresholds)
  - TestReport (aggregated statistics)
  - **PRD Sections:** 3.1, 3.2, 3.3, 3.5, 3.6, 3.7, Section 5

### Test Execution
- [**05 - Single-Pool Test Runner**](modules/05-runner.md) (Iteration 2)
  - Background task spawning with `run_single_test()`
  - 1-second measurement loop (ICMP + Stratum latency)
  - Session state management (Arc<Mutex<HashMap>>)
  - Disconnection classification algorithm
  - Auto-reconnect with exponential backoff
  - Graceful degradation (ICMP fallback)
  - Duration timeout and user-initiated stop
  - **PRD Sections:** 3.1, 3.2, 3.6
  - **Test Coverage:** 25 unit tests in src-tauri/src/runner/tests.rs

- [**06 - Event Logging & Russian Mining Jargon**](modules/06-logging-system.md) (NEW - Phase 2)
  - Dual logging (file rotation + real-time UI emission)
  - Daily rotating logs to %APPDATA%/StratumTester/logs/
  - Russian mining jargon formatter (11 event types, 4 disconnect types)
  - Tauri event emission (app-log-event) with LogEvent struct
  - Milestone progress messages (60s, 5min, 10min, 15min, 30min, 1h)
  - Frontend EventLogger class with circular buffer (500 entries)
  - Download logs functionality
  - **PRD Sections:** 6.4 (Event Logging)
  - **Test Coverage:** 61 unit tests + 23 integration tests = 84 tests

### IPC & Architecture
- [**Tauri IPC Interface**](architecture/tauri-ipc-interface.md)
  - 5 Tauri commands (start_test, stop_test, get_current_metrics, get_report, export_report)
  - AppState management with session task handles
  - Frontend ↔ Backend communication patterns
  - Error handling & serialization
  - Thread safety & concurrency model
  - **PRD Sections:** 5.1, UI/UX Design patterns

- [**Cross-Platform Support**](architecture/cross-platform-support.md)
  - ICMP vs TCP measurement comparison (accuracy, privileges, performance)
  - Platform-specific behavior (Windows, macOS, Linux)
  - Automatic fallback mechanism with transparent API
  - Platform-specific privilege hints in logs
  - Integration with Runner module (uses pool port for TCP fallback)
  - User guide for different platforms
  - **PRD Section:** 3.2 (Dual Latency Monitoring with fallback)

## Stratum Protocol Implementation (Iterations 3 & 7)

### Stratum V1 (Iteration 3)
- [**10 - Stratum V1 Client**](modules/10-stratum-v1-client.md) (COMPLETE)
  - TCP connection lifecycle (TcpStream with split read/write)
  - JSON-RPC message format (request ID generation, error detection)
  - mining.subscribe (protocol negotiation with client identification)
  - mining.authorize (worker authentication)
  - mining.notify (async job notification receiving)
  - client.reconnect handling (detected from server messages)
  - Idle timeout detection (time-based classification)
  - Latency measurement (timed request/response cycles)
  - **PRD Sections:** 3.1, 3.2, 3.6, 3.7
  - **Test Coverage:** 27 unit tests in src-tauri/src/stratum/tests.rs

### Stratum V2 (Iteration 7)
- [**11 - Stratum V2 Client**](modules/11-stratum-v2-client.md) (COMPLETE)
  - Binary protocol with 6-byte header (extension_type U16, msg_type U8, msg_length U24)
  - Message types: SetupConnection (0x00), OpenStandardMiningChannel (0x12), NewMiningJob (0x15)
  - Protocol flow: SetupConnection → OpenStandardMiningChannel → continuous NewMiningJob
  - Little-endian encoding (U16, U32, U24, F32, STR0_255)
  - Noise Protocol encryption framework (stubbed for MVP, plaintext mode)
  - Auto-reconnect with exponential backoff (same algorithm as V1)
  - Latency measurement via SetupConnection round-trip
  - Channel lifecycle management (channel_id tracking)
  - Protocol capability detection (protocol field: Mining=0, Job Declaration=1, Template Distribution=2)
  - Version negotiation (min_version=2, max_version=2, used_version from server)
  - **PRD Sections:** 3.1 (F1.3), 3.2, 3.6, 3.7, Phase 3 (Section 8)
  - **Test Coverage:** 40 unit tests in src-tauri/src/stratum/v2.rs + 33 integration tests in tests/stratum_v2_integration.rs

## Metrics & Monitoring (Iteration 3)

### Dual Latency Measurement
- [**20 - Metrics Collection**](modules/20-metrics-collection.md) (COMPLETE - Iteration 3 + TCP Fallback)
  - **ICMP Ping:** surge-ping ICMP Echo Request/Reply with hostname resolution
  - **TCP Fallback:** Automatic TCP connection timing (cross-platform, no privileges needed)
  - **Stratum Latency:** Application-level response time measurement
  - **MetricsCollector:** Orchestration of dual measurements at 1-second intervals
  - **LatencyTracker:** Statistical aggregation (min/avg/max/jitter)
  - **Graceful Degradation:** Continues with TCP fallback if ICMP unavailable
  - **Packet Loss Tracking:** Helper function for future extension
  - **PRD Sections:** 3.2, 3.7
  - **Test Coverage:** 38 unit tests + 26 integration tests + 25 TCP fallback tests + 16 TCP integration tests = 105 tests
  - **File Structure:**
    - `src-tauri/src/metrics/icmp.rs` - IcmpPinger with ICMP/TCP fallback, new `new_with_port()`, `is_using_tcp_fallback()`, `get_pinger_type()`
    - `src-tauri/src/metrics/collector.rs` - MetricsCollector orchestration
    - `src-tauri/src/metrics/tracker.rs` - LatencyTracker statistics
    - `src-tauri/src/metrics/mod.rs` - Helper functions and re-exports

- [**43 - TCP Ping Fallback**](modules/43-tcp-ping-fallback.md) (COMPLETE - Phase 3)
  - TCP connection timing as ICMP alternative (no privileges required)
  - 5-second timeout with full error handling
  - Async implementation for concurrent measurements
  - Integration with MultiTestManager when ICMP unavailable (shared_pinger is None)
  - Cross-platform support (Windows, macOS, Linux without root)
  - **PRD Sections:** 3.2 (F2.6), 3.8 (F8.6)
  - **Test Coverage:** 17 unit tests (success, timeout, connection refused, error messages, concurrency, edge cases)
  - **File:** `src-tauri/src/multi/tcp_ping.rs` - tcp_ping() async function

### Server Assessment
- [**25 - Server Assessment**](modules/25-server-assessment.md) (COMPLETE)
  - Server processing time calculation (Stratum response - ICMP RTT)
  - Protocol capability detection (Stratum V1 extensions, V2 sub-protocols)
  - Server software identification
  - Rating system (Excellent < 20ms, Good 20-50ms, Acceptable 50-100ms, Poor > 100ms)
  - Integration with TestSession for dynamic capability observation
  - Integration with TestReport for overall score weighting
  - Jitter calculation (server processing time variability)
  - **PRD Sections:** 3.7, 5.1

- [**41 - Capabilities Detection & Server-Side Messages**](modules/41-capabilities-detection.md) (COMPLETE - Phase 2)
  - Active capabilities testing (client.get_version, mining.suggest_difficulty, mining.suggest_target, mining.extranonce.subscribe)
  - Passive capabilities detection (mining.notify, client.reconnect, client.show_message observation)
  - Server-side message handling (client.get_version response, client.show_message, client.reconnect)
  - New PoolRequestedReconnect event type with parameters (new_host, new_port, wait_time_sec)
  - Enhanced disconnect classification with priority algorithm (PoolRequested > PoolIdleTimeout > NetworkError)
  - Server software version detection and storage
  - Russian jargon formatting for new event types
  - **PRD Sections:** 3.7 (F7.2, F7.4), 3.6 (F6.2)
  - **Test Coverage:** Active detection tests, passive detection tests, disconnect classification priority tests
  - **File Structure:**
    - `src-tauri/src/runner/mod.rs` - perform_capabilities_detection() (lines 137-191), spawn_jobs_listener() (lines 39-135)
    - `src-tauri/src/stratum/v1.rs` - client.get_version response handling (lines 319-336)
    - `src-tauri/src/runner/task.rs` - classify_disconnect() priority algorithm (lines 83-130)
    - `src-tauri/src/models/event.rs` - PoolRequestedReconnect event type (lines 66-79)
    - `src-tauri/src/logging/jargon.rs` - Russian jargon for PoolRequestedReconnect

## Disconnection Handling & Reconnection (Iteration 5)

### Reconnection Logic
- [**21 - Auto-Reconnect Logic**](modules/21-auto-reconnect-logic.md) (COMPLETE)
  - Exponential backoff strategy (1s → 2s → 4s → 8s → max 60s)
  - Pool-initiated reconnect detection (client.reconnect command)
  - Disconnection classification (Network Error, Pool Idle, Pool Requested)
  - Duration tracking for offline periods
  - Real-time UI feedback with countdown timers
  - Emoji-coded disconnect types (🔴 Network Error, 🟡 Pool Idle, 🔵 Pool Requested)
  - **PRD Section:** 3.6 (F6.1-F6.6)

## Dashboard & Real-Time UI (Iteration 4)

### Frontend Components
- [**26 - Real-time Dashboard**](modules/26-real-time-dashboard.md) (COMPLETE)
  - LatencyChart class (Chart.js wrapper)
  - Live dual-latency graph (ICMP + Stratum)
  - Metrics cards with color-coded ratings
  - Connection status indicator
  - Real-time metrics polling (1-second intervals)
  - Memory management (300 data points rolling window)
  - Disconnection detection and marking
  - Test progress timer
  - **PRD Sections:** 3.4 (F4.1-F4.8), 6.2, 4.1
  - **Test Coverage:** Manual browser testing (Chrome DevTools)
  - **File Structure:**
    - `src/scripts/chart.js` - LatencyChart class (254 lines)
    - `src/scripts/main.js` - Dashboard integration (409 lines)
    - `src/index.html` - Dashboard UI structure + Chart.js CDN

## UI Enhancements

### Internationalization (i18n)
- [**42 - i18n System**](modules/42-i18n-system.md) (COMPLETE - UI Enhancement)
  - I18nManager singleton class for translation management
  - Support for multiple languages (Russian, English)
  - Declarative HTML translation (`data-i18n` attributes)
  - Programmatic translation API (`i18n.t()` method)
  - localStorage persistence for user language preference
  - Automatic DOM updates on language change
  - Language switcher UI component
  - String interpolation support (for future use)
  - **PRD Reference:** Not in original PRD (enhancement feature)
  - **Implementation:** Added in branch `claude/add-ui-translation-TzlZa`
  - **File Structure:**
    - `src/i18n/i18n.js` - I18nManager class (220 lines)
    - `src/i18n/en.js` - English translations (210 lines)
    - `src/i18n/ru.js` - Russian translations (210 lines)
    - `src/scripts/main.js` - Language switcher integration
    - `src/index.html` - Language switcher UI, data-i18n attributes

## Report Generation & Export (Iteration 6)

### Report Output
- [**30 - Report Generation**](modules/30-report-generation.md) (COMPLETE)
  - DisconnectEvent struct with timestamps and classification
  - HTML report generation with styled metrics and disconnection log
  - PDF export (printpdf) with comprehensive metrics
  - PNG export (html2canvas) with base64 encoding/decoding
  - Color-coded ratings (Excellent/Good/Acceptable/Poor)
  - Disconnection log with timestamps and context (F5.5)
  - Server assessment integration with capabilities
  - **PRD Sections:** 3.5, 3.6, 3.7
  - **Test Coverage:** Base64 decoder (8 test cases), report generation paths
  - **File Structure:**
    - `src-tauri/src/report/mod.rs` - Export orchestration
    - `src-tauri/src/report/html.rs` - HTML generation (348 lines)
    - `src-tauri/src/report/pdf.rs` - PDF generation (350 lines)
    - `src-tauri/src/models/report.rs` - TestReport structure
    - `src-tauri/src/models/event.rs` - DisconnectEvent structure (lines 210-242)
    - `src-tauri/src/main.rs` - Tauri commands (save_png_file, base64_decode)

## Multi-Pool Testing (Iteration 8)

### Multi-Pool Orchestration
- [**40 - Multi-Pool Testing**](modules/40-multi-pool-testing.md) (COMPLETE)
  - MultiTestManager for coordinating up to 10 concurrent tests
  - SharedIcmpPinger with DashMap multiplexing (single socket, 10 tests)
  - UiBatcher for 500ms update batching (10 tests → 2 UI events/sec)
  - MemoryManager with adaptive downsampling (24h tests, <1GB memory)
  - ComparativeReport and PoolRanking with recommendations
  - ComparisonTableRow for real-time comparison table
  - AggregatedMeasurement and AggregatedStats for downsampled data
  - TestLimits resource tracking
  - **PRD Sections:** 3.8 (F8.1-F8.8), 5.1 (Data Models), 5.2 (Tauri Commands)
  - **Test Coverage:**
    - Unit tests: SharedIcmpPinger (sequence, cloning, localhost ping)
    - Unit tests: UiBatcher (submit, batching, concurrent operations, clearing)
    - Unit tests: MemoryManager (downsampling, memory estimation, aggregation)
    - Unit tests: Data models (stats merging, limits checking, policy defaults)
  - **File Structure:**
    - `src-tauri/src/multi/manager.rs` - MultiTestManager orchestration
    - `src-tauri/src/multi/pinger.rs` - SharedIcmpPinger with multiplexing
    - `src-tauri/src/multi/batcher.rs` - UiBatcher update aggregation
    - `src-tauri/src/multi/memory.rs` - MemoryManager downsampling
    - `src-tauri/src/multi/mod.rs` - Module overview and exports
    - `src-tauri/src/models/multi.rs` - All data structures and models

## Quick Reference

### By PRD Section
| Section | Module | Iteration | Status |
|---------|--------|-----------|--------|
| 3.1 (Stratum Clients) | 05-Runner, 10-Stratum V1, 11-Stratum V2 | 2, 3, 7 | Complete/Complete/Complete |
| 3.2 (Dual Latency) | 05-Runner, 01-Core Models, 20-Metrics | 2, 1, 3 | Complete/Complete/Complete |
| 3.3 (Configuration) | 01-Core Models | 1 | Complete |
| 3.4 (Real-time Dashboard) | 26-Dashboard | 4 | Complete |
| 3.5 (Report Generation) | 30-Report Generation | 6 | Complete |
| 3.6 (Disconnection) | 05-Runner, 01-Core Models, 21-Auto-Reconnect, 41-Capabilities | 2, 1, 5, Phase 2 | Complete/Complete/Complete/Complete |
| 3.7 (Server Processing) | 25-Server Assessment, 20-Metrics, 41-Capabilities | 3, 3, Phase 2 | Complete/Complete/Complete |
| 3.8 (Multi-Pool Testing) | 40-Multi-Pool Testing | 8 | Complete |
| Section 5 (Data Model) | 01-Core Models, 25-Server Assessment, 40-Multi-Pool | 1, 3, 8 | Complete/Complete/Complete |
| Section 6 (UI/UX) | 26-Dashboard, 42-i18n System, Tauri IPC | 1, 4, UI Enhancement | Complete/Complete/Complete |
| 6.4 (Event Logging) | 06-Logging System | Phase 2 | Complete |
| UI Enhancement (i18n) | 42-i18n System | UI Enhancement | Complete |

### By Iteration
| Iteration | Modules | Status |
|-----------|---------|--------|
| 1 (Setup) | 01-Core Data Models, Tauri IPC | COMPLETE |
| 2 (Critical Fix) | 05-Single-Pool Test Runner | COMPLETE |
| Phase 2 (Logging) | 06-Event Logging & Russian Mining Jargon | COMPLETE |
| 3 (Stratum V1 + Metrics) | 10-Stratum V1 Client, 20-Metrics Collection, 25-Server Assessment | COMPLETE |
| 4 (Dashboard) | 26-Real-time Dashboard | COMPLETE |
| 5 (Auto-Reconnect) | 21-Auto-Reconnect Logic | COMPLETE |
| 6 (Reports) | 30-Report Generation | COMPLETE |
| 7 (Stratum V2) | 11-Stratum V2 Client | COMPLETE |
| 8 (Multi-Pool) | 40-Multi-Pool Testing | COMPLETE |
| Phase 3 (TCP Fallback) | 20-Metrics Collection (updated), 43-TCP Ping Fallback, Cross-Platform Architecture | COMPLETE |
| Phase 4 (Capabilities) | 41-Capabilities Detection & Server-Side Messages | COMPLETE |
| UI Enhancement (i18n) | 42-i18n System | COMPLETE |

---

## Code File Structure

```
src-tauri/src/
├── main.rs                 # Tauri entry point, IPC command definitions
├── lib.rs                  # Library root exports
│
├── models/                 # Iteration 1, 3, 5 (Modules 01, 25, 21)
│   ├── mod.rs             # Module exports & error types
│   ├── config.rs          # ConnectionConfig, ProtocolVersion
│   ├── session.rs         # TestSession, SessionStatus, CurrentMetrics (with Iter 5 reconnect fields)
│   ├── measurement.rs     # LatencyMeasurement
│   ├── event.rs           # ConnectionEvent, EventType, DisconnectType, DisconnectStats, DisconnectEvent
│   ├── rating.rs          # Rating enum with threshold functions
│   ├── server.rs          # ServerAssessment, ProtocolCapabilities, StratumV1Capabilities, StratumV2Capabilities
│   ├── report.rs          # TestReport, ExportFormat
│   └── tests.rs           # Comprehensive unit tests (includes 64 server assessment tests, disconnect event tests)
│
├── runner/              # Iteration 2 (Module 05 - COMPLETE)
│   ├── mod.rs          # run_single_test() - Task spawning and measurement loop
│   ├── task.rs         # classify_disconnect() - Disconnection classification
│   └── tests.rs        # 25 unit tests for runner module
│
├── logging/             # Phase 2 (Module 06 - COMPLETE)
│   ├── mod.rs          # Module exports (format_event, format_milestone, emit_log)
│   ├── file_logger.rs  # Daily log rotation to %APPDATA%/StratumTester/logs/
│   ├── ui_logger.rs    # Tauri event emission (LogEvent struct)
│   ├── jargon.rs       # Russian mining jargon formatter (11 events, 4 disconnect types)
│   └── tests in each file
│
├── stratum/               # Iterations 3, 5 & 7 (Modules 10, 21, 11)
│   ├── mod.rs            # StratumClient trait, factory function, create_client()
│   ├── v1.rs             # StratumV1Client implementation (Modules 10, 21)
│   │   ├── connect() - TCP + JSON-RPC handshake (Module 10)
│   │   ├── disconnect() - Graceful cleanup (Module 10)
│   │   ├── authorize() - mining.authorize request (Module 10)
│   │   ├── measure_latency() - Timed request/response cycle (Module 10)
│   │   ├── is_connected() - Status check (Module 10)
│   │   ├── send_request() - Internal JSON-RPC implementation (Module 10)
│   │   ├── receive_notify() - Async notification handler (Module 10)
│   │   ├── auto_reconnect() - Exponential backoff loop (Module 21)
│   │   ├── get_reconnect_delay() - Backoff calculation (Module 21)
│   │   ├── handle_client_reconnect() - Pool reconnect detection (Module 21)
│   │   └── stop_reconnect() - Cancel reconnection (Module 21)
│   └── v2.rs             # StratumV2Client implementation (Module 11 - PENDING)
│
├── metrics/              # Iteration 3 (Module 20 - COMPLETE)
│   ├── mod.rs            # ping_host (placeholder), calculate_jitter, calculate_packet_loss
│   ├── icmp.rs           # IcmpPinger struct (surge-ping ICMP)
│   │   ├── new() - Create with target address
│   │   ├── ping() - Measure round-trip time
│   │   └── is_icmp_available() - Availability check
│   ├── collector.rs       # MetricsCollector orchestration
│   │   ├── new() - Create empty collector
│   │   ├── init() - Setup ICMP and Stratum clients
│   │   ├── collect_measurement() - Single measurement
│   │   ├── collect_for_duration() - Interval collection
│   │   ├── icmp_stats() - Aggregated statistics
│   │   └── stratum_stats() - Response time statistics
│   ├── tracker.rs        # LatencyTracker statistics
│   │   ├── new() - Create tracker
│   │   ├── add_measurement() - Record value
│   │   ├── min() - Minimum
│   │   ├── max() - Maximum
│   │   ├── avg() - Average
│   │   └── jitter() - Standard deviation
│   └── tests.rs          # 38 unit tests for metrics
│
├── report/              # Iteration 6 (Module 30)
│   ├── mod.rs          # export function
│   ├── html.rs         # HTML export
│   └── pdf.rs          # PDF export
│
└── multi/              # Iteration 8 (Module 40)
    ├── mod.rs          # Module overview, re-exports
    ├── manager.rs      # MultiTestManager orchestration
    ├── pinger.rs       # SharedIcmpPinger with multiplexing
    ├── batcher.rs      # UiBatcher update aggregation
    ├── memory.rs       # MemoryManager downsampling
    └── tests           # Unit tests for each component

src/                    # Frontend (WebView)
├── i18n/               # UI Enhancement (Module 42 - i18n System)
│   ├── i18n.js         # I18nManager singleton class (220 lines)
│   ├── en.js           # English translations (210 lines)
│   └── ru.js           # Russian translations (210 lines)
│
├── scripts/            # Frontend JavaScript modules
│   ├── main.js         # Main application logic, language switcher (409 lines)
│   ├── multi.js        # Multi-pool testing UI (Module 40)
│   ├── chart.js        # LatencyChart class (Module 26, 254 lines)
│   └── logger.js       # EventLogger class (Module 06)
│
├── styles/             # CSS stylesheets
│   ├── main.css        # Main application styles
│   └── multi.css       # Multi-pool testing styles
│
├── fonts/              # Local fonts (cyberpunk typography)
│   ├── fonts.css       # Font declarations
│   └── fontawesome/    # Font Awesome 6.5.1 (local, CSP-safe)
│
└── index.html          # Main HTML structure with data-i18n attributes
```

---

## Getting Started

**For Understanding Architecture:**
1. Start with [CLAUDE.md](../CLAUDE.md) for project overview
2. Read [docs/PRD.md](../PRD.md) for complete requirements
3. Review [Core Data Models](modules/01-core-data-models.md) for domain concepts
4. Study [Tauri IPC Interface](architecture/tauri-ipc-interface.md) for communication layer

**For Implementing New Iteration:**
1. Check PRD section(s) for requirements
2. Review related module docs
3. Check TESTING-GUIDE.md for test patterns
4. Follow WORKFLOW.md for 9-stage implementation

**For Modifying Existing Code:**
1. Find module in this index
2. Read module documentation
3. Check cross-references to related modules
4. Update TESTING-GUIDE.md if behavior changes

---

## Testing & Quality

- **TESTING-GUIDE.md** - Unit test results and coverage metrics (created during Iteration 1, maintained throughout)
- **Code Review** - Use code-reviewer agent for quality checks
- **Test Generation** - Use test-builder agent for test creation

---

## Development Workflow

Follow the 9-stage workflow in [docs/WORKFLOW.md](../WORKFLOW.md):

1. **Planning** - Read PRD, create TodoWrite
2. **Implementation** - Write code per specification
3. **Test Generation** - test-builder agent creates tests
4. **Documentation** - doc-writer agent creates/updates docs
5. **Code Review** - code-reviewer agent validates
6. **Fix Cycle** - Address issues
7. **Fixes Report** - Document what was fixed
8. **Validation** - Run tests, clippy, manual testing
9. **Commit** - Submit structured git commit

---

## Document Conventions

### Code Examples
- Rust examples use `///` doc comments where shown
- JavaScript examples show typical React/Svelte patterns
- SQL examples (if needed) follow standard conventions

### Cross-References
- Module links use relative paths: `[Name](../modules/XX-name.md)`
- PRD section references: `Section X.Y`
- File paths shown as absolute: `src-tauri/src/module/file.rs`

### Status Badges
- **COMPLETE** - Implemented and documented
- **PENDING** - Scheduled for future iteration
- **DEPRECATED** - No longer used

---

## Contact & Support

For questions about documentation:
- Review CLAUDE.md for architecture context
- Check related module docs for patterns
- Consult PRD.md for requirement clarification

For bugs or missing documentation:
- Create issue with module name and section
- Include PRD reference if applicable

---

**Last Updated:** Phase 3 - TCP Ping Fallback Documentation
**Modules Updated in This Session:**
- Module 43: TCP Ping Fallback (tcp_ping async function, 5s timeout, cross-platform, 17 unit tests, integration with MultiTestManager) - Phase 3
**Modules Previously Created:**
- Module 42: i18n System (I18nManager class, Russian and English translations, declarative HTML translation, localStorage persistence, language switcher UI) - UI Enhancement
- Module 41: Capabilities Detection & Server-Side Messages (Active testing: mining.suggest_target, client.get_version, mining.suggest_difficulty, mining.extranonce.subscribe; Passive detection: mining.notify, client.reconnect, client.show_message; Server-side handling: client.get_version response; Enhanced disconnect classification with PoolRequestedReconnect priority) - Phase 4
- Module 40: Multi-Pool Testing (MultiTestManager, SharedIcmpPinger, UiBatcher, MemoryManager) - Iteration 8
- Module 30: Report Generation (348 HTML + 350 PDF lines, 8 base64 tests) - Iteration 6
- Module 26: Real-time Dashboard (254 chart + 409 integration lines) - Iteration 4
- Module 25: Server Assessment (capability detection, processing time calculation) - Iteration 3
- Module 21: Auto-Reconnect Logic (exponential backoff, disconnection classification, duration tracking) - Iteration 5
- Module 20: Metrics Collection (ICMP + Stratum dual measurement, TCP fallback) - Iteration 3 + Phase 3
- Module 11: Stratum V2 Client (binary protocol, Noise framework stub, channel management) - Iteration 7
- Module 10: Stratum V1 Client (TCP, JSON-RPC, subscribe/authorize) - Iteration 3
- Module 06: Event Logging & Russian Mining Jargon (195 code lines, 61 unit + 23 integration tests) - Phase 2
- Module 05: Single-Pool Test Runner (337 run_single_test + 112 classify_disconnect lines, 25 tests) - Iteration 2
- Module 01: Core Data Models (all structs and enums) - Iteration 1
- Architecture: Cross-Platform Support (ICMP vs TCP comparison, platform behavior, user guides) - Phase 3
- Architecture: Tauri IPC Interface (5 commands, AppState management, concurrency model) - Iteration 1
**Next Review:** Phase 5 (Advanced Features - Additional UI Enhancements, Report Improvements)
