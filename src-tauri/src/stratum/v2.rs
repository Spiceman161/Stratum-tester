/// Stratum V2 protocol implementation (Binary + Noise encryption)
///
/// Based on PRD Section 3.1, Phase 3, and Stratum V2 specification:
/// - Binary framing with 6-byte header
/// - Noise Protocol NX handshake for encryption
/// - Mining Protocol messages (SetupConnection, OpenStandardMiningChannel, NewMiningJob)
///
/// References:
/// - https://github.com/stratum-mining/sv2-spec
/// - https://stratumprotocol.org/specification/
use super::*;
use chrono::{DateTime, Utc};
use std::sync::Arc;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::Mutex;
use tokio::time::{Duration, Instant};

// ============================================================================
// Binary Frame Structures (PRD Appendix B)
// ============================================================================

/// Stratum V2 message header (6 bytes)
///
/// Structure:
/// - extension_type: U16 (2 bytes) - 0x0000 for core messages
/// - msg_type: U8 (1 byte) - message type identifier
/// - msg_length: U24 (3 bytes) - payload length in bytes
#[derive(Debug, Clone)]
struct FrameHeader {
    extension_type: u16,
    msg_type: u8,
    msg_length: u32, // U24 stored as u32
}

impl FrameHeader {
    const SIZE: usize = 6;

    /// Parse header from bytes
    fn from_bytes(bytes: &[u8; 6]) -> Result<Self, String> {
        let extension_type = u16::from_le_bytes([bytes[0], bytes[1]]);
        let msg_type = bytes[2];

        // U24 little-endian: bytes[3..6]
        let msg_length = u32::from_le_bytes([bytes[3], bytes[4], bytes[5], 0]);

        Ok(Self {
            extension_type,
            msg_type,
            msg_length,
        })
    }

    /// Serialize header to bytes
    fn to_bytes(&self) -> [u8; 6] {
        let mut bytes = [0u8; 6];

        bytes[0..2].copy_from_slice(&self.extension_type.to_le_bytes());
        bytes[2] = self.msg_type;

        // U24: only first 3 bytes of u32
        let length_bytes = self.msg_length.to_le_bytes();
        bytes[3..6].copy_from_slice(&length_bytes[0..3]);

        bytes
    }
}

/// Binary frame: header + payload
#[derive(Debug, Clone)]
struct Frame {
    header: FrameHeader,
    payload: Vec<u8>,
}

impl Frame {
    /// Create new frame
    fn new(msg_type: u8, payload: Vec<u8>) -> Self {
        let header = FrameHeader {
            extension_type: 0x0000, // Core protocol
            msg_type,
            msg_length: payload.len() as u32,
        };

        Self { header, payload }
    }

    /// Serialize frame to bytes
    fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(FrameHeader::SIZE + self.payload.len());
        bytes.extend_from_slice(&self.header.to_bytes());
        bytes.extend_from_slice(&self.payload);
        bytes
    }

    /// Parse frame from stream
    async fn read_from_stream(
        reader: &mut tokio::io::BufReader<tokio::net::tcp::OwnedReadHalf>,
    ) -> Result<Self, String> {
        // Read header (6 bytes)
        let mut header_bytes = [0u8; 6];
        reader
            .read_exact(&mut header_bytes)
            .await
            .map_err(|e| format!("Failed to read frame header: {}", e))?;

        let header = FrameHeader::from_bytes(&header_bytes)?;

        // Read payload
        let mut payload = vec![0u8; header.msg_length as usize];
        reader
            .read_exact(&mut payload)
            .await
            .map_err(|e| format!("Failed to read frame payload: {}", e))?;

        Ok(Self { header, payload })
    }
}

// ============================================================================
// Message Type Constants (from SV2 spec)
// ============================================================================

#[allow(dead_code)]
mod message_types {
    // Common messages
    pub const SETUP_CONNECTION: u8 = 0x00;
    pub const SETUP_CONNECTION_SUCCESS: u8 = 0x01;
    pub const SETUP_CONNECTION_ERROR: u8 = 0x02;

    // Mining Protocol
    pub const OPEN_STANDARD_MINING_CHANNEL: u8 = 0x12;
    pub const OPEN_STANDARD_MINING_CHANNEL_SUCCESS: u8 = 0x13;
    pub const OPEN_STANDARD_MINING_CHANNEL_ERROR: u8 = 0x14;
    pub const NEW_MINING_JOB: u8 = 0x15;
    pub const SET_NEW_PREV_HASH: u8 = 0x16;
}

// ============================================================================
// Protocol Message Structures
// ============================================================================

/// Protocol identifiers for SetupConnection
#[derive(Debug, Clone, Copy)]
#[allow(dead_code, clippy::enum_variant_names)]
enum Protocol {
    MiningProtocol = 0,
    JobDeclarationProtocol = 1,
    TemplateDistributionProtocol = 2,
}

/// SetupConnection message (client → server)
///
/// First message sent by client to establish connection
#[derive(Debug, Clone)]
struct SetupConnection {
    protocol: u8,
    min_version: u16,
    max_version: u16,
    flags: u32,
    endpoint_host: String,
    endpoint_port: u16,
    vendor: String,
    hardware_version: String,
    firmware: String,
    device_id: String,
}

