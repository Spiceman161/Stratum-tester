# Server Assessment

**File:** `src-tauri/src/models/server.rs`
**Purpose:** Evaluate pool server performance and capabilities separately from network quality.
**Dependencies:**
- `models::rating` - Rating enumeration and threshold functions
- `models::config` - ProtocolVersion enum
- `serde` - Serialization/deserialization

---

## Overview

Server Assessment isolates pool server performance from network quality by calculating server processing time and detecting protocol capabilities. This helps miners understand whether connection issues originate from their local network or the pool's infrastructure.

The module is integrated into TestSession for dynamic capability detection and TestReport for final assessment generation. It implements three key responsibilities:

1. **Server Processing Time Calculation** - Derives server latency by subtracting network RTT from Stratum response time
2. **Protocol Capability Detection** - Identifies supported Stratum V1 extensions and Stratum V2 sub-protocols
3. **Server Software Identification** - Captures detected pool server software name and version

### Architecture Context

Within the system, Server Assessment serves as a bridge between metrics collection and reporting:

```
Metrics Collection (ICMP + Stratum)
            ↓
Server Assessment (Processing Time + Capabilities)
            ↓
TestReport (Overall Rating Including Server Performance)
```

This enables the overall score calculation to weight server performance appropriately, helping users distinguish between network issues and server limitations.

---

## Key Components

### Structure: `ServerAssessment`

**Purpose:** Encapsulates server performance metrics and capability information for a mining pool.

**Fields:**

- `server_processing_min_ms: f64` - Minimum server processing time in milliseconds
- `server_processing_avg_ms: f64` - Average server processing time (primary metric)
- `server_processing_max_ms: f64` - Maximum server processing time observed
- `server_processing_jitter_ms: f64` - Standard deviation of server processing time
- `server_processing_rating: Rating` - Quality rating (Excellent/Good/Acceptable/Poor)
- `protocol_version: ProtocolVersion` - V1 or V2 protocol used
- `server_software: Option<String>` - Detected pool software (e.g., "ckpool/1.0")
- `capabilities: ProtocolCapabilities` - Supported extensions and features

**Example Usage:**

```rust
use crate::models::{ServerAssessment, ProtocolCapabilities, StratumV1Capabilities, ProtocolVersion};

// Create assessment from measurements
let capabilities = ProtocolCapabilities::V1(StratumV1Capabilities::default());
let icmp_measurements = vec![45.0, 46.0, 44.0, 45.5];
let stratum_measurements = vec![78.0, 81.0, 76.0, 79.5];

let assessment = ServerAssessment::from_measurements(
    ProtocolVersion::StratumV1,
    &icmp_measurements,
    &stratum_measurements,
    capabilities,
    Some("ckpool/1.0".to_string()),
);

assert_eq!(assessment.server_processing_rating, Rating::Excellent);
println!("Average server processing: {}ms", assessment.server_processing_avg_ms);
```

**Related Modules:**
- [Core Data Models](01-core-data-models.md) - Rating enum and thresholds
- [Metrics Collection](20-metrics.md) - Provides ICMP and Stratum latency measurements

---

### Method: `ServerAssessment::from_measurements()`

**Purpose:** Factory method that calculates server processing time and rating from paired ICMP and Stratum measurements.

**Arguments:**
- `protocol_version: ProtocolVersion` - Which Stratum protocol version is in use
- `icmp_measurements: &[f64]` - ICMP round-trip times in milliseconds
- `stratum_measurements: &[f64]` - Stratum response times in milliseconds
- `capabilities: ProtocolCapabilities` - Protocol capabilities detected
- `server_software: Option<String>` - Optional detected server software

**Returns:** `ServerAssessment` - Fully populated assessment with calculated statistics

**Calculation Details:**

The method implements the server processing time formula defined in PRD Section 3.7:

```
Server Processing Time = Stratum Response Time - ICMP RTT
```

For each paired measurement:
1. Check that both ICMP and Stratum values exist and are positive
2. Verify Stratum time >= ICMP time (Stratum includes network roundtrip)
3. Calculate: `processing_time = stratum - icmp`
4. Accumulate valid measurements
5. Calculate statistics: min, max, average, jitter (standard deviation)
6. Assign rating based on average processing time

