# Stratum V1 Client

**File:** `src-tauri/src/stratum/v1.rs`
**Purpose:** Full JSON-RPC over TCP implementation of Stratum V1 mining protocol
**Dependencies:**
- `tokio` - Async runtime and TCP operations
- `serde_json` - JSON serialization/deserialization
- `async-trait` - Async trait support
- `crate::models::{ConnectionConfig, ProtocolVersion}`
- `crate::stratum::{StratumClient}` trait

## Overview

The Stratum V1 Client (`StratumV1Client`) implements the complete Stratum V1 protocol as a JSON-RPC over TCP solution. It handles connection lifecycle, authentication, and latency measurement for mining pool compatibility testing. The implementation uses async/await with Tokio for non-blocking network I/O, enabling concurrent message handling and responsive latency measurements.

This module is critical to PRD Section 3.1 requirements, providing the protocol-level communication with mining pools. Unlike production mining clients, StratumTester's V1 implementation focuses on connection quality assessment rather than share submission, allowing clean disconnection and idle timeout classification as specified in PRD Section 3.6.

The client maintains a split read/write TCP connection using `Arc<Mutex<>>` for safe concurrent access within Tokio's async context, implements JSON-RPC request/response semantics with automatic ID generation, and provides latency measurement through timed request/response cycles.

## Key Components

### Struct: `StratumV1Client`

**Purpose:** Main Stratum V1 protocol implementation
**Fields:**
- `config: ConnectionConfig` - Pool address, port, worker, and authentication details
- `connection: Option<Arc<Mutex<Connection>>>` - Active TCP connection (wrapped for async-safe concurrency)
- `request_id: AtomicU64` - Auto-incrementing request ID counter for JSON-RPC

**Example:**
```rust
use crate::models::ConnectionConfig;
use crate::stratum::v1::StratumV1Client;

// Create a new V1 client
let config = ConnectionConfig {
    pool_address: "us1.stratum.slushpool.com".to_string(),
    port: 3333,
    worker: "user.worker".to_string(),
    password: "password".to_string(),
    protocol: ProtocolVersion::StratumV1,
};

let mut client = StratumV1Client::new(config);
```

### Struct: `Connection`

**Purpose:** Internal wrapper for split TCP stream
**Fields:**
- `reader: BufReader<OwnedReadHalf>` - Buffered line-based reader for incoming messages
- `writer: OwnedWriteHalf` - Direct writer for outgoing messages

**Note:** Not public; only used internally. The split allows concurrent read/write operations under a single mutex lock.

### Method: `async fn connect(&mut self) -> Result<(), String>`

**Purpose:** Establish TCP connection and perform mining.subscribe + mining.authorize handshake
**Steps:**
1. Resolve pool address to TCP connection
2. Split stream into read/write halves
3. Send `mining.subscribe` request with client identification
4. Receive subscription response
5. Send `mining.authorize` request with worker credentials
6. Verify authorization success
7. Store connection in `Option<Arc<Mutex<>>>`

**Error Handling:**
- `"Failed to connect to [address]"` - TCP connection refused/timeout
- `"Authorization failed"` - Pool rejected credentials or internal JSON-RPC error

**Example:**
```rust
let mut client = StratumV1Client::new(config);
match client.connect().await {
    Ok(()) => println!("Connected and authorized"),
    Err(e) => eprintln!("Connection failed: {}", e),
}
```

**Async Note:** Uses `TcpStream::connect().await` and non-blocking I/O. Must be called within Tokio runtime context.

**Related Modules:**
- [Core Data Models](../modules/01-core-data-models.md) - ConnectionConfig structure
- [Metrics Collection](../modules/20-metrics-collection.md) - Uses measure_latency() in measurement loops

### Method: `async fn disconnect(&mut self) -> Result<(), String>`

**Purpose:** Close connection and clean up resources
**Behavior:** Sets `connection` to `None` (drops Arc, which closes TCP stream)
**Returns:** Always `Ok(())` - disconnection is always safe