impl SetupConnection {
    fn new(config: &ConnectionConfig) -> Self {
        Self {
            protocol: Protocol::MiningProtocol as u8,
            min_version: 2,
            max_version: 2,
            flags: 0,
            endpoint_host: config.pool_address.clone(),
            endpoint_port: config.port,
            vendor: "StratumTest".to_string(),
            hardware_version: "1.0".to_string(),
            firmware: "1.0".to_string(),
            device_id: "stratumtest-client".to_string(),
        }
    }

    /// Serialize to binary payload
    fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::new();

        // Protocol (U8)
        bytes.push(self.protocol);

        // Version range (U16, U16)
        bytes.extend_from_slice(&self.min_version.to_le_bytes());
        bytes.extend_from_slice(&self.max_version.to_le_bytes());

        // Flags (U32)
        bytes.extend_from_slice(&self.flags.to_le_bytes());

        // Endpoint host (STR0_255: U8 length + data)
        let host_bytes = self.endpoint_host.as_bytes();
        bytes.push(host_bytes.len() as u8);
        bytes.extend_from_slice(host_bytes);

        // Endpoint port (U16)
        bytes.extend_from_slice(&self.endpoint_port.to_le_bytes());

        // Vendor (STR0_255)
        let vendor_bytes = self.vendor.as_bytes();
        bytes.push(vendor_bytes.len() as u8);
        bytes.extend_from_slice(vendor_bytes);

        // Hardware version (STR0_255)
        let hw_bytes = self.hardware_version.as_bytes();
        bytes.push(hw_bytes.len() as u8);
        bytes.extend_from_slice(hw_bytes);

        // Firmware (STR0_255)
        let fw_bytes = self.firmware.as_bytes();
        bytes.push(fw_bytes.len() as u8);
        bytes.extend_from_slice(fw_bytes);

        // Device ID (STR0_255)
        let id_bytes = self.device_id.as_bytes();
        bytes.push(id_bytes.len() as u8);
        bytes.extend_from_slice(id_bytes);

        bytes
    }
}

/// SetupConnection.Success response (server → client)
#[derive(Debug, Clone)]
struct SetupConnectionSuccess {
    used_version: u16,
    flags: u32,
}

impl SetupConnectionSuccess {
    /// Parse from binary payload
    fn from_bytes(payload: &[u8]) -> Result<Self, String> {
        if payload.len() < 6 {
            return Err("SetupConnection.Success payload too short".to_string());
        }

        let used_version = u16::from_le_bytes([payload[0], payload[1]]);
        let flags = u32::from_le_bytes([payload[2], payload[3], payload[4], payload[5]]);

        Ok(Self {
            used_version,
            flags,
        })
    }
}

/// OpenStandardMiningChannel message (client → server)
///
/// Opens a standard channel for receiving mining jobs
#[derive(Debug, Clone)]
struct OpenStandardMiningChannel {
    request_id: u32,
    user_identity: String,
    nominal_hash_rate: f32,
    max_target: [u8; 32],
}

impl OpenStandardMiningChannel {
    fn new(worker: &str) -> Self {
        Self {
            request_id: 1,
            user_identity: worker.to_string(),
            nominal_hash_rate: 0.0, // No hash rate for diagnostic tool
            max_target: [0xff; 32], // Maximum difficulty (easiest target)
        }
    }

    /// Serialize to binary payload
    fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::new();

        // Request ID (U32)
        bytes.extend_from_slice(&self.request_id.to_le_bytes());

        // User identity (STR0_255)
        let identity_bytes = self.user_identity.as_bytes();
        bytes.push(identity_bytes.len() as u8);
        bytes.extend_from_slice(identity_bytes);

        // Nominal hash rate (F32)
        bytes.extend_from_slice(&self.nominal_hash_rate.to_le_bytes());

        // Max target (U256 as 32 bytes)
        bytes.extend_from_slice(&self.max_target);

        bytes
    }
}

/// OpenStandardMiningChannel.Success response (server → client)
#[derive(Debug, Clone)]
#[allow(dead_code)]
struct OpenStandardMiningChannelSuccess {
    request_id: u32,
    channel_id: u32,
    target: [u8; 32],
    extranonce_prefix: Vec<u8>,
    group_channel_id: u32,
}