**Example:**

```rust
let icmp = vec![45.0, 46.0, 44.0];      // Network latency
let stratum = vec![78.0, 81.0, 76.0];   // Full request-response time

let assessment = ServerAssessment::from_measurements(
    ProtocolVersion::StratumV1,
    &icmp,
    &stratum,
    capabilities,
    Some("ckpool/1.0".to_string()),
);

// Processing times: [33.0, 35.0, 32.0]
assert_eq!(assessment.server_processing_min_ms, 32.0);
assert_eq!(assessment.server_processing_max_ms, 35.0);
assert!(assessment.server_processing_avg_ms > 33.0);
assert_eq!(assessment.server_processing_rating, Rating::Excellent); // < 20ms threshold
```

**Error Handling:**
- Empty measurement vectors result in zero statistics (0.0 values)
- Invalid measurements (stratum < icmp) are filtered out
- If all measurements are invalid, returns min/avg/max/jitter as 0.0

**Rating Assignment:**

Based on average server processing time (PRD Section 3.7):

| Average Time | Rating | Interpretation |
|---|---|---|
| < 20ms | Excellent | Fast, low-load server |
| 20-50ms | Good | Normal operation |
| 50-100ms | Acceptable | Server under load |
| > 100ms | Poor | Overloaded server or issues |

---

### Enum: `ProtocolCapabilities`

**Purpose:** Tagged enum dispatching to either V1 or V2 capability structures based on protocol version.

**Variants:**

```rust
pub enum ProtocolCapabilities {
    V1(StratumV1Capabilities),   // Stratum V1 extensions and core methods
    V2(StratumV2Capabilities),   // Stratum V2 sub-protocols and features
}
```

**Usage:**

```rust
use crate::models::ProtocolCapabilities;

// For Stratum V1
let caps_v1 = ProtocolCapabilities::V1(StratumV1Capabilities::default());

// For Stratum V2
let caps_v2 = ProtocolCapabilities::V2(StratumV2Capabilities::default());

// Pattern matching
match caps {
    ProtocolCapabilities::V1(v1_caps) => {
        println!("Supports vardiff: {}", v1_caps.mining_set_difficulty);
    }
    ProtocolCapabilities::V2(v2_caps) => {
        println!("Header-only mining: {}", v2_caps.header_only_mining);
    }
}
```

**Serialization:** Uses `serde` with tag field "protocol" to distinguish variants in JSON output.

---

### Structure: `StratumV1Capabilities`

**Purpose:** Tracks support for Stratum V1 protocol methods and extensions.

**Fields (Core - Always True):**

- `mining_subscribe: bool` - Basic pool connection method (always supported)
- `mining_authorize: bool` - Worker authentication (always supported)
- `mining_notify: bool` - Server-to-client job distribution (always supported)

**Fields (Extensions - Detected During Session):**

- `mining_set_difficulty: bool` - Variable difficulty (vardiff) support
- `mining_set_extranonce: bool` - Extranonce change without reconnection
- `mining_suggest_difficulty: bool` - Client can suggest preferred difficulty
- `mining_suggest_target: bool` - Client can suggest target difficulty
- `client_reconnect: bool` - Graceful reconnection initiated by pool
- `client_get_version: bool` - Server responds to version requests
- `client_show_message: bool` - Server sends informational messages

**Default Implementation:**

```rust
impl Default for StratumV1Capabilities {
    fn default() -> Self {
        Self {
            mining_subscribe: true,      // Core method
            mining_authorize: true,      // Core method
            mining_notify: true,         // Core method

            mining_set_difficulty: false, // Extensions detected during session
            mining_set_extranonce: false,
            mining_suggest_difficulty: false,
            mining_suggest_target: false,
            client_reconnect: false,
            client_get_version: false,
            client_show_message: false,
        }
    }
}
```

**Example Usage:**

