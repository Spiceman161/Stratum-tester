# Module Stubs Overview

**Purpose:** Documentation of the three module stubs created in Iteration 1 to guide implementation in future iterations.

## Overview

Iteration 1 established three module stubs that define the interfaces but leave implementation for later iterations:

1. **`stratum/`** - Stratum protocol client implementations (Iterations 2 & 7)
2. **`metrics/`** - Latency measurement and collection (Iteration 3)
3. **`report/`** - Report generation and export (Iteration 6)

Each stub includes:
- Module interface/trait definitions
- Factory functions for creating clients
- Helper utilities
- Detailed TODO comments indicating implementation scope

---

## Module: `stratum/` (Iterations 2 & 7)

**Location:** `src-tauri/src/stratum/`
**Purpose:** Implement Stratum V1 (JSON-RPC) and V2 (binary + Noise) protocol clients
**PRD Section:** 3.1 (Stratum Client Emulation)

### Current Stub Contents

**File: `stratum/mod.rs`**
```rust
pub trait StratumClient: Send + Sync {
    async fn connect(&mut self) -> Result<(), String>;
    async fn disconnect(&mut self) -> Result<(), String>;
    async fn authorize(&mut self, worker: &str, password: &str) -> Result<bool, String>;
    async fn measure_latency(&mut self) -> Result<f64, String>;
    fn is_connected(&self) -> bool;
}

pub fn create_client(config: ConnectionConfig) -> Box<dyn StratumClient> {
    match config.protocol {
        ProtocolVersion::StratumV1 => Box::new(v1::StratumV1Client::new(config)),
        ProtocolVersion::StratumV2 => Box::new(v2::StratumV2Client::new(config)),
    }
}
```

### Implementation Plan

#### Iteration 2: Stratum V1 Client
**File:** `stratum/v1.rs`

**Implement:**
```rust
pub struct StratumV1Client {
    config: ConnectionConfig,
    stream: Option<TcpStream>,
    message_id: u32,
    subscription_id: Option<String>,
    extra_nonce1: Option<String>,
    extra_nonce2_size: usize,
    difficulty: f64,
    last_request_time: Option<Instant>,
}
```

**Methods to Implement:**
1. `new(config: ConnectionConfig) -> Self` - Create client
2. `connect(&mut self) -> Result<(), String>` - TCP connect + mining.subscribe
3. `authorize(&mut self, worker, password) -> Result<bool, String>` - mining.authorize
4. `measure_latency(&mut self) -> Result<f64, String>` - Send ping, measure response time
5. `disconnect(&mut self) -> Result<(), String>` - Close TCP connection
6. `is_connected(&self) -> bool` - Check if connected
7. `handle_mining_notify(&mut self, params: Vec<String>)` - Process job updates
8. `handle_client_reconnect(&mut self, params: Vec<String>)` - Handle pool reconnect message

**Key Features:**
- JSON-RPC message encoding/decoding
- Automatic reconnection on disconnect
- Job tracking (update `TestSession::last_job_id`)
- Difficulty tracking
- mining.notify parsing
- client.reconnect handling

**Testing:** 70% coverage target (unit tests for message parsing)

#### Iteration 7: Stratum V2 Client
**File:** `stratum/v2.rs`

**Implement:**
```rust
pub struct StratumV2Client {
    config: ConnectionConfig,
    stream: Option<TcpStream>,
    // Noise protocol state
    noise: Option<NoiseState>,
    // Message state
    sequence: u32,
    job_token: Option<Vec<u8>>,
}
```

**Methods to Implement:**
1. `new(config: ConnectionConfig) -> Self`
2. `connect(&mut self) -> Result<(), String>` - TCP + Noise handshake + Setup Connection
3. `authorize(&mut self, worker, password) -> Result<bool, String>` - OpenStandardMiningChannel
4. `measure_latency(&mut self) -> Result<f64, String>` - Send mining.subscribe equivalent
5. `disconnect(&mut self) -> Result<(), String>` - Close connection
6. `is_connected(&self) -> bool`

**Key Features:**
- Binary frame parsing
- Noise Protocol encryption/decryption
- Server capability detection
- Job message handling
- Standard mining channel

**Testing:** 90% critical path coverage (protocol parsing, encryption/decryption)

---

## Module: `metrics/` (Iteration 3)