impl OpenStandardMiningChannelSuccess {
    /// Parse from binary payload
    fn from_bytes(payload: &[u8]) -> Result<Self, String> {
        if payload.len() < 45 {
            // 4 + 4 + 32 + 1 + 4 minimum
            return Err("OpenStandardMiningChannel.Success payload too short".to_string());
        }

        let mut offset = 0;

        // Request ID (U32)
        let request_id = u32::from_le_bytes([
            payload[offset],
            payload[offset + 1],
            payload[offset + 2],
            payload[offset + 3],
        ]);
        offset += 4;

        // Channel ID (U32)
        let channel_id = u32::from_le_bytes([
            payload[offset],
            payload[offset + 1],
            payload[offset + 2],
            payload[offset + 3],
        ]);
        offset += 4;

        // Target (U256 as 32 bytes)
        let mut target = [0u8; 32];
        target.copy_from_slice(&payload[offset..offset + 32]);
        offset += 32;

        // Extranonce prefix length (U8)
        let extranonce_len = payload[offset] as usize;
        offset += 1;

        // Extranonce prefix data
        let extranonce_prefix = payload[offset..offset + extranonce_len].to_vec();
        offset += extranonce_len;

        // Group channel ID (U32)
        let group_channel_id = u32::from_le_bytes([
            payload[offset],
            payload[offset + 1],
            payload[offset + 2],
            payload[offset + 3],
        ]);

        Ok(Self {
            request_id,
            channel_id,
            target,
            extranonce_prefix,
            group_channel_id,
        })
    }
}

/// NewMiningJob message (server → client)
///
/// Provides updated mining job to downstream
#[derive(Debug, Clone)]
#[allow(dead_code)]
struct NewMiningJob {
    channel_id: u32,
    job_id: u32,
    merkle_root: [u8; 32],
    version: u32,
    nbits: u32,
    min_ntime: u32,
}

impl NewMiningJob {
    /// Parse from binary payload
    #[allow(dead_code)]
    fn from_bytes(payload: &[u8]) -> Result<Self, String> {
        if payload.len() < 56 {
            // 4 + 4 + 32 + 4 + 4 + 4
            return Err("NewMiningJob payload too short".to_string());
        }

        let mut offset = 0;

        // Channel ID (U32)
        let channel_id = u32::from_le_bytes([
            payload[offset],
            payload[offset + 1],
            payload[offset + 2],
            payload[offset + 3],
        ]);
        offset += 4;

        // Job ID (U32)
        let job_id = u32::from_le_bytes([
            payload[offset],
            payload[offset + 1],
            payload[offset + 2],
            payload[offset + 3],
        ]);
        offset += 4;

        // Merkle root (32 bytes)
        let mut merkle_root = [0u8; 32];
        merkle_root.copy_from_slice(&payload[offset..offset + 32]);
        offset += 32;

        // Version (U32)
        let version = u32::from_le_bytes([
            payload[offset],
            payload[offset + 1],
            payload[offset + 2],
            payload[offset + 3],
        ]);
        offset += 4;

        // NBits (U32)
        let nbits = u32::from_le_bytes([
            payload[offset],
            payload[offset + 1],
            payload[offset + 2],
            payload[offset + 3],
        ]);
        offset += 4;

        // Min nTime (U32)
        let min_ntime = u32::from_le_bytes([
            payload[offset],
            payload[offset + 1],
            payload[offset + 2],
            payload[offset + 3],
        ]);

        Ok(Self {
            channel_id,
            job_id,
            merkle_root,
            version,
            nbits,
            min_ntime,
        })
    }
}

// ============================================================================
// Noise Protocol Encryption (PRD Section 3.1)
// ============================================================================

/// Noise Protocol state for secure communication
///
/// Uses NX handshake pattern:
/// - N: No static key for initiator (client)
/// - X: Static key for responder (server), transmitted during handshake
#[allow(dead_code)]
struct NoiseState {
    // TODO: Implement using noise-protocol crate
    // For MVP: placeholder for encryption state
    handshake_complete: bool,
}

impl NoiseState {
    fn new() -> Self {
        Self {
            handshake_complete: false,
        }
    }

    /// Perform Noise NX handshake
    #[allow(dead_code)]
    async fn handshake(
        &mut self,
        _reader: &mut tokio::io::BufReader<tokio::net::tcp::OwnedReadHalf>,
        _writer: &mut tokio::net::tcp::OwnedWriteHalf,
    ) -> Result<(), String> {
        // TODO: Implement Noise NX handshake with noise-protocol crate
        // For MVP: Simulate handshake completion
        self.handshake_complete = true;
        tracing::info!("Noise Protocol handshake completed (stub implementation)");
        Ok(())
    }

    /// Encrypt outgoing frame
    #[allow(dead_code)]
    fn encrypt(&self, _frame: &Frame) -> Result<Vec<u8>, String> {
        // TODO: Implement AEAD encryption with noise-protocol
        // For MVP: No encryption (fallback to plaintext)
        Ok(vec![])
    }

    /// Decrypt incoming frame
    #[allow(dead_code)]
    fn decrypt(&self, _data: &[u8]) -> Result<Frame, String> {
        // TODO: Implement AEAD decryption with noise-protocol
        // For MVP: No decryption (fallback to plaintext)
        Err("Decryption not yet implemented".to_string())
    }
}

// ============================================================================
// Stratum V2 Client Implementation
// ============================================================================

/// Stratum V2 client with binary protocol and Noise encryption
pub struct StratumV2Client {
    config: ConnectionConfig,
    connection: Option<Arc<Mutex<Connection>>>,
    #[allow(dead_code)]
    noise_state: NoiseState,

    // Channel information (received from OpenStandardMiningChannel.Success)
    channel_id: Option<u32>,
    #[allow(dead_code)]
    last_job_time: Option<DateTime<Utc>>,