```rust
use crate::models::StratumV1Capabilities;

let mut caps = StratumV1Capabilities::default();

// Observe server message and update capability
caps.observe_message("mining.set_difficulty");
assert!(caps.mining_set_difficulty);

// Get list of supported extensions
let supported = caps.supported_extensions();
// Returns: ["mining.set_difficulty"]
```

---

### Method: `StratumV1Capabilities::observe_message()`

**Purpose:** Updates capability detection based on observed Stratum V1 server messages.

**Arguments:**
- `method: &str` - The method name from observed server message

**Behavior:**

Called when the TestSession observes a Stratum message from the pool during normal operation. Updates the corresponding capability flag if recognized:

| Method Observed | Capability Updated |
|---|---|
| `mining.set_difficulty` | `mining_set_difficulty = true` |
| `mining.set_extranonce` | `mining_set_extranonce = true` |
| `client.reconnect` | `client_reconnect = true` |
| `client.get_version` | `client_get_version = true` |
| `client.show_message` | `client_show_message = true` |
| (unknown) | No change |

**Example:**

```rust
let mut caps = StratumV1Capabilities::default();
assert!(!caps.mining_set_difficulty);

// Simulate receiving mining.set_difficulty from server
caps.observe_message("mining.set_difficulty");
assert!(caps.mining_set_difficulty);

// Unknown messages are ignored
caps.observe_message("mining.unknown_extension");
// mining_set_difficulty remains true
```

**Integration with TestSession:**

```rust
// In TestSession.observe_stratum_message()
pub fn observe_stratum_message(&mut self, method: &str) {
    if let ProtocolCapabilities::V1(ref mut caps) = self.capabilities {
        caps.observe_message(method);
    }
}
```

---

### Method: `StratumV1Capabilities::supported_extensions()`

**Purpose:** Generates a list of detected supported extension method names.

**Arguments:** None

**Returns:** `Vec<&'static str>` - List of extension method names that were observed

**Example:**

```rust
let mut caps = StratumV1Capabilities::default();
caps.mining_set_difficulty = true;
caps.mining_set_extranonce = true;
caps.client_reconnect = true;

let extensions = caps.supported_extensions();
assert_eq!(extensions.len(), 3);
assert!(extensions.contains(&"mining.set_difficulty"));
assert!(extensions.contains(&"mining.set_extranonce"));
assert!(extensions.contains(&"client.reconnect"));
```

**Usage in Reports:**

This method is used when generating HTML/PDF reports to display detected capabilities to the user.

---

### Structure: `StratumV2Capabilities`

**Purpose:** Tracks support for Stratum V2 protocol sub-protocols and features.

**Fields (Sub-protocols):**

- `mining_protocol: bool` - Basic mining protocol (always true for valid V2 connection)
- `job_declaration_protocol: bool` - Server supports custom block template submission
- `template_distribution_protocol: bool` - Direct access to block templates

**Fields (Features):**

- `noise_version: String` - Noise protocol version used for encryption (e.g., "Noise_NX_25519_ChaChaPoly_BLAKE2s")
- `header_only_mining: bool` - Server supports header-only mining (reduced bandwidth)

**Default Implementation:**

```rust
impl Default for StratumV2Capabilities {
    fn default() -> Self {
        Self {
            mining_protocol: true,  // Always supported
            job_declaration_protocol: false,
            template_distribution_protocol: false,
            noise_version: String::from("Noise_NX_25519_ChaChaPoly_BLAKE2s"),
            header_only_mining: false,
        }
    }
}
```

**Example Usage:**

```rust
use crate::models::StratumV2Capabilities;

let v2_caps = StratumV2Capabilities::from_setup_connection(0x03);
assert!(v2_caps.mining_protocol);
assert!(v2_caps.job_declaration_protocol);  // Bit 0x01
assert!(v2_caps.template_distribution_protocol);  // Bit 0x02
```

---

### Method: `StratumV2Capabilities::from_setup_connection()`

**Purpose:** Parses Stratum V2 capability flags from the SetupConnection.Success message.

**Arguments:**
- `flags: u32` - Feature flag bitmask from SetupConnection.Success message