**Location:** `src-tauri/src/metrics/`
**Purpose:** Collect ICMP ping and Stratum response measurements every second
**PRD Section:** 3.2 (Dual Latency Monitoring), 3.7 (Server Processing Time)

### Current Stub Contents

**File: `metrics/mod.rs`**
```rust
pub async fn ping_host(address: &str) -> Result<f64, String> {
    // TODO: Implement
    Ok(45.0)  // Placeholder
}

pub fn calculate_jitter(measurements: &[f64]) -> f64 {
    // Standard deviation calculation
}

pub fn calculate_packet_loss(total_sent: usize, total_received: usize) -> f64 {
    // Packet loss percentage
}
```

**File: `metrics/icmp.rs`** (Stub only)
```rust
pub struct IcmpPinger {
    // TODO: Implement ICMP pingging
}
```

**File: `metrics/tracker.rs`** (Stub only)
```rust
pub struct LatencyTracker {
    // TODO: Implement latency tracking
}
```

### Implementation Plan

#### ICMP Pinger (Iteration 3)
**File:** `metrics/icmp.rs`

**Implement:**
```rust
pub struct IcmpPinger {
    address: String,
    socket: Option<IcmpSocket>,
    sequence: u16,
}

impl IcmpPinger {
    pub async fn new(address: &str) -> Result<Self, String>;
    pub async fn ping(&mut self) -> Result<f64, String>;
    pub async fn close(&mut self) -> Result<(), String>;
}
```

**Features:**
- ICMP ECHO request/reply
- Fallback to TCP ping if ICMP blocked (port 80 SYN→SYN-ACK)
- Timeout handling (3 second default)
- Windows platform support (uses `icmp.dll` via FFI or `surge-ping` crate)

**Dependencies:**
- `surge-ping` crate - Cross-platform ICMP

#### Latency Tracker (Iteration 3)
**File:** `metrics/tracker.rs`

**Implement:**
```rust
pub struct LatencyTracker {
    session_id: Uuid,
    icmp_pinger: IcmpPinger,
    stratum_client: Box<dyn StratumClient>,
    measurement_interval: Duration,
}

impl LatencyTracker {
    pub async fn start(&mut self) -> Result<(), String>;
    pub async fn stop(&mut self) -> Result<(), String>;
    pub async fn take_measurement(&mut self) -> Result<LatencyMeasurement, String>;
}
```

**Features:**
- 1-second interval measurements
- Simultaneous ICMP + Stratum latency measurement
- Measurement collection loop
- Session update via IPC events

**Integration:**
- Called from main app loop during test execution
- Produces `LatencyMeasurement` every second
- Added to `TestSession::measurements`
- Sent to frontend via event listener

**Testing:** Unit tests for:
- ICMP ping success/failure
- TCP ping fallback
- Measurement interval timing
- Data aggregation

---

## Module: `report/` (Iteration 6)

**Location:** `src-tauri/src/report/`
**Purpose:** Generate and export test reports in HTML, PDF, and PNG formats
**PRD Section:** 3.5 (Report Generation)

### Current Stub Contents

**File: `report/mod.rs`**
```rust
pub fn export(
    report: TestReport,
    format: ExportFormat,
    path: &str,
) -> Result<(), String> {
    match format {
        ExportFormat::Html => html::export_html(&report, path),
        ExportFormat::Pdf => pdf::export_pdf(&report, path),
        ExportFormat::Png => Err("PNG export must be triggered from frontend".to_string()),
    }
}
```

**File: `report/html.rs`** (Stub only)
```rust
pub fn export_html(report: &TestReport, path: &str) -> Result<(), String> {
    // TODO: Generate HTML report
}
```

**File: `report/pdf.rs`** (Stub only)
```rust
pub fn export_pdf(report: &TestReport, path: &str) -> Result<(), String> {
    // TODO: Generate PDF report
}
```

### Implementation Plan

#### HTML Export (Iteration 6)
**File:** `report/html.rs`

**Implement:**
```rust
pub fn export_html(report: &TestReport, path: &str) -> Result<(), String> {
    let html = generate_html_report(report);
    std::fs::write(path, html)
        .map_err(|e| format!("Failed to write HTML: {}", e))?;
    Ok(())
}

fn generate_html_report(report: &TestReport) -> String {
    // Generate complete HTML page with:
    // - Test configuration
    // - Latency statistics (ICMP, Stratum, Server)
    // - Ratings with color coding
    // - Disconnection analysis
    // - SVG charts (or Chart.js)
}
```