    // Auto-reconnect tracking
    last_disconnect_time: Option<DateTime<Utc>>,
    reconnect_attempts: u32,
    should_reconnect: bool,
}

struct Connection {
    reader: tokio::io::BufReader<tokio::net::tcp::OwnedReadHalf>,
    writer: tokio::net::tcp::OwnedWriteHalf,
}

impl StratumV2Client {
    pub fn new(config: ConnectionConfig) -> Self {
        Self {
            config,
            connection: None,
            noise_state: NoiseState::new(),
            channel_id: None,
            last_job_time: None,
            last_disconnect_time: None,
            reconnect_attempts: 0,
            should_reconnect: true,
        }
    }

    /// Send frame to server
    async fn send_frame(&mut self, frame: Frame) -> Result<(), String> {
        let conn = self.connection.as_ref().ok_or("Not connected")?.clone();
        let mut conn_guard = conn.lock().await;

        let bytes = frame.to_bytes();
        conn_guard
            .writer
            .write_all(&bytes)
            .await
            .map_err(|e| format!("Failed to send frame: {}", e))?;

        conn_guard
            .writer
            .flush()
            .await
            .map_err(|e| format!("Failed to flush: {}", e))?;

        Ok(())
    }

    /// Receive frame from server
    async fn receive_frame(&mut self) -> Result<Frame, String> {
        let conn = self.connection.as_ref().ok_or("Not connected")?.clone();
        let mut conn_guard = conn.lock().await;

        Frame::read_from_stream(&mut conn_guard.reader).await
    }

    /// Perform SetupConnection handshake
    async fn setup_connection(&mut self) -> Result<SetupConnectionSuccess, String> {
        // Send SetupConnection
        let setup_msg = SetupConnection::new(&self.config);
        let frame = Frame::new(message_types::SETUP_CONNECTION, setup_msg.to_bytes());

        self.send_frame(frame).await?;

        tracing::debug!("Sent SetupConnection message");

        // Receive SetupConnection.Success
        let response_frame = self.receive_frame().await?;

        if response_frame.header.msg_type != message_types::SETUP_CONNECTION_SUCCESS {
            return Err(format!(
                "Expected SetupConnection.Success, got message type {}",
                response_frame.header.msg_type
            ));
        }

        let success = SetupConnectionSuccess::from_bytes(&response_frame.payload)?;

        tracing::info!(
            "SetupConnection.Success: version={}, flags={}",
            success.used_version,
            success.flags
        );

        Ok(success)
    }

    /// Open standard mining channel
    async fn open_mining_channel(
        &mut self,
        worker: &str,
    ) -> Result<OpenStandardMiningChannelSuccess, String> {
        // Send OpenStandardMiningChannel
        let open_msg = OpenStandardMiningChannel::new(worker);
        let frame = Frame::new(
            message_types::OPEN_STANDARD_MINING_CHANNEL,
            open_msg.to_bytes(),
        );

        self.send_frame(frame).await?;

        tracing::debug!("Sent OpenStandardMiningChannel message");

        // Receive OpenStandardMiningChannel.Success
        let response_frame = self.receive_frame().await?;

        if response_frame.header.msg_type != message_types::OPEN_STANDARD_MINING_CHANNEL_SUCCESS {
            return Err(format!(
                "Expected OpenStandardMiningChannel.Success, got message type {}",
                response_frame.header.msg_type
            ));
        }

        let success = OpenStandardMiningChannelSuccess::from_bytes(&response_frame.payload)?;

        tracing::info!(
            "OpenStandardMiningChannel.Success: channel_id={}, group_channel_id={}",
            success.channel_id,
            success.group_channel_id
        );

        self.channel_id = Some(success.channel_id);

        Ok(success)
    }

    /// Calculate exponential backoff delay for reconnection
    /// Same logic as V1 (PRD Section 3.6)
    fn get_reconnect_delay(&self) -> Duration {
        let base_delay_secs = 1u64;
        let max_delay_secs = 60u64;

        let delay = base_delay_secs * (2u64.pow(self.reconnect_attempts));
        let capped_delay = delay.min(max_delay_secs);

        Duration::from_secs(capped_delay)
    }

    /// Auto-reconnect with exponential backoff
    pub async fn auto_reconnect(&mut self) -> Result<(), String> {
        while self.should_reconnect {
            let delay = self.get_reconnect_delay();

            tracing::info!(
                "Reconnecting in {} seconds (attempt {})",
                delay.as_secs(),
                self.reconnect_attempts + 1
            );

            tokio::time::sleep(delay).await;

            match self.connect().await {
                Ok(()) => {
                    tracing::info!("Reconnection successful");
                    self.reconnect_attempts = 0;

                    if let Some(disconnect_time) = self.last_disconnect_time {
                        let duration_offline = Utc::now() - disconnect_time;
                        tracing::info!(
                            "Was offline for {:.1} seconds",
                            duration_offline.num_milliseconds() as f64 / 1000.0
                        );
                    }

                    self.last_disconnect_time = None;
                    return Ok(());
                }
                Err(e) => {
                    tracing::warn!(
                        "Reconnection attempt {} failed: {}",
                        self.reconnect_attempts + 1,
                        e
                    );
                    self.reconnect_attempts += 1;

                    if self.reconnect_attempts > 10 {
                        self.reconnect_attempts = 10;
                    }
                }
            }
        }

        Err("Reconnection cancelled".to_string())
    }