**Returns:** `StratumV2Capabilities` - Populated structure with parsed capabilities

**Flag Mapping (PRD Section 3.7):**

| Bit | Hex  | Capability | Field |
|---|---|---|---|
| 0 | 0x01 | Job Declaration Protocol | `job_declaration_protocol` |
| 1 | 0x02 | Template Distribution Protocol | `template_distribution_protocol` |
| 2 | 0x04 | Header-Only Mining | `header_only_mining` |

**Example:**

```rust
// SetupConnection.Success with flags = 0x05 (binary 0000_0101)
// Bit 0 set: job_declaration_protocol = true
// Bit 2 set: header_only_mining = true
let caps = StratumV2Capabilities::from_setup_connection(0x05);
assert!(caps.mining_protocol);
assert!(caps.job_declaration_protocol);
assert!(!caps.template_distribution_protocol);
assert!(caps.header_only_mining);
```

---

## Implementation Details

### Server Processing Time Calculation Algorithm

The calculation follows PRD Section 3.7 and involves these steps:

**Step 1: Measurement Pairing**
```
For i = 0 to min(icmp_len, stratum_len) - 1:
    pair = (icmp[i], stratum[i])
```

**Step 2: Validation**
```
Valid if:
    - icmp[i] > 0.0 (ICMP ping succeeded)
    - stratum[i] >= icmp[i] (Stratum includes network time)
```

**Step 3: Processing Time Extraction**
```
processing_time = stratum[i] - icmp[i]
```

**Step 4: Statistical Analysis**
```
min = minimum(processing_times)
max = maximum(processing_times)
avg = sum(processing_times) / count(processing_times)

variance = sum((processing_time - avg)^2) / count(processing_times)
jitter = sqrt(variance)  // Standard deviation
```

**Step 5: Rating Assignment**
```
rating = Rating::from_server_processing(avg)
// < 20ms → Excellent
// 20-50ms → Good
// 50-100ms → Acceptable
// > 100ms → Poor
```

### Jitter Calculation

Jitter represents server processing time variability (standard deviation):

```
High jitter (e.g., 25ms) → Inconsistent server performance
Low jitter (e.g., 2ms) → Stable, predictable server
```

A server with avg=40ms and jitter=15ms is more concerning than avg=60ms with jitter=2ms because unpredictability can cause share rejections.

### Capability Detection Flow

**Stratum V1 Detection:**

1. **Passive Observation** - Server-initiated messages detected during test
   - `mining.set_difficulty` → vardiff support
   - `client.reconnect` → graceful disconnect
   - `client.show_message` → pool messages

2. **Active Probing** (Future Implementation)
   - Send `mining.suggest_difficulty` request, check response
   - Send `mining.extranonce.subscribe`, check response
   - Send `client.get_version`, check response

**Stratum V2 Detection:**

- Parsed from SetupConnection.Success message during protocol handshake
- Feature flags indicate supported sub-protocols

---

## Integration with TestSession

### Capability Observation

```rust
// In TestSession
pub fn observe_stratum_message(&mut self, method: &str) {
    if let ProtocolCapabilities::V1(ref mut caps) = self.capabilities {
        caps.observe_message(method);
    }
}
```

**Called When:**
- Stratum V1 message received from pool
- Method name extracted from JSON "method" field
- Allows dynamic capability detection during test execution

### Server Software Detection

```rust
// In TestSession
pub fn set_server_software(&mut self, software: String) {
    self.server_software = Some(software);
}
```

**Example Values:**
- "ckpool/1.0"
- "mining-proxy/1.0"
- "Stratum Server V2"

---

## Integration with TestReport

### Assessment Generation

```rust
// In TestSession::generate_report()
fn generate_server_assessment(&self) -> Option<ServerAssessment> {
    let icmp_values: Vec<f64> = self.measurements
        .iter()
        .filter_map(|m| m.icmp_ping_ms)
        .collect();

    let stratum_values: Vec<f64> = self.measurements
        .iter()
        .filter_map(|m| m.stratum_latency_ms)
        .collect();

    if icmp_values.is_empty() || stratum_values.is_empty() {
        return None;  // Insufficient data
    }

    Some(ServerAssessment::from_measurements(
        self.config.protocol,
        &icmp_values,
        &stratum_values,
        self.capabilities.clone(),
        self.server_software.clone(),
    ))
}
```