**Example:**
```rust
client.disconnect().await?;
// Connection resources freed, connection_active checks now return false
```

### Method: `async fn authorize(&mut self, worker: &str, password: &str) -> Result<bool, String>`

**Purpose:** Send mining.authorize request for worker authentication
**Arguments:**
- `worker: &str` - Worker name (format: "username.workername")
- `password: &str` - Worker password (can be empty string for anonymous pools)

**Returns:**
- `Ok(true)` - Pool accepted credentials
- `Ok(false)` - Pool rejected credentials (invalid worker/password)
- `Err(msg)` - JSON-RPC error or connection error

**Error Handling:**
- RPC parse errors
- Connection not established
- Pool-side RPC errors

**Example:**
```rust
// After successful connect()
let authorized = client.authorize("user.worker1", "password123").await?;
if authorized {
    println!("Worker authenticated");
} else {
    eprintln!("Invalid worker credentials");
}
```

**Note:** Called automatically during `connect()` flow. Can be called again to switch workers in long-running connections, though disconnection and reconnection is more typical.

### Method: `async fn measure_latency(&mut self) -> Result<f64, String>`

**Purpose:** Measure application-level latency by timing a JSON-RPC request/response cycle
**Measurement Approach:**
1. Record timestamp before sending request
2. Send `mining.subscribe` request (lightweight, used as "ping")
3. Wait for response
4. Calculate elapsed time in milliseconds

**Returns:**
- `Ok(latency_ms)` - Stratum response time in milliseconds (includes network RTT + server processing)
- `Err(msg)` - Request failed or connection lost

**PRD Integration:**
This measured latency is used in Server Processing Time calculation:
```
Server Processing Time = Stratum Latency − ICMP RTT
```
See PRD Section 3.7 and [Metrics Collection](../modules/20-metrics-collection.md) for integration.

**Example:**
```rust
// Within measurement loop
match client.measure_latency().await {
    Ok(latency_ms) => {
        println!("Stratum response time: {:.1}ms", latency_ms);
    }
    Err(e) => {
        eprintln!("Measurement failed: {}", e);
    }
}
```

**Performance:** Typical latency 50-200ms depending on pool responsiveness. Used at 1-second intervals in metrics collection.

**Related Modules:**
- [Metrics Collection](../modules/20-metrics-collection.md) - Calls this method in collect_measurement()
- [Server Assessment](../modules/25-server-assessment.md) - Uses measurements for server processing time calculation

### Method: `fn is_connected(&self) -> bool`

**Purpose:** Non-blocking check of connection state
**Returns:** `true` if connection is established, `false` otherwise

**Example:**
```rust
if client.is_connected() {
    // Safe to call measure_latency() or receive_notify()
} else {
    println!("Not connected, need to call connect()");
}
```

**Usage:** Used by MetricsCollector to determine if measurements are valid, and by TestSession to track connection_active state.

### Method: `async fn send_request(&mut self, method: &str, params: serde_json::Value) -> Result<serde_json::Value, String>`

**Purpose:** Internal method for JSON-RPC request/response communication
**Arguments:**
- `method: &str` - RPC method name (e.g., "mining.subscribe", "mining.authorize")
- `params: Value` - JSON array or object of parameters

**Returns:**
- `Ok(Value)` - The "result" field from JSON-RPC response
- `Err(msg)` - Parse error, connection error, or RPC error from pool

**Behavior:**
1. Lock connection mutex
2. Generate unique request ID
3. Serialize JSON-RPC request with structure: `{"id": N, "method": "...", "params": [...]}`
4. Send request + newline to pool
5. Read line from pool's response
6. Parse JSON response
7. Check for error field (non-null = RPC error)
8. Extract and return result field

**Error Handling:**
- Connection not established: `"Not connected"`
- Serialization failed: `"Failed to serialize request"`
- Write failed: `"Failed to send request"`
- Read failed: `"Failed to read response"`
- Parse failed: `"Failed to parse response"`
- RPC error: `"RPC error: [pool's error message]"`
- Missing result: `"No result in response"`