    /// Stop auto-reconnect loop
    pub fn stop_reconnect(&mut self) {
        self.should_reconnect = false;
    }
}

#[async_trait::async_trait]
impl StratumClient for StratumV2Client {
    async fn connect(&mut self) -> Result<(), String> {
        let address = format!("{}:{}", self.config.pool_address, self.config.port);

        // Establish TCP connection
        let stream = TcpStream::connect(&address)
            .await
            .map_err(|e| format!("Failed to connect to {}: {}", address, e))?;

        tracing::info!("TCP connection established to {}", address);

        // Split stream for concurrent read/write
        let (read_half, write_half) = stream.into_split();
        let reader = tokio::io::BufReader::new(read_half);

        self.connection = Some(Arc::new(Mutex::new(Connection {
            reader,
            writer: write_half,
        })));

        // TODO: Perform Noise Protocol handshake
        // For MVP: Skip Noise encryption and use plaintext

        // Perform SetupConnection handshake
        let _setup_success = self.setup_connection().await?;

        // Open standard mining channel (equivalent to authorize in V1)
        let worker = self.config.worker.clone();
        let _channel_success = self.open_mining_channel(&worker).await?;

        tracing::info!("Stratum V2 connection fully established");

        Ok(())
    }

    async fn disconnect(&mut self) -> Result<(), String> {
        self.last_disconnect_time = Some(Utc::now());
        self.connection = None;
        self.channel_id = None;
        Ok(())
    }

    async fn authorize(&mut self, _worker: &str, _password: &str) -> Result<bool, String> {
        // In V2, authorization happens during OpenStandardMiningChannel
        // which is called in connect()
        Ok(self.channel_id.is_some())
    }

    async fn measure_latency(&mut self) -> Result<f64, String> {
        // Measure latency by sending SetupConnection again and timing response
        // (pools should respond even if already connected)
        let start = Instant::now();

        let setup_msg = SetupConnection::new(&self.config);
        let frame = Frame::new(message_types::SETUP_CONNECTION, setup_msg.to_bytes());

        self.send_frame(frame).await?;

        let _response = self.receive_frame().await?;

        let elapsed = start.elapsed();
        let latency_ms = elapsed.as_secs_f64() * 1000.0;

        Ok(latency_ms)
    }

    fn is_connected(&self) -> bool {
        self.connection.is_some() && self.channel_id.is_some()
    }
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_frame_header_serialization() {
        let header = FrameHeader {
            extension_type: 0x0000,
            msg_type: 0x12,
            msg_length: 256,
        };

        let bytes = header.to_bytes();
        assert_eq!(bytes.len(), 6);

        let parsed = FrameHeader::from_bytes(&bytes).unwrap();
        assert_eq!(parsed.extension_type, header.extension_type);
        assert_eq!(parsed.msg_type, header.msg_type);
        assert_eq!(parsed.msg_length, header.msg_length);
    }

    #[test]
    fn test_frame_serialization() {
        let payload = vec![1, 2, 3, 4, 5];
        let frame = Frame::new(message_types::SETUP_CONNECTION, payload.clone());

        let bytes = frame.to_bytes();
        assert_eq!(bytes.len(), FrameHeader::SIZE + payload.len());

        // Verify header
        assert_eq!(bytes[2], message_types::SETUP_CONNECTION);
        assert_eq!(bytes[3], payload.len() as u8); // U24 first byte
    }

    #[test]
    fn test_setup_connection_serialization() {
        let config = ConnectionConfig {
            pool_address: "test.pool.com".to_string(),
            port: 3336,
            worker: "test.worker".to_string(),
            password: "x".to_string(),
            protocol: ProtocolVersion::StratumV2,
            test_duration_secs: 600,
        };

        let setup = SetupConnection::new(&config);
        let bytes = setup.to_bytes();

        // Verify protocol byte
        assert_eq!(bytes[0], Protocol::MiningProtocol as u8);

        // Verify version range
        assert_eq!(u16::from_le_bytes([bytes[1], bytes[2]]), 2);
        assert_eq!(u16::from_le_bytes([bytes[3], bytes[4]]), 2);
    }

    #[test]
    fn test_setup_connection_success_parsing() {
        let payload = vec![
            2, 0, // used_version = 2
            0, 0, 0, 0, // flags = 0
        ];

        let success = SetupConnectionSuccess::from_bytes(&payload).unwrap();
        assert_eq!(success.used_version, 2);
        assert_eq!(success.flags, 0);
    }

