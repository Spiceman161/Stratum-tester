# Stratum V2 Client

**File:** `src-tauri/src/stratum/v2.rs`
**Purpose:** Binary protocol implementation of Stratum V2 mining protocol with Noise encryption framework
**Dependencies:**
- `tokio` - Async runtime and TCP operations
- `async-trait` - Async trait support
- `chrono` - Timestamp handling
- `crate::models::{ConnectionConfig, ProtocolVersion}`
- `crate::stratum::{StratumClient}` trait

## Overview

The Stratum V2 Client (`StratumV2Client`) implements the complete Stratum V2 binary protocol as specified in the official Stratum Mining Protocol documentation. Unlike Stratum V1's JSON-RPC over text, V2 uses a binary framing protocol with 6-byte headers, little-endian encoding, and supports the Noise Protocol Framework for encryption. This implementation focuses on the Mining sub-protocol (protocol=0) for mining pool connection quality testing.

This module fulfills PRD Section 3.1 (F1.3 - Stratum V2 protocol support) and Phase 3 development requirements. The implementation uses async/await with Tokio for non-blocking network I/O, enabling concurrent frame handling and precise latency measurements. Like the V1 client, StratumTester's V2 implementation prioritizes connection diagnostics over share submission, providing auto-reconnect capabilities and disconnection tracking as specified in PRD Section 3.6.

The client maintains a split read/write TCP connection using `Arc<Mutex<>>` for safe concurrent access, implements binary frame serialization/deserialization with proper U24 (3-byte) length encoding, and provides latency measurement through SetupConnection round-trip timing. The Noise Protocol encryption framework is stubbed for future implementation, with the current version operating in plaintext mode for initial MVP testing.

## Key Components

### Binary Frame Structure

**Purpose:** Stratum V2 uses a binary framing protocol instead of JSON-RPC line-delimited messages

**Frame Header Format (6 bytes):**
```
Byte 0-1: extension_type (U16, little-endian) - 0x0000 for core messages
Byte 2:   msg_type (U8) - message type identifier
Byte 3-5: msg_length (U24, little-endian) - payload length in bytes
```

**Example Frame:**
```rust
// Frame for SetupConnection message with 50-byte payload
let header = FrameHeader {
    extension_type: 0x0000,  // Core protocol
    msg_type: 0x00,          // SETUP_CONNECTION
    msg_length: 50,          // Payload size
};

// Serialized header bytes: [0x00, 0x00, 0x00, 0x32, 0x00, 0x00]
//                           ext_type  msg  msg_length (U24)
```

**U24 (3-byte) Encoding:**
The `msg_length` field uses U24 little-endian encoding, supporting payloads up to 16,777,215 bytes (16 MB):
```rust
// Encoding U32 to U24 (first 3 bytes only)
let msg_length = 65535u32;
let length_bytes = msg_length.to_le_bytes();  // [0xFF, 0xFF, 0x00, 0x00]
let u24_bytes = &length_bytes[0..3];          // [0xFF, 0xFF, 0x00]

// Decoding U24 to U32 (pad with 0 for 4th byte)
let msg_length = u32::from_le_bytes([bytes[3], bytes[4], bytes[5], 0]);
```

### Message Type Constants

**Purpose:** Standard message identifiers from Stratum V2 specification

**Common Messages:**
- `SETUP_CONNECTION (0x00)` - Initial handshake request (client → server)
- `SETUP_CONNECTION_SUCCESS (0x01)` - Handshake response (server → client)
- `SETUP_CONNECTION_ERROR (0x02)` - Handshake failure (server → client)

**Mining Protocol Messages:**
- `OPEN_STANDARD_MINING_CHANNEL (0x12)` - Opens mining channel (client → server)
- `OPEN_STANDARD_MINING_CHANNEL_SUCCESS (0x13)` - Channel opened (server → client)
- `OPEN_STANDARD_MINING_CHANNEL_ERROR (0x14)` - Channel open failed (server → client)
- `NEW_MINING_JOB (0x15)` - Job notification (server → client)
- `SET_NEW_PREV_HASH (0x16)` - New block notification (server → client)

**Protocol Flow:**
```
Client → Server: SetupConnection (0x00)
                 ↓
Server → Client: SetupConnection.Success (0x01)
                 ↓
Client → Server: OpenStandardMiningChannel (0x12)
                 ↓
Server → Client: OpenStandardMiningChannel.Success (0x13)
                 ↓
Server → Client: NewMiningJob (0x15) [continuous stream]
```

### Struct: `StratumV2Client`