**Example:**
```rust
use serde_json::json;

// Send mining.subscribe request
let result = client.send_request(
    "mining.subscribe",
    json!(["StratumTester/1.0", null, "pool.example.com", 3333])
).await?;
println!("Subscribe response: {:?}", result);
```

**Note:** Not public; use specific methods like `authorize()` and `measure_latency()` instead. Direct use is for protocol testing/debugging.

### Method: `async fn receive_notify(&mut self) -> Result<serde_json::Value, String>`

**Purpose:** Receive unsolicited JSON-RPC notification from pool (mining.notify or client.reconnect)
**Returns:**
- `Ok(Value)` - The notification message
- `Err(msg)` - Not a notification or parse error

**Behavior:**
1. Lock connection mutex
2. Read one line from buffer
3. Parse JSON
4. Verify it has "method" field and no "id" field (notification pattern)
5. Return parsed message

**Used For:**
- Receiving `mining.notify` (new job notification) - monitored in background by TestSession
- Receiving `client.reconnect` (pool requested reconnection) - triggers disconnection classification

**Error Handling:**
- Connection not established: `"Not connected"`
- Read failed: `"Failed to read notify"`
- Parse failed: `"Failed to parse notify"`
- Message has id field: `"Not a notification message"`

**Example:**
```rust
// In a background task
match client.receive_notify().await {
    Ok(notify) => {
        if let Some(method) = notify.get("method") {
            match method.as_str() {
                Some("mining.notify") => println!("New job received"),
                Some("client.reconnect") => println!("Pool requested reconnect"),
                _ => {}
            }
        }
    }
    Err(e) => {
        eprintln!("Failed to receive: {}", e);
    }
}
```

**Note:** Marked with `#[allow(dead_code)]` but used by TestSession event monitoring.

## Implementation Details

### JSON-RPC Protocol

The implementation follows JSON-RPC 2.0 spec with Stratum V1 conventions:

**Request Format:**
```json
{
  "id": 1,
  "method": "mining.subscribe",
  "params": ["StratumTester/1.0", null, "pool.example.com", 3333]
}
```

**Response Format (Success):**
```json
{
  "id": 1,
  "result": [[["mining.set_difficulty","01000000"], ["mining.notify","ae6812eb4cd7735a302a8a9dd95cf71f"]], "08000002", 4],
  "error": null
}
```

**Response Format (Error):**
```json
{
  "id": 1,
  "result": null,
  "error": "Invalid worker"
}
```

**Notification Format (No ID):**
```json
{
  "method": "mining.notify",
  "params": ["ae6812eb4cd7735a302a8a9dd95cf71f", "01000000", "00000000000000000000000000000000", "7d7d0000", "625a3c7b", false],
  "id": null
}
```

### Connection State Machine

```
┌─────────────┐
│   Created   │
│ (no stream) │
└──────┬──────┘
       │ connect() called
       ↓
┌─────────────────────────────────┐
│  TcpStream::connect()           │
│  Split into read/write halves   │
└──────┬──────────────────────────┘
       │
       ↓
┌─────────────────────────────────┐
│  Send mining.subscribe          │
│  Wait for subscription result   │
└──────┬──────────────────────────┘
       │
       ↓
┌─────────────────────────────────┐
│  Send mining.authorize          │
│  Verify authorized = true       │
└──────┬──────────────────────────┘
       │
       ↓
┌─────────────────────────────────┐
│    Connected & Ready            │
│  (can measure_latency)          │
└──────┬──────────────────────────┘
       │ disconnect() called
       ├─────────────────────┐
       ↓                     ↓
┌─────────────┐      ┌─────────────────────┐
│ Disconnected│      │  Connection Lost    │
│ (graceful)  │      │  (TCP error)        │
└─────────────┘      └─────────────────────┘
```

### Concurrency Model

**Mutex Strategy:** The TCP connection is wrapped in `Arc<Mutex<>>` to allow safe sharing across async tasks within a single async context. This is appropriate because:
- Only one task uses the client in StratumTester (measurement loop in TestSession)
- Tokio's Mutex is async-safe (doesn't block the runtime)
- Atomically incremented request_id prevents duplicate IDs