### Overall Score Calculation

When server assessment is available, the overall rating weights server performance:

```
With Server Assessment (PRD Section 5.1):
  Score = (Network 30% + Stability 25% + Server 20% +
           Packet Loss 15% + Jitter 10%)

Without Server Assessment:
  Score = (Network 40% + Stability 30% + Packet Loss 20% + Jitter 10%)
```

The server rating contributes 20% to the overall score, helping users understand the server's role in quality issues.

---

## PRD Reference

- **Section 3.7** - Pool Server Assessment requirements
  - Server processing time calculation formula
  - Threshold values for rating assignment
  - Protocol capability detection methods
  - Server software detection

- **Section 5.1** - Data model specifications
  - ServerAssessment structure fields
  - Integration with TestReport
  - Overall score weighting with server assessment

- **Section 3.2** - Related rating thresholds for context

---

## Testing

Comprehensive test coverage in `src-tauri/src/models/tests.rs`:

**Server Assessment Tests (lines 1205-1480):**

- `test_server_assessment_excellent_rating` - Min/avg/max calculation with <20ms result
- `test_server_assessment_good_rating` - 20-50ms range
- `test_server_assessment_acceptable_rating` - 50-100ms range
- `test_server_assessment_poor_rating` - >100ms range
- `test_server_assessment_jitter_calculation` - Standard deviation accuracy
- `test_server_assessment_empty_measurements` - Handles missing data
- `test_server_assessment_single_measurement` - Single pair processing
- `test_server_assessment_filtered_measurements` - Filters invalid pairs
- `test_server_assessment_protocol_version` - Preserves protocol info
- `test_server_assessment_server_software` - Captures software name
- `test_server_assessment_capabilities_v1` - V1 capabilities preserved
- `test_server_assessment_capabilities_v2` - V2 capabilities preserved

**StratumV1Capabilities Tests (lines 1567-1645):**

- `test_stratumv1_capabilities_defaults` - Default core methods true
- `test_stratumv1_observe_all_extensions` - All 7 extensions observable
- `test_stratumv1_supported_extensions_list` - Correct filtering and listing
- `test_stratumv1_observe_unknown_method` - Unknown methods ignored

**StratumV2Capabilities Tests (lines 1647-1655):**

- `test_stratumv2_capabilities_defaults` - Mining protocol always true
- `test_stratumv2_from_setup_connection` - Flag parsing accuracy

**Test Patterns:**

```rust
#[test]
fn test_server_assessment_excellent_rating() {
    let icmp = vec![45.0, 46.0, 44.0];
    let stratum = vec![62.0, 63.0, 61.0];  // ~17ms processing
    let capabilities = ProtocolCapabilities::V1(StratumV1Capabilities::default());

    let assessment = ServerAssessment::from_measurements(
        ProtocolVersion::StratumV1,
        &icmp,
        &stratum,
        capabilities,
        None,
    );

    assert_eq!(assessment.server_processing_rating, Rating::Excellent);
    assert!(assessment.server_processing_avg_ms < 20.0);
}
```

**Key Test Scenarios:**

- Edge cases: empty arrays, single measurements, all identical values
- Filter validation: stratum < icmp (invalid) excluded from calculation
- Statistical accuracy: min/max/avg/jitter precision
- Rating assignment: boundary values at 20ms, 50ms, 100ms
- Capability updates: observe_message correctly toggles flags
- Serialization: structures serialize/deserialize correctly

---

## Report Generation

### HTML Report Integration

The `src-tauri/src/report/html.rs` generates a dedicated server assessment section:

```html
<div class="server-assessment-section">
    <h3>Server Assessment</h3>

    <div class="metrics-grid">
        <div class="metric excellent">
            <span class="metric-label">Processing Time</span>
            <span class="metric-value">33ms</span>
            <span class="metric-rating">Excellent</span>
        </div>

        <div class="metric">
            <span class="metric-label">Jitter</span>
            <span class="metric-value">4.2ms</span>
        </div>
    </div>

    <div class="capabilities-section">
        <h4>Stratum V1 Extensions</h4>
        <ul>
            <li>mining.set_difficulty ✓</li>
            <li>mining.set_extranonce ✗</li>
            <!-- ... -->
        </ul>
    </div>

    <div class="server-info">
        <span class="label">Server Software:</span>
        <span class="value">ckpool/1.0</span>
    </div>
</div>
```

### Color Coding

CSS classes applied based on rating:

- `.rating-excellent` - Green (#22c55e)
- `.rating-good` - Yellow-green (#84cc16)
- `.rating-acceptable` - Yellow (#eab308)
- `.rating-poor` - Red (#ef4444)

---

## Configuration

No configuration needed for Server Assessment. Calculation thresholds are hardcoded per PRD Section 3.7:

```rust
// From rating.rs
pub fn from_server_processing(processing_ms: f64) -> Self {
    if processing_ms < 20.0 {
        Rating::Excellent
    } else if processing_ms < 50.0 {
        Rating::Good
    } else if processing_ms < 100.0 {
        Rating::Acceptable
    } else {
        Rating::Poor
    }
}
```

---

## Common Patterns

### Creating a Complete Assessment

```rust
use crate::models::{
    ServerAssessment, ProtocolCapabilities, StratumV1Capabilities,
    ProtocolVersion,
};

// Collect measurements from test session
let icmp_values = vec![45.0, 46.0, 44.0, 45.5, 46.5];
let stratum_values = vec![78.0, 81.0, 76.0, 79.5, 80.0];

// Set up capabilities
let mut capabilities = StratumV1Capabilities::default();
capabilities.mining_set_difficulty = true;
capabilities.client_reconnect = true;

let assessment = ServerAssessment::from_measurements(
    ProtocolVersion::StratumV1,
    &icmp_values,
    &stratum_values,
    ProtocolCapabilities::V1(capabilities),
    Some("ckpool/0.9.6".to_string()),
);

// Use in report
println!("Server Rating: {}", assessment.server_processing_rating);
println!("Avg Processing: {}ms", assessment.server_processing_avg_ms);
```

### Observing Capabilities During Session

```rust
use crate::models::TestSession;

let mut session = TestSession::new(config);

// As messages arrive
session.observe_stratum_message("mining.set_difficulty");
session.observe_stratum_message("client.reconnect");

// Later, when generating report
if let Some(assessment) = session.generate_server_assessment() {
    println!("Detected capabilities: {:?}", assessment.capabilities);
}
```

### Handling Missing Data

```rust
// When insufficient measurements
let assessment = ServerAssessment::from_measurements(
    ProtocolVersion::StratumV1,
    &[], // No ICMP data
    &stratum_values,
    capabilities,
    None,
);

// Returns assessment with 0.0 statistics
assert_eq!(assessment.server_processing_avg_ms, 0.0);

// In TestReport generation
let report = session.generate_report()?;
if let Some(assessment) = &report.server_assessment {
    // Use assessment
} else {
    // No server assessment (insufficient data)
}
```

---

## Related Modules

- **[Core Data Models](01-core-data-models.md)** - Rating enum and threshold functions
- **[Metrics Collection](20-metrics.md)** - Provides ICMP and Stratum latency measurements (Iteration 3)
- **[Report Generation](30-report.md)** - Integrates server assessment into HTML/PDF reports (Iteration 6)
- **[Disconnection & Reconnection](21-disconnection.md)** - Tracks stability metrics (Iteration 4)

---

## References

- **PRD Section 3.7** - Pool Server Assessment complete specification
- **PRD Section 3.2** - Rating thresholds and threshold table
- **CLAUDE.md** - Project architecture and Stratum protocol overview
- **Stratum V1 Specification** - JSON-RPC protocol format
- **Stratum V2 Specification** - Binary protocol with Noise encryption