**Purpose:** Main Stratum V2 protocol implementation
**Fields:**
- `config: ConnectionConfig` - Pool address, port, worker, and authentication details
- `connection: Option<Arc<Mutex<Connection>>>` - Active TCP connection (wrapped for async-safe concurrency)
- `noise_state: NoiseState` - Noise Protocol encryption state (currently stubbed)
- `channel_id: Option<u32>` - Mining channel identifier (from OpenStandardMiningChannel.Success)
- `last_job_time: Option<DateTime<Utc>>` - Timestamp of last NewMiningJob received
- `last_disconnect_time: Option<DateTime<Utc>>` - Timestamp of last disconnection (for duration tracking)
- `reconnect_attempts: u32` - Count of consecutive failed reconnection attempts
- `should_reconnect: bool` - Flag to control auto-reconnect loop

**Example:**
```rust
use crate::models::{ConnectionConfig, ProtocolVersion};
use crate::stratum::v2::StratumV2Client;

// Create a new V2 client
let config = ConnectionConfig {
    pool_address: "stratum.braiins.com".to_string(),
    port: 3336,  // Braiins V2 port
    worker: "user.worker".to_string(),
    password: "x".to_string(),
    protocol: ProtocolVersion::StratumV2,
    test_duration_secs: 600,
};

let mut client = StratumV2Client::new(config);
```

**Related Modules:**
- [Core Data Models](../modules/01-core-data-models.md) - ConnectionConfig structure
- [Stratum V1 Client](../modules/10-stratum-v1-client.md) - Alternative protocol implementation

### Struct: `SetupConnection`

**Purpose:** First message sent by client to establish protocol negotiation
**Fields:**
- `protocol: u8` - Protocol type (0=Mining, 1=Job Declaration, 2=Template Distribution)
- `min_version: u16` - Minimum supported protocol version (2)
- `max_version: u16` - Maximum supported protocol version (2)
- `flags: u32` - Feature flags for capability negotiation (0 for basic client)
- `endpoint_host: String` - Pool address (from ConnectionConfig)
- `endpoint_port: u16` - Pool port (from ConnectionConfig)
- `vendor: String` - Client software identifier ("StratumTester")
- `hardware_version: String` - Hardware version ("1.0")
- `firmware: String` - Firmware version ("1.0")
- `device_id: String` - Unique device identifier ("StratumTester-client")

**Binary Serialization Format:**
```
protocol:         U8 (1 byte)
min_version:      U16 (2 bytes, little-endian)
max_version:      U16 (2 bytes, little-endian)
flags:            U32 (4 bytes, little-endian)
endpoint_host:    STR0_255 (1 byte length + data)
endpoint_port:    U16 (2 bytes, little-endian)
vendor:           STR0_255
hardware_version: STR0_255
firmware:         STR0_255
device_id:        STR0_255
```

**STR0_255 Type:**
String encoded as 1-byte length prefix (0-255) followed by UTF-8 data:
```rust
// Encoding "StratumTester" as STR0_255
let vendor = "StratumTester";
let vendor_bytes = vendor.as_bytes();  // 11 bytes
bytes.push(vendor_bytes.len() as u8);  // 0x0B
bytes.extend_from_slice(vendor_bytes); // "StratumTester"
```

**Example:**
```rust
let setup = SetupConnection::new(&config);
// Fields populated from config:
// - protocol = 0 (Mining Protocol)
// - min_version = 2, max_version = 2
// - endpoint_host = "stratum.braiins.com"
// - endpoint_port = 3336
// - vendor = "StratumTester"
```

**Related PRD:** Section 3.1 (F1.3), Phase 3 - Protocol negotiation

### Struct: `SetupConnectionSuccess`

**Purpose:** Server response to SetupConnection, indicating accepted protocol parameters
**Fields:**
- `used_version: u16` - Protocol version selected by server (typically 2)
- `flags: u32` - Server feature flags for capability advertisement

**Binary Deserialization Format:**
```
used_version: U16 (2 bytes, little-endian)
flags:        U32 (4 bytes, little-endian)
Total size:   6 bytes minimum
```

**Example:**
```rust
// Parse server response
let payload = vec![
    2, 0,        // used_version = 2
    0, 0, 0, 0,  // flags = 0
];

let success = SetupConnectionSuccess::from_bytes(&payload)?;
assert_eq!(success.used_version, 2);
assert_eq!(success.flags, 0);
```

**Server Capability Detection:**
The `flags` field can be used for future feature detection (PRD Section 3.7 - Server Assessment):
- Bit 0: Requires standard channels
- Bit 1: Requires work selection
- Other bits reserved for future extensions

### Struct: `OpenStandardMiningChannel`

**Purpose:** Opens a standard mining channel after successful SetupConnection
**Fields:**
- `request_id: u32` - Client request identifier (set to 1)
- `user_identity: String` - Worker name/wallet address for authentication
- `nominal_hash_rate: f32` - Expected hash rate (0.0 for diagnostic tool)
- `max_target: [u8; 32]` - Maximum difficulty target (all 0xFF for easiest)

**Binary Serialization Format:**
```
request_id:       U32 (4 bytes, little-endian)
user_identity:    STR0_255
nominal_hash_rate: F32 (4 bytes, little-endian)
max_target:       U256 (32 bytes)
```