**Safety:** No `.unwrap()` or `.expect()` in connection code - all errors propagate as `Result`.

### Async/Await Design

All network operations are async:
- `TcpStream::connect()` - non-blocking DNS resolution and connection
- `AsyncWriteExt::write_all()` - non-blocking send
- `AsyncBufReadExt::read_line()` - non-blocking receive
- `Instant::now()` and `elapsed()` - CPU-bound, fast

The implementation is safe to call from Tokio::spawn() tasks and integrates cleanly with the interval-based measurement loop in MetricsCollector.

### Error Recovery

The client does not automatically reconnect:
1. Connection error → returns `Err()`
2. RPC error → returns `Err()`
3. Authorization error → returns `Err()`

TestSession handles reconnection logic with exponential backoff (PRD Section 3.6). This separation of concerns keeps the protocol implementation clean.

## PRD References

- **Section 3.1**: Stratum Protocol Implementation - This module implements Stratum V1 as specified
- **Section 3.2**: Dual Latency Monitoring - `measure_latency()` provides Stratum response time component
- **Section 3.6**: Disconnection Classification - Connection state allows tracking client.reconnect and mining.notify timing
- **Section 3.7**: Server Processing Time - measure_latency() output used in calculation

## Testing

See: `src-tauri/src/stratum/tests.rs` (27 comprehensive tests)

**Test Categories:**
- Connection establishment with various pool responses
- JSON-RPC serialization and parsing
- Request/response cycle with ID management
- Authorization success/failure cases
- Latency measurement timing accuracy
- Connection state validation
- Error message clarity
- Concurrent access safety

**Test Scenarios:**
- Valid pool responses (mining.subscribe, mining.authorize)
- Invalid JSON from pool
- Network errors (connection refused, timeout)
- RPC errors (invalid worker, wrong password)
- Malformed requests/responses
- Concurrent multiple clients
- Long-running connections with repeated measurements

## Configuration

Connection parameters via `ConnectionConfig` (see [Core Data Models](../modules/01-core-data-models.md)):
- `pool_address: String` - Hostname or IP of mining pool
- `port: u16` - Pool port (typically 3333 for V1)
- `worker: String` - Worker identifier
- `password: String` - Worker authentication (can be empty or placeholder)
- `protocol: ProtocolVersion` - Must be `StratumV1` for this client

No hardcoded timeouts or retry limits - configure at TestSession/MetricsCollector level.

TCP defaults:
- No explicit timeout (Tokio handles gracefully)
- Nagle's algorithm disabled (JSON-RPC benefits from immediate sends)
- Buffered read with 8KB default buffer

## Security Considerations

- Worker passwords only held in memory during session (not logged, not persisted)
- Credentials not included in error messages
- JSON-RPC responses validated before extraction (checks for error field)
- No SQL injection risk (JSON-based protocol)
- Connection closed on disconnect (all resources freed)

## Performance Notes

- Request ID counter uses atomic operations (minimal contention)
- Lock contention minimal (single measurement task)
- JSON serialization/deserialization with serde_json (highly optimized)
- Line-based reading efficient for Stratum's newline-delimited protocol
- Typical message round-trip: 50-200ms (network dependent)

## Related Modules

- [Core Data Models](../modules/01-core-data-models.md) - ConnectionConfig, LatencyMeasurement structures
- [Metrics Collection](../modules/20-metrics-collection.md) - Uses measure_latency() in measurement loop
- [Server Assessment](../modules/25-server-assessment.md) - Processes latency measurements for capability detection
- Stratum V2 Client (Module 11) - Alternative protocol implementation

## Future Enhancements

- TCP ping fallback (if ICMP unavailable on Windows)
- Additional RPC method support (mining.get_transactions for V1 extensions)
- Connection pooling for multi-pool testing
- Stratum V1 mining.set_difficulty tracking for protocol compliance validation