**Features:**
- Self-contained HTML (all CSS/JS inline)
- Color-coded threshold indicators
- Chart generation (latency over time)
- Disconnect breakdown
- Print-friendly styling
- Responsive layout (mobile-friendly if needed)

**Color Coding (from ratings):**
- Excellent: #22c55e (green)
- Good: #84cc16 (lime)
- Acceptable: #eab308 (yellow)
- Poor: #ef4444 (red)

#### PDF Export (Iteration 6)
**File:** `report/pdf.rs`

**Implement:**
```rust
pub fn export_pdf(report: &TestReport, path: &str) -> Result<(), String> {
    let pdf_data = generate_pdf_report(report)?;
    std::fs::write(path, pdf_data)
        .map_err(|e| format!("Failed to write PDF: {}", e))?;
    Ok(())
}

fn generate_pdf_report(report: &TestReport) -> Result<Vec<u8>, String> {
    // Generate PDF using printpdf library
}
```

**Dependencies:**
- `printpdf` - PDF generation library

**Features:**
- Professional PDF layout
- Table of test statistics
- Header/footer with date/time
- Color-coded metrics
- Embed charts if needed

#### PNG Export (Iteration 6)
**File:** Frontend (src/)

PNG export is handled by frontend using html2canvas:

```javascript
import html2canvas from 'html2canvas';

export async function exportPng() {
    const reportElement = document.getElementById('report-view');
    const canvas = await html2canvas(reportElement);
    const link = document.createElement('a');
    link.href = canvas.toDataURL('image/png');
    link.download = `stratum-tester-report-${Date.now()}.png`;
    link.click();
}
```

**Testing:** Unit tests for:
- HTML generation correctness
- PDF generation without errors
- File writing permissions
- Special character handling in paths

---

## Integration Points

### How Modules Interact

```
Test Execution Flow:
┌──────────────────────────────────────────────────┐
│ main.rs: start_test()                            │
└──────────────┬───────────────────────────────────┘
               │
               ├─> TestSession::new(config)        [models/]
               │
               ├─> create_client(config)           [stratum/]
               │    └─> StratumV1Client or V2
               │
               ├─> Main Loop (every 1 second)
               │    ├─> LatencyTracker::take_measurement()  [metrics/]
               │    │    ├─> IcmpPinger::ping()
               │    │    └─> StratumClient::measure_latency()
               │    │
               │    ├─> session.add_measurement()  [models/]
               │    └─> Forward to frontend
               │
               └─> session.generate_report()       [models/]
                    └─> export(report, format)    [report/]
```

### Data Flow

1. **Configuration** (models/) → **Client Creation** (stratum/)
2. **Client** (stratum/) → **Latency Measurement** (metrics/)
3. **Measurements** (metrics/) → **Session Storage** (models/)
4. **Session Data** (models/) → **Report Generation** (models/ + report/)

---

## Testing Requirements

### Unit Tests (Iteration-Specific)

**Iteration 2 (Stratum V1):**
- JSON message encoding/decoding
- mining.subscribe request format
- mining.authorize request format
- mining.notify parsing
- client.reconnect handling
- Error responses

**Iteration 3 (Metrics):**
- ICMP ping success/failure
- TCP ping fallback on blocked ICMP
- Measurement interval accuracy
- Timeout handling
- Multiple concurrent measurements

**Iteration 6 (Reports):**
- HTML report structure
- PDF generation without errors
- File path handling
- Special characters in paths
- Large report data handling

### Integration Tests

- End-to-end test execution with real pool
- Metrics collection during test
- Report generation accuracy
- Export file creation and content validation

---

## Future Enhancements

### Potential Improvements (Post-MVP)

- **Metrics:** Database storage of historical tests
- **Reports:** Interactive HTML reports with zoom/pan
- **Stratum V2:** Full capability detection and feature negotiation
- **Export:** Custom report templates

---

## Documentation

- **Iteration 2:** Create `docs/modules/10-stratum-v1-client.md`
- **Iteration 3:** Create `docs/modules/20-metrics-collection.md`
- **Iteration 6:** Create `docs/modules/30-report-generation.md`
- **Iteration 7:** Create `docs/modules/11-stratum-v2-client.md`

Update `docs/API-INDEX.md` after each iteration.

---