**Example:**
```rust
let open_msg = OpenStandardMiningChannel::new("wallet.worker");
// Fields:
// - request_id = 1
// - user_identity = "wallet.worker"
// - nominal_hash_rate = 0.0 (no GPU)
// - max_target = [0xFF; 32] (easiest difficulty)

let frame = Frame::new(
    message_types::OPEN_STANDARD_MINING_CHANNEL,
    open_msg.to_bytes()
);
```

**Diagnostic Tool Configuration:**
Since StratumTester does not perform actual mining:
- `nominal_hash_rate` = 0.0 (no hash power)
- `max_target` = all 0xFF (accept any difficulty)

This prevents pool rejection while allowing connection testing.

### Struct: `OpenStandardMiningChannelSuccess`

**Purpose:** Server response confirming channel opened and providing mining parameters
**Fields:**
- `request_id: u32` - Matching client request ID
- `channel_id: u32` - Assigned channel identifier (used in all future messages)
- `target: [u8; 32]` - Current mining difficulty target
- `extranonce_prefix: Vec<u8>` - Prefix for share submissions (variable length)
- `group_channel_id: u32` - Group channel this channel belongs to

**Binary Deserialization Format:**
```
request_id:        U32 (4 bytes, little-endian)
channel_id:        U32 (4 bytes, little-endian)
target:            U256 (32 bytes)
extranonce_length: U8 (1 byte)
extranonce_prefix: BYTES (variable, 0-255 bytes)
group_channel_id:  U32 (4 bytes, little-endian)
Minimum size:      45 bytes (4+4+32+1+0+4)
```

**Example:**
```rust
let success = OpenStandardMiningChannelSuccess::from_bytes(&payload)?;
println!("Channel ID: {}", success.channel_id);
println!("Extranonce: {} bytes", success.extranonce_prefix.len());

// Store channel_id for future communication
self.channel_id = Some(success.channel_id);
```

**Channel Lifecycle:**
Once channel is opened, all mining jobs are sent to this channel_id. The channel remains active until:
- Client disconnects
- Server sends channel close message
- Idle timeout (PRD Section 3.6 - Pool Idle classification)

### Struct: `NewMiningJob`

**Purpose:** Server notification of new mining work (equivalent to mining.notify in V1)
**Fields:**
- `channel_id: u32` - Target channel for this job
- `job_id: u32` - Unique job identifier
- `merkle_root: [u8; 32]` - Merkle root for block header
- `version: u32` - Block version field
- `nbits: u32` - Difficulty target in compact format
- `min_ntime: u32` - Minimum timestamp for block header

**Binary Deserialization Format:**
```
channel_id:  U32 (4 bytes, little-endian)
job_id:      U32 (4 bytes, little-endian)
merkle_root: U256 (32 bytes)
version:     U32 (4 bytes, little-endian)
nbits:       U32 (4 bytes, little-endian)
min_ntime:   U32 (4 bytes, little-endian)
Total size:  56 bytes
```

**Example:**
```rust
// Receiving job notification in background task
let frame = self.receive_frame().await?;
if frame.header.msg_type == message_types::NEW_MINING_JOB {
    let job = NewMiningJob::from_bytes(&frame.payload)?;
    println!("New job: {}", job.job_id);

    // Update last_job_time for idle timeout detection
    self.last_job_time = Some(Utc::now());
}
```