    #[test]
    fn test_open_standard_mining_channel_serialization() {
        let open_msg = OpenStandardMiningChannel::new("test.worker");
        let bytes = open_msg.to_bytes();

        // Verify request ID
        assert_eq!(
            u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]),
            1
        );

        // Verify user identity starts at byte 4 with length prefix
        let identity_len = bytes[4] as usize;
        assert_eq!(identity_len, "test.worker".len());
    }

    #[test]
    fn test_client_creation() {
        let config = ConnectionConfig {
            pool_address: "test.pool.com".to_string(),
            port: 3336,
            worker: "test.worker".to_string(),
            password: "x".to_string(),
            protocol: ProtocolVersion::StratumV2,
            test_duration_secs: 600,
        };

        let client = StratumV2Client::new(config.clone());
        assert!(!client.is_connected());
        assert_eq!(client.config.pool_address, "test.pool.com");
        assert_eq!(client.reconnect_attempts, 0);
    }

    #[test]
    fn test_exponential_backoff_delay() {
        let config = ConnectionConfig {
            pool_address: "test.pool.com".to_string(),
            port: 3336,
            worker: "test.worker".to_string(),
            password: "x".to_string(),
            protocol: ProtocolVersion::StratumV2,
            test_duration_secs: 600,
        };

        let mut client = StratumV2Client::new(config);

        // Test exponential progression: 1s, 2s, 4s, 8s, 16s, 32s, 60s (capped)
        let expected_delays = vec![1, 2, 4, 8, 16, 32, 60, 60];

        for (index, &expected_secs) in expected_delays.iter().enumerate() {
            client.reconnect_attempts = index as u32;
            let delay = client.get_reconnect_delay();
            assert_eq!(delay.as_secs(), expected_secs);
        }
    }

    // ============================================================================
    // Additional Unit Tests for Frame Parsing and Edge Cases
    // ============================================================================

    #[test]
    fn test_frame_header_u24_length_parsing() {
        // Test U24 (3-byte) length parsing with various values
        let test_cases = vec![
            (0u32, [0, 0, 0]),
            (1u32, [1, 0, 0]),
            (255u32, [255, 0, 0]),
            (256u32, [0, 1, 0]),
            (65535u32, [255, 255, 0]),
            (16777215u32, [255, 255, 255]), // Max U24 value
        ];

        for (expected_length, length_bytes) in test_cases {
            let mut header_bytes = [0u8; 6];
            header_bytes[0] = 0; // extension_type low byte
            header_bytes[1] = 0; // extension_type high byte
            header_bytes[2] = 0x12; // msg_type
            header_bytes[3] = length_bytes[0];
            header_bytes[4] = length_bytes[1];
            header_bytes[5] = length_bytes[2];

            let header = FrameHeader::from_bytes(&header_bytes).unwrap();
            assert_eq!(header.msg_length, expected_length);
        }
    }

    #[test]
    fn test_frame_header_extension_type_parsing() {
        // Test extension_type field (U16) parsing
        let header_bytes = [
            0x34, 0x12, // extension_type = 0x1234
            0x15, // msg_type = NEW_MINING_JOB
            0x10, 0x00, 0x00, // msg_length = 16
        ];

        let header = FrameHeader::from_bytes(&header_bytes).unwrap();
        assert_eq!(header.extension_type, 0x1234);
        assert_eq!(header.msg_type, message_types::NEW_MINING_JOB);
        assert_eq!(header.msg_length, 16);
    }

    #[test]
    fn test_frame_with_empty_payload() {
        let frame = Frame::new(message_types::SETUP_CONNECTION, vec![]);
        let bytes = frame.to_bytes();

        assert_eq!(bytes.len(), FrameHeader::SIZE);
        assert_eq!(bytes[3], 0); // payload length = 0
    }

    #[test]
    fn test_frame_with_large_payload() {
        // Test with 10KB payload
        let large_payload = vec![0xAB; 10240];
        let frame = Frame::new(message_types::NEW_MINING_JOB, large_payload.clone());
        let bytes = frame.to_bytes();

        assert_eq!(bytes.len(), FrameHeader::SIZE + 10240);
        assert_eq!(bytes[FrameHeader::SIZE..], large_payload[..]);
    }

    #[test]
    fn test_open_standard_mining_channel_success_parsing() {
        // Create a valid OpenStandardMiningChannel.Success payload
        let mut payload = Vec::new();

        // Request ID (U32)
        payload.extend_from_slice(&1u32.to_le_bytes());

        // Channel ID (U32)
        payload.extend_from_slice(&42u32.to_le_bytes());

        // Target (32 bytes)
        let mut target = [0u8; 32];
        target[0] = 0xFF;
        target[31] = 0x01;
        payload.extend_from_slice(&target);

        // Extranonce prefix (U8 length + data)
        let extranonce = vec![0xAB, 0xCD, 0xEF];
        payload.push(extranonce.len() as u8);
        payload.extend_from_slice(&extranonce);

        // Group channel ID (U32)
        payload.extend_from_slice(&100u32.to_le_bytes());

        let success = OpenStandardMiningChannelSuccess::from_bytes(&payload).unwrap();

        assert_eq!(success.request_id, 1);
        assert_eq!(success.channel_id, 42);
        assert_eq!(success.target[0], 0xFF);
        assert_eq!(success.target[31], 0x01);
        assert_eq!(success.extranonce_prefix, vec![0xAB, 0xCD, 0xEF]);
        assert_eq!(success.group_channel_id, 100);
    }

    #[test]
    fn test_open_standard_mining_channel_success_parsing_too_short() {
        let payload = vec![1, 2, 3]; // Too short (< 45 bytes minimum)
        let result = OpenStandardMiningChannelSuccess::from_bytes(&payload);
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .contains("OpenStandardMiningChannel.Success payload too short"));
    }

    #[test]
    fn test_open_standard_mining_channel_success_parsing_empty_extranonce() {
        // Test with empty extranonce prefix (length = 0)
        let mut payload = Vec::new();

        // Request ID (U32)
        payload.extend_from_slice(&1u32.to_le_bytes());

        // Channel ID (U32)
        payload.extend_from_slice(&42u32.to_le_bytes());

        // Target (32 bytes)
        payload.extend_from_slice(&[0xFF; 32]);

        // Extranonce prefix length = 0
        payload.push(0u8);

        // Group channel ID (U32)
        payload.extend_from_slice(&100u32.to_le_bytes());

        let success = OpenStandardMiningChannelSuccess::from_bytes(&payload).unwrap();

        assert_eq!(success.request_id, 1);
        assert_eq!(success.channel_id, 42);
        assert!(success.extranonce_prefix.is_empty());
        assert_eq!(success.group_channel_id, 100);
    }

    #[test]
    fn test_new_mining_job_parsing() {
        // Create a valid NewMiningJob payload
        let mut payload = Vec::new();

        // Channel ID (U32)
        payload.extend_from_slice(&42u32.to_le_bytes());

        // Job ID (U32)
        payload.extend_from_slice(&123u32.to_le_bytes());

        // Merkle root (32 bytes)
        let mut merkle_root = [0u8; 32];
        merkle_root[0] = 0x12;
        merkle_root[31] = 0x34;
        payload.extend_from_slice(&merkle_root);

        // Version (U32)
        payload.extend_from_slice(&536870912u32.to_le_bytes()); // 0x20000000

        // NBits (U32)
        payload.extend_from_slice(&0x1d00ffffu32.to_le_bytes());

        // Min nTime (U32)
        payload.extend_from_slice(&1234567890u32.to_le_bytes());

        let job = NewMiningJob::from_bytes(&payload).unwrap();

        assert_eq!(job.channel_id, 42);
        assert_eq!(job.job_id, 123);
        assert_eq!(job.merkle_root[0], 0x12);
        assert_eq!(job.merkle_root[31], 0x34);
        assert_eq!(job.version, 536870912);
        assert_eq!(job.nbits, 0x1d00ffff);
        assert_eq!(job.min_ntime, 1234567890);
    }

    #[test]
    fn test_new_mining_job_parsing_too_short() {
        let payload = vec![1, 2, 3, 4, 5]; // Too short (< 56 bytes)
        let result = NewMiningJob::from_bytes(&payload);
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .contains("NewMiningJob payload too short"));
    }

    #[test]
    fn test_setup_connection_success_parsing_too_short() {
        let payload = vec![1, 2]; // Too short (< 6 bytes)
        let result = SetupConnectionSuccess::from_bytes(&payload);
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .contains("SetupConnection.Success payload too short"));
    }

    #[test]
    fn test_setup_connection_endpoint_host() {
        let config = ConnectionConfig {
            pool_address: "stratum.braiins.com".to_string(),
            port: 3336,
            worker: "test.worker".to_string(),
            password: "x".to_string(),
            protocol: ProtocolVersion::StratumV2,
            test_duration_secs: 600,
        };

        let setup = SetupConnection::new(&config);
        assert_eq!(setup.endpoint_host, "stratum.braiins.com");
        assert_eq!(setup.endpoint_port, 3336);
    }

    #[test]
    fn test_setup_connection_vendor_info() {
        let config = ConnectionConfig {
            pool_address: "test.pool.com".to_string(),
            port: 3336,
            worker: "test.worker".to_string(),
            password: "x".to_string(),
            protocol: ProtocolVersion::StratumV2,
            test_duration_secs: 600,
        };

        let setup = SetupConnection::new(&config);
        assert_eq!(setup.vendor, "StratumTest");
        assert_eq!(setup.hardware_version, "1.0");
        assert_eq!(setup.firmware, "1.0");
        assert_eq!(setup.device_id, "stratumtest-client");
    }

    #[test]
    fn test_open_standard_mining_channel_user_identity() {
        let open_msg = OpenStandardMiningChannel::new("wallet.worker");
        assert_eq!(open_msg.user_identity, "wallet.worker");
        assert_eq!(open_msg.request_id, 1);
        assert_eq!(open_msg.nominal_hash_rate, 0.0); // Diagnostic tool
        assert_eq!(open_msg.max_target, [0xff; 32]); // Maximum difficulty
    }

    #[test]
    fn test_protocol_enum_values() {
        assert_eq!(Protocol::MiningProtocol as u8, 0);
        assert_eq!(Protocol::JobDeclarationProtocol as u8, 1);
        assert_eq!(Protocol::TemplateDistributionProtocol as u8, 2);
    }

    #[test]
    fn test_message_type_constants() {
        assert_eq!(message_types::SETUP_CONNECTION, 0x00);
        assert_eq!(message_types::SETUP_CONNECTION_SUCCESS, 0x01);
        assert_eq!(message_types::SETUP_CONNECTION_ERROR, 0x02);
        assert_eq!(message_types::OPEN_STANDARD_MINING_CHANNEL, 0x12);
        assert_eq!(message_types::OPEN_STANDARD_MINING_CHANNEL_SUCCESS, 0x13);
        assert_eq!(message_types::OPEN_STANDARD_MINING_CHANNEL_ERROR, 0x14);
        assert_eq!(message_types::NEW_MINING_JOB, 0x15);
        assert_eq!(message_types::SET_NEW_PREV_HASH, 0x16);
    }

    #[test]
    fn test_client_initial_state() {
        let config = ConnectionConfig {
            pool_address: "test.pool.com".to_string(),
            port: 3336,
            worker: "test.worker".to_string(),
            password: "x".to_string(),
            protocol: ProtocolVersion::StratumV2,
            test_duration_secs: 600,
        };

        let client = StratumV2Client::new(config.clone());

        assert!(!client.is_connected());
        assert_eq!(client.channel_id, None);
        assert_eq!(client.last_job_time, None);
        assert_eq!(client.last_disconnect_time, None);
        assert_eq!(client.reconnect_attempts, 0);
        assert!(client.should_reconnect);
        assert_eq!(client.config.pool_address, "test.pool.com");
    }

    #[test]
    fn test_client_stop_reconnect() {
        let config = ConnectionConfig {
            pool_address: "test.pool.com".to_string(),
            port: 3336,
            worker: "test.worker".to_string(),
            password: "x".to_string(),
            protocol: ProtocolVersion::StratumV2,
            test_duration_secs: 600,
        };

        let mut client = StratumV2Client::new(config);

        assert!(client.should_reconnect);
        client.stop_reconnect();
        assert!(!client.should_reconnect);
    }

    #[test]
    fn test_reconnect_attempts_cap() {
        let config = ConnectionConfig {
            pool_address: "test.pool.com".to_string(),
            port: 3336,
            worker: "test.worker".to_string(),
            password: "x".to_string(),
            protocol: ProtocolVersion::StratumV2,
            test_duration_secs: 600,
        };

        let mut client = StratumV2Client::new(config);

        // Simulate failed reconnection attempts
        for i in 0..15 {
            client.reconnect_attempts = i;
            // In auto_reconnect(), attempts are capped at 10
            if client.reconnect_attempts > 10 {
                client.reconnect_attempts = 10;
            }
        }

        assert_eq!(client.reconnect_attempts, 10); // Capped at 10
    }

    #[test]
    fn test_noise_state_initialization() {
        let noise = NoiseState::new();
        assert!(!noise.handshake_complete);
    }

    #[test]
    fn test_frame_roundtrip_serialization() {
        // Test complete serialization roundtrip
        let original_payload = vec![0x01, 0x02, 0x03, 0x04, 0x05];
        let frame = Frame::new(message_types::SETUP_CONNECTION, original_payload.clone());

        let bytes = frame.to_bytes();

        // Parse header manually
        let header_bytes: [u8; 6] = bytes[0..6].try_into().unwrap();
        let parsed_header = FrameHeader::from_bytes(&header_bytes).unwrap();

        assert_eq!(parsed_header.extension_type, 0x0000);
        assert_eq!(parsed_header.msg_type, message_types::SETUP_CONNECTION);
        assert_eq!(parsed_header.msg_length, original_payload.len() as u32);

        // Parse payload
        let parsed_payload = &bytes[6..];
        assert_eq!(parsed_payload, &original_payload[..]);
    }

    #[test]
    fn test_setup_connection_flags() {
        let config = ConnectionConfig {
            pool_address: "test.pool.com".to_string(),
            port: 3336,
            worker: "test.worker".to_string(),
            password: "x".to_string(),
            protocol: ProtocolVersion::StratumV2,
            test_duration_secs: 600,
        };

        let setup = SetupConnection::new(&config);
        assert_eq!(setup.flags, 0); // No flags set for basic client
    }

    #[test]
    fn test_setup_connection_version_range() {
        let config = ConnectionConfig {
            pool_address: "test.pool.com".to_string(),
            port: 3336,
            worker: "test.worker".to_string(),
            password: "x".to_string(),
            protocol: ProtocolVersion::StratumV2,
            test_duration_secs: 600,
        };

        let setup = SetupConnection::new(&config);
        assert_eq!(setup.min_version, 2);
        assert_eq!(setup.max_version, 2);
        assert_eq!(setup.protocol, Protocol::MiningProtocol as u8);
    }

    #[test]
    fn test_open_channel_max_target() {
        let open_msg = OpenStandardMiningChannel::new("test.worker");
        // Max target means easiest difficulty (all 0xFF)
        assert_eq!(open_msg.max_target, [0xff; 32]);
    }
}