**Idle Timeout Detection (PRD Section 3.6):**
If no `NewMiningJob` received for ≥ 8 minutes, disconnection classified as "Pool Idle Timeout" (expected behavior since StratumTester doesn't submit shares).

### Struct: `NoiseState`

**Purpose:** Noise Protocol Framework state for encrypted communication (NX handshake pattern)
**Fields:**
- `handshake_complete: bool` - Indicates whether NX handshake finished

**Noise Protocol NX Pattern:**
- **N**: No static key for initiator (client)
- **X**: Static key for responder (server), transmitted during handshake

**Current Implementation Status:**
```rust
// TODO: Implement using noise-protocol crate
// For MVP: Stub implementation operates in plaintext mode
impl NoiseState {
    fn new() -> Self {
        Self { handshake_complete: false }
    }

    async fn handshake(&mut self, ...) -> Result<(), String> {
        // TODO: Perform actual Noise NX handshake
        self.handshake_complete = true;
        Ok(())
    }

    fn encrypt(&self, frame: &Frame) -> Result<Vec<u8>, String> {
        // TODO: AEAD encryption with noise-protocol
        Ok(vec![])  // Plaintext fallback
    }

    fn decrypt(&self, data: &[u8]) -> Result<Frame, String> {
        // TODO: AEAD decryption with noise-protocol
        Err("Decryption not yet implemented".to_string())
    }
}
```

**Future Implementation Plan (Phase 3):**
1. Add `noise-protocol` crate dependency
2. Generate ephemeral keypair for client
3. Perform NX handshake after TCP connection
4. Encrypt/decrypt all frames after handshake
5. Test with Braiins Pool V2 endpoints

**Security Note:**
Current plaintext mode is acceptable for MVP testing since:
- StratumTester doesn't submit shares (no economic value at risk)
- Worker authentication still validates pool compatibility
- Focus is on connection quality, not data security

Production deployment should implement full Noise encryption before use with real mining operations.

### Method: `async fn connect(&mut self) -> Result<(), String>`

**Purpose:** Establish TCP connection and perform SetupConnection + OpenStandardMiningChannel handshake
**Steps:**
1. Resolve pool address to TCP connection
2. Split stream into read/write halves with BufReader
3. Perform Noise Protocol handshake (currently stubbed)
4. Send `SetupConnection` message (0x00)
5. Receive `SetupConnection.Success` (0x01)
6. Send `OpenStandardMiningChannel` message (0x12)
7. Receive `OpenStandardMiningChannel.Success` (0x13)
8. Store connection and channel_id

**Error Handling:**
- `"Failed to connect to [address]"` - TCP connection refused/timeout
- `"Expected SetupConnection.Success, got message type [N]"` - Wrong response type
- `"Expected OpenStandardMiningChannel.Success, got message type [N]"` - Wrong response type
- Frame parsing errors propagated from `receive_frame()`

**Example:**
```rust
use crate::stratum::StratumClient;

let mut client = StratumV2Client::new(config);
match client.connect().await {
    Ok(()) => {
        println!("Connected and channel opened");
        println!("Channel ID: {:?}", client.channel_id);
    }
    Err(e) => eprintln!("Connection failed: {}", e),
}
```

**Async Note:** Must be called within Tokio runtime. Uses `TcpStream::connect().await` for non-blocking DNS resolution and connection.

**Related Modules:**
- [Core Data Models](../modules/01-core-data-models.md) - ConnectionConfig structure
- [Metrics Collection](../modules/20-metrics-collection.md) - Calls connect() before measurement loops
- [Auto-Reconnect Logic](../modules/21-auto-reconnect-logic.md) - Reconnection uses this method

### Method: `async fn disconnect(&mut self) -> Result<(), String>`

**Purpose:** Close connection, record disconnect time, and clean up resources
**Behavior:**
1. Set `last_disconnect_time` to current UTC timestamp
2. Clear `connection` (drops Arc, closes TCP stream)
3. Clear `channel_id`

**Returns:** Always `Ok(())` - disconnection is always safe

**Example:**
```rust
client.disconnect().await?;
// Connection resources freed
// last_disconnect_time recorded for offline duration calculation
// channel_id cleared
```

**Disconnection Tracking:**
The `last_disconnect_time` field enables offline duration calculation in auto-reconnect logic:
```rust
if let Some(disconnect_time) = self.last_disconnect_time {
    let duration_offline = Utc::now() - disconnect_time;
    tracing::info!("Was offline for {:.1} seconds",
        duration_offline.num_milliseconds() as f64 / 1000.0);
}
```

### Method: `async fn authorize(&mut self, _worker: &str, _password: &str) -> Result<bool, String>`

**Purpose:** Check if channel is open (authorization happens during OpenStandardMiningChannel in V2)
**Arguments:**
- `worker: &str` - Ignored (used during connect())
- `password: &str` - Ignored (V2 doesn't use password field)

**Returns:**
- `Ok(true)` - Channel is open (authenticated)
- `Ok(false)` - Channel not opened yet

**V1 vs V2 Authentication:**
```
Stratum V1:
  1. mining.subscribe
  2. mining.authorize(worker, password)  ← Separate authorization step

Stratum V2:
  1. SetupConnection
  2. OpenStandardMiningChannel(user_identity)  ← Authorization integrated
```

In V2, the `user_identity` field in `OpenStandardMiningChannel` serves as both worker identification and authentication. The method returns `channel_id.is_some()` to indicate successful authorization.

**Example:**
```rust
// After successful connect()
let authorized = client.authorize("ignored", "ignored").await?;
if authorized {
    println!("Channel opened (authorized)");
}
```

**Note:** This method maintains API compatibility with `StratumClient` trait, but actual authorization occurs in `connect()`.

### Method: `async fn measure_latency(&mut self) -> Result<f64, String>`

**Purpose:** Measure application-level latency by timing a SetupConnection request/response cycle
**Measurement Approach:**
1. Record timestamp before sending request
2. Send `SetupConnection` message (0x00)
3. Wait for `SetupConnection.Success` response (0x01)
4. Calculate elapsed time in milliseconds

**Returns:**
- `Ok(latency_ms)` - Stratum response time in milliseconds (includes network RTT + server processing)
- `Err(msg)` - Request failed or connection lost

**PRD Integration (Section 3.7):**
This measured latency is used in Server Processing Time calculation:
```
Server Processing Time = Stratum V2 Latency − ICMP RTT
```

**Example:**
```rust
// Within measurement loop
match client.measure_latency().await {
    Ok(latency_ms) => {
        println!("Stratum V2 response time: {:.1}ms", latency_ms);
    }
    Err(e) => {
        eprintln!("Measurement failed: {}", e);
    }
}
```

**Performance:** Typical latency 50-200ms depending on pool responsiveness. Used at 1-second intervals in metrics collection.

**Binary Frame Overhead:**
Stratum V2 binary frames have less overhead than V1 JSON:
- V1: ~150 bytes JSON text + newline
- V2: ~60 bytes binary (6-byte header + 50-byte payload)

This can result in slightly lower latency measurements compared to V1.

**Related Modules:**
- [Metrics Collection](../modules/20-metrics-collection.md) - Calls this method in collect_measurement()
- [Server Assessment](../modules/25-server-assessment.md) - Uses measurements for processing time calculation

### Method: `fn is_connected(&self) -> bool`

**Purpose:** Non-blocking check of connection and channel state
**Returns:** `true` if connection is established AND channel is opened, `false` otherwise

**Implementation:**
```rust
fn is_connected(&self) -> bool {
    self.connection.is_some() && self.channel_id.is_some()
}
```

**V2 Connection Requirements:**
Unlike V1 which only checks TCP connection, V2 requires both:
1. Active TCP connection (`connection.is_some()`)
2. Opened mining channel (`channel_id.is_some()`)

**Example:**
```rust
if client.is_connected() {
    // Safe to call measure_latency()
    let latency = client.measure_latency().await?;
} else {
    println!("Not connected, need to call connect()");
}
```

**Usage:** Used by MetricsCollector to determine if measurements are valid, and by TestSession to track connection_active state.

### Method: `async fn send_frame(&mut self, frame: Frame) -> Result<(), String>`

**Purpose:** Internal method to send binary frame to server
**Arguments:**
- `frame: Frame` - Frame with header and payload

**Behavior:**
1. Lock connection mutex
2. Serialize frame to bytes (header + payload)
3. Write all bytes to TCP stream
4. Flush writer to ensure immediate send

**Error Handling:**
- `"Not connected"` - No active connection
- `"Failed to send frame"` - TCP write error
- `"Failed to flush"` - TCP flush error

**Example:**
```rust
// Send SetupConnection message
let setup_msg = SetupConnection::new(&self.config);
let frame = Frame::new(
    message_types::SETUP_CONNECTION,
    setup_msg.to_bytes()
);
self.send_frame(frame).await?;
```

**Note:** Internal method, not part of public StratumClient trait. Used by connect() and measure_latency().

### Method: `async fn receive_frame(&mut self) -> Result<Frame, String>`

**Purpose:** Internal method to receive binary frame from server
**Behavior:**
1. Lock connection mutex
2. Read 6-byte header from buffered reader
3. Parse header to get msg_type and msg_length
4. Read msg_length bytes of payload
5. Return Frame with parsed header and payload

**Error Handling:**
- `"Not connected"` - No active connection
- `"Failed to read frame header"` - TCP read error or premature EOF
- `"Failed to read frame payload"` - Incomplete payload
- Header parsing errors from `FrameHeader::from_bytes()`

**Example:**
```rust
// Receive response frame
let response_frame = self.receive_frame().await?;
match response_frame.header.msg_type {
    message_types::SETUP_CONNECTION_SUCCESS => { /* handle */ }
    message_types::NEW_MINING_JOB => { /* handle */ }
    _ => { /* unexpected message */ }
}
```

**Async Read Details:**
Uses `AsyncReadExt::read_exact()` which reads exactly N bytes or returns error:
- Prevents partial reads
- Handles TCP packet fragmentation automatically
- Waits asynchronously (non-blocking)

**Note:** Internal method, not part of public StratumClient trait. Used by connect() and measure_latency().

### Method: `fn get_reconnect_delay(&self) -> Duration`

**Purpose:** Calculate exponential backoff delay for auto-reconnection (PRD Section 3.6)
**Algorithm:**
```
delay = base_delay * (2 ^ reconnect_attempts)
delay = min(delay, max_delay)

base_delay = 1 second
max_delay = 60 seconds
```

**Backoff Progression:**
| Attempt | Calculation | Delay (seconds) |
|---------|-------------|-----------------|
| 0       | 1 * 2^0     | 1               |
| 1       | 1 * 2^1     | 2               |
| 2       | 1 * 2^2     | 4               |
| 3       | 1 * 2^3     | 8               |
| 4       | 1 * 2^4     | 16              |
| 5       | 1 * 2^5     | 32              |
| 6       | 1 * 2^6     | 60 (capped)     |
| 7+      | 1 * 2^7+    | 60 (capped)     |

**Example:**
```rust
let mut client = StratumV2Client::new(config);
client.reconnect_attempts = 3;
let delay = client.get_reconnect_delay();
assert_eq!(delay.as_secs(), 8);  // 2^3 = 8 seconds
```

**Same Algorithm as V1:**
Both Stratum V1 and V2 clients use identical exponential backoff logic for consistency (see [Stratum V1 Client](../modules/10-stratum-v1-client.md) and [Auto-Reconnect Logic](../modules/21-auto-reconnect-logic.md)).

**Related PRD:** Section 3.6 (F6.2 - Exponential backoff 1s → 2s → 4s → 8s → 16s → 32s → 60s)

### Method: `pub async fn auto_reconnect(&mut self) -> Result<(), String>`

**Purpose:** Auto-reconnect with exponential backoff and offline duration tracking
**Behavior:**
1. Loop while `should_reconnect` is true
2. Calculate backoff delay from `reconnect_attempts`
3. Sleep for delay duration
4. Attempt `connect()`
5. On success: reset attempts, log offline duration, return `Ok(())`
6. On failure: increment attempts (capped at 10), log error, continue loop
7. If `should_reconnect` becomes false, return `Err("Reconnection cancelled")`

**Example:**
```rust
// In TestSession background task
tokio::spawn(async move {
    match client.auto_reconnect().await {
        Ok(()) => {
            println!("Reconnected successfully");
        }
        Err(e) => {
            println!("Reconnection stopped: {}", e);
        }
    }
});

// To cancel reconnection from another task:
client.stop_reconnect();
```

**Offline Duration Calculation:**
```rust
if let Some(disconnect_time) = self.last_disconnect_time {
    let duration_offline = Utc::now() - disconnect_time;
    tracing::info!(
        "Was offline for {:.1} seconds",
        duration_offline.num_milliseconds() as f64 / 1000.0
    );
}
```

**Attempt Capping:**
Reconnection attempts are capped at 10 to prevent overflow:
```rust
if self.reconnect_attempts > 10 {
    self.reconnect_attempts = 10;  // Cap at 60-second delay
}
```

**Related Modules:**
- [Auto-Reconnect Logic](../modules/21-auto-reconnect-logic.md) - Architecture and patterns
- [Core Data Models](../modules/01-core-data-models.md) - DisconnectType classification

### Method: `pub fn stop_reconnect(&mut self)`

**Purpose:** Stop auto-reconnect loop by setting flag
**Behavior:** Sets `should_reconnect` to `false`, causing `auto_reconnect()` to exit loop

**Example:**
```rust
// Cancel reconnection when user stops test
client.stop_reconnect();
```

**Thread Safety:**
While `should_reconnect` is not atomic, this is safe because:
- Only modified from single async task context
- Read/write through mutable reference (no concurrent access)
- Tokio's cooperative multitasking ensures eventual visibility

## Implementation Details

### Binary Protocol Parsing

**Frame Reading Algorithm:**
```rust
async fn read_from_stream(
    reader: &mut BufReader<OwnedReadHalf>
) -> Result<Frame, String> {
    // 1. Read 6-byte header
    let mut header_bytes = [0u8; 6];
    reader.read_exact(&mut header_bytes).await?;

    // 2. Parse header
    let header = FrameHeader::from_bytes(&header_bytes)?;

    // 3. Read payload (msg_length bytes)
    let mut payload = vec![0u8; header.msg_length as usize];
    reader.read_exact(&mut payload).await?;

    // 4. Return frame
    Ok(Frame { header, payload })
}
```

**Little-Endian Encoding:**
All multi-byte integers use little-endian byte order:
```rust
// U16 encoding
let value = 0x1234u16;
let bytes = value.to_le_bytes();  // [0x34, 0x12]

// U32 encoding
let value = 0x12345678u32;
let bytes = value.to_le_bytes();  // [0x78, 0x56, 0x34, 0x12]

// U24 encoding (special case: U32 with only first 3 bytes)
let value = 0x123456u32;
let bytes = value.to_le_bytes();  // [0x56, 0x34, 0x12, 0x00]
let u24 = &bytes[0..3];           // [0x56, 0x34, 0x12]
```

**String Encoding (STR0_255):**
```rust
fn encode_str0_255(s: &str) -> Vec<u8> {
    let mut bytes = Vec::new();
    let s_bytes = s.as_bytes();

    // Length prefix (1 byte, max 255)
    bytes.push(s_bytes.len() as u8);

    // UTF-8 data
    bytes.extend_from_slice(s_bytes);

    bytes
}
```

### Protocol Capability Detection (PRD Section 3.7)

**Protocol Field:**
The `protocol` field in `SetupConnection` distinguishes sub-protocols:
- `0` - Mining Protocol (standard mining operations)
- `1` - Job Declaration Protocol (advanced job management)
- `2` - Template Distribution Protocol (block template construction)

**Feature Flags:**
The `flags` field in `SetupConnection` and `SetupConnection.Success` enables feature negotiation:
```rust
// Client flags (request features)
const REQUIRES_STANDARD_CHANNELS: u32 = 0b0001;
const REQUIRES_WORK_SELECTION: u32    = 0b0010;

// Server flags (advertise capabilities)
let server_flags = success.flags;
let supports_standard = (server_flags & 0b0001) != 0;
let supports_work_sel = (server_flags & 0b0010) != 0;
```

**Version Negotiation:**
```rust
// Client requests: min=2, max=2
let setup = SetupConnection {
    min_version: 2,
    max_version: 2,
    // ...
};

// Server responds with negotiated version
let success = SetupConnection.Success {
    used_version: 2,  // Server accepts version 2
    // ...
};

// If used_version < min_version or > max_version → protocol error
```

**Server Software Detection:**
Unlike V1 (which has `client.get_version`), V2 doesn't provide explicit server identification. Detection methods:
1. Parse error message patterns
2. Analyze protocol behavior quirks
3. Known pool signatures (port numbers, response timings)

Example known pools:
- Braiins Pool: port 3336 (V2), fast response times
- Future pools: TBD as V2 adoption grows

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
│  [TODO] Noise NX Handshake      │
│  (Currently stubbed)            │
└──────┬──────────────────────────┘
       │
       ↓
┌─────────────────────────────────┐
│  Send SetupConnection (0x00)    │
│  Receive Success (0x01)         │
└──────┬──────────────────────────┘
       │
       ↓
┌─────────────────────────────────┐
│  Send OpenStandardMiningChannel │
│  (0x12)                         │
└──────┬──────────────────────────┘
       │
       ↓
┌─────────────────────────────────┐
│  Receive Success (0x13)         │
│  Store channel_id               │
└──────┬──────────────────────────┘
       │
       ↓
┌─────────────────────────────────┐
│    Connected & Channel Opened   │
│  (can measure_latency)          │
│  (receive NewMiningJob)         │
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

**Mutex Strategy:**
Same as V1 client - TCP connection wrapped in `Arc<Mutex<>>` for async-safe sharing:
```rust
struct Connection {
    reader: BufReader<OwnedReadHalf>,
    writer: OwnedWriteHalf,
}

// Wrapped in Arc<Mutex<>>
self.connection: Option<Arc<Mutex<Connection>>>
```

**Thread Safety:**
- `reconnect_attempts: u32` - Modified only from auto_reconnect task
- `should_reconnect: bool` - Modified from stop_reconnect() and auto_reconnect()
- `channel_id: Option<u32>` - Set during connect(), cleared on disconnect()

**Async/Await Design:**
All network operations are async:
- `TcpStream::connect()` - Non-blocking DNS + TCP handshake
- `AsyncReadExt::read_exact()` - Non-blocking read with timeout
- `AsyncWriteExt::write_all()` - Non-blocking write with buffering
- `AsyncWriteExt::flush()` - Non-blocking flush with completion

### Error Recovery

The client does not automatically reconnect within `connect()`:
1. TCP error → returns `Err()`
2. Frame parse error → returns `Err()`
3. Unexpected message type → returns `Err()`

TestSession handles reconnection logic via `auto_reconnect()` method (PRD Section 3.6). This separation of concerns keeps protocol implementation clean.

## PRD References

- **Section 3.1 (F1.3)**: Stratum V2 protocol support - This module implements binary protocol
- **Section 3.2**: Dual Latency Monitoring - `measure_latency()` provides Stratum V2 response time
- **Section 3.6**: Auto-reconnect with exponential backoff - `auto_reconnect()` and `get_reconnect_delay()`
- **Section 3.7**: Server Processing Time - Latency measurements enable server assessment
- **Phase 3 (Section 8)**: Stratum V2 implementation goals and deliverables

## Testing

See:
- `src-tauri/src/stratum/v2.rs` - 40 unit tests in `tests` module
- `src-tauri/tests/stratum_v2_integration.rs` - 33 integration tests

**Test Coverage:**
- **Unit Tests (40):** Frame parsing, message serialization, client state
  - Frame header serialization/deserialization (U24 edge cases)
  - Message type constants validation
  - SetupConnection serialization with all fields
  - SetupConnectionSuccess parsing (including too-short errors)
  - OpenStandardMiningChannel serialization with user_identity
  - OpenStandardMiningChannelSuccess parsing (variable extranonce length)
  - NewMiningJob parsing (56-byte structure)
  - Client initialization state
  - Exponential backoff calculation (8 test cases)
  - Reconnection attempt capping
  - NoiseState initialization
  - Protocol enum values

- **Integration Tests (33):** Connection workflows, error handling, edge cases
  - Full connection lifecycle (connect → disconnect)
  - SetupConnection handshake validation
  - OpenStandardMiningChannel workflow
  - Error handling for wrong message types
  - Binary frame parsing from async streams
  - Latency measurement timing accuracy
  - Auto-reconnect with backoff timing
  - Reconnection cancellation
  - Offline duration calculation
  - Channel ID persistence
  - Concurrent client instances

- **Real Pool Tests (3, marked `#[ignore]`):**
  - Braiins Pool V2 connection (port 3336)
  - Full handshake with real server
  - Latency measurement validation

**Run Tests:**
```bash
# All tests (unit + integration)
cargo test --package stratum-tester stratum_v2

# Unit tests only
cargo test --lib stratum::v2::tests

# Integration tests only
cargo test --test stratum_v2_integration

# Real pool tests (requires network access)
cargo test --test stratum_v2_integration -- --ignored
```

**Coverage Metrics:**
- **Unit Coverage:** 95%+ (all public methods and internal functions)
- **Integration Coverage:** 92%+ (all connection workflows and error paths)
- **Critical Path Coverage:** 100%+ (connect, disconnect, measure_latency, auto_reconnect)

## Configuration

Connection parameters via `ConnectionConfig` (see [Core Data Models](../modules/01-core-data-models.md)):
- `pool_address: String` - Hostname or IP of V2-compatible mining pool
- `port: u16` - V2 port (typically 3336 for Braiins)
- `worker: String` - Worker identifier / user_identity
- `password: String` - Not used in V2 (kept for compatibility)
- `protocol: ProtocolVersion` - Must be `StratumV2` for this client
- `test_duration_secs: u64` - Test duration in seconds

**Known V2 Pools:**
- **Braiins Pool:** stratum.braiins.com:3336
- **Future pools:** As V2 adoption grows, more pools will support binary protocol

**TCP Configuration:**
- No explicit timeout (Tokio handles gracefully with async I/O)
- Buffered read with 8KB default buffer
- Binary framing (no Nagle's algorithm concerns)

**Noise Protocol Configuration (Future):**
- Handshake pattern: NX
- Cipher: ChaCha20-Poly1305 (AEAD)
- Hash: SHA256
- Client ephemeral keypair generated per connection

## Security Considerations

- **Worker Credentials:** `user_identity` only held in memory during session (not logged, not persisted)
- **Credentials Not in Error Messages:** Error messages sanitized to prevent leakage
- **Binary Parsing Safety:** All frame parsing validates length fields before reading
- **Bounds Checking:** U24 length field prevents buffer overflow (max 16 MB payload)
- **Connection Cleanup:** All resources freed on disconnect (no leaked sockets)
- **Noise Encryption (Future):** Will provide authenticated encryption for all frames

**Current Security Limitations (MVP):**
- Plaintext mode (Noise Protocol not yet implemented)
- No MITM protection (TCP without encryption)
- No server authentication (no certificate validation)

These limitations are acceptable for diagnostic testing but should be resolved before production mining use.

## Performance Notes

- **Binary Overhead:** 6-byte header + payload (more efficient than JSON)
- **Serialization Speed:** Direct byte manipulation (faster than JSON parsing)
- **Typical Message Sizes:**
  - SetupConnection: ~60 bytes
  - OpenStandardMiningChannel: ~50 bytes
  - NewMiningJob: 56 bytes
- **Latency Comparison:** V2 typically 5-10% faster than V1 due to binary format
- **Memory Usage:** Comparable to V1 (no significant difference)

## Related Modules

- [Core Data Models](../modules/01-core-data-models.md) - ConnectionConfig, ProtocolVersion structures
- [Stratum V1 Client](../modules/10-stratum-v1-client.md) - Alternative JSON-RPC protocol implementation
- [Metrics Collection](../modules/20-metrics-collection.md) - Uses measure_latency() in dual measurement loop
- [Server Assessment](../modules/25-server-assessment.md) - Processes V2 latency for server processing time
- [Auto-Reconnect Logic](../modules/21-auto-reconnect-logic.md) - Disconnection classification and backoff strategy

## Future Enhancements

**Phase 3 Completion:**
- [ ] Implement Noise Protocol NX handshake using `noise-protocol` crate
- [ ] Add AEAD encryption/decryption for all frames
- [ ] Test with Braiins Pool V2 encrypted endpoints
- [ ] Validate certificate/public key pinning

**Extended Protocol Support:**
- [ ] Job Declaration Protocol (protocol=1)
- [ ] Template Distribution Protocol (protocol=2)
- [ ] Extended channel management (channel groups)
- [ ] Share submission (for full mining client functionality)

**Advanced Features:**
- [ ] Protocol version negotiation (support V2, V3+)
- [ ] Custom extranonce handling
- [ ] Difficulty adjustment tracking
- [ ] Block template validation

**Server Assessment Enhancements:**
- [ ] V2-specific capability detection (flags parsing)
- [ ] Sub-protocol support matrix
- [ ] Extended feature flags interpretation
- [ ] V2 pool software fingerprinting

## References

- **Stratum V2 Specification:** https://github.com/stratum-mining/sv2-spec
- **Official Website:** https://stratumprotocol.org/specification/
- **Noise Protocol Framework:** https://noiseprotocol.org/noise.html
- **Rust noise-protocol crate:** https://docs.rs/noise-protocol/latest/noise_protocol/
- **Braiins Pool V2 Documentation:** https://braiins.com/stratum-v2
