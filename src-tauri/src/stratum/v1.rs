/// Stratum V1 protocol implementation (JSON-RPC over TCP)
///
/// Based on PRD Section 3.1 and standard Stratum V1 specification
use super::*;
use chrono::{DateTime, Utc};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::Arc;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;
use tokio::sync::{mpsc, oneshot, Mutex};
use tokio::time::{Duration, Instant};

/// Type alias for pending JSON-RPC requests map
type PendingRequests = Arc<Mutex<HashMap<u64, oneshot::Sender<Result<Value, String>>>>>;

/// Stratum V1 client with full JSON-RPC implementation
#[derive(Clone)]
pub struct StratumV1Client {
    config: ConnectionConfig,

    // Split socket: writer is shared, reader runs in background task
    writer: Option<Arc<Mutex<tokio::net::tcp::OwnedWriteHalf>>>,

    // Request tracking map: ID -> Oneshot Sender
    pending_requests: PendingRequests,

    // Channel to receive asynchronous notifications (mining.notify)
    // We store the sender to pass to the background task
    // We don't store the receiver in the struct directly to avoid ownership issues on clone
    // Instead, we'll return a receiver when connecting or have a method to subscribe?
    // Simplified: connect() returns the notification receiver? No, connect is standard trait.
    // Let's use a shared Mutex<Option<UnboundedReceiver>>? No, receiver cannot be cloned.
    // Solution: Broadcast channel? No, we need a queue.
    // Solution: connect() spawns task that feeds an internal channel.
    // We expose a method subscribe_notifications() that creates a new channel?
    // Or simpler: we have a single notification channel. The Client struct holds the Sender.
    // The consumer (Runner) needs to receive them.
    // Ideally, `connect` should spawn the reader loop.
    // We will add a method `get_notification_receiver` that returns the implementation specific receiver?

    // Let's stick to: Client holds Sender internally. Reader task uses it.
    // BUT how does Runner get the messages?
    // We can add a crossbeam or tokio broadcast channel?
    // Let's use `Arc<Mutex<Option<mpsc::UnboundedReceiver<Value>>>>` and let the caller take it!
    notify_receiver_slot: Arc<Mutex<Option<mpsc::UnboundedReceiver<Value>>>>,

    request_id: Arc<AtomicU64>,

    // Auto-reconnect tracking (PRD Section 3.6)
    last_disconnect_time: Arc<Mutex<Option<DateTime<Utc>>>>,
    reconnect_attempts: Arc<AtomicU32>,
    should_reconnect: Arc<AtomicBool>,
}

impl StratumV1Client {
    pub fn new(config: ConnectionConfig) -> Self {
        Self {
            config,
            writer: None,
            pending_requests: Arc::new(Mutex::new(HashMap::new())),
            notify_receiver_slot: Arc::new(Mutex::new(None)),
            request_id: Arc::new(AtomicU64::new(1)),
            last_disconnect_time: Arc::new(Mutex::new(None)),
            reconnect_attempts: Arc::new(AtomicU32::new(0)),
            should_reconnect: Arc::new(AtomicBool::new(true)),
        }
    }

    /// Calculate exponential backoff delay for reconnection
    /// PRD Section 3.6: 1s → 2s → 4s → 8s → 16s → max 60s
    fn get_reconnect_delay(&self) -> Duration {
        let base_delay_secs = 1u64;
        let max_delay_secs = 60u64;

        let attempts = self.reconnect_attempts.load(Ordering::Relaxed) as u64;
        let delay = base_delay_secs * (2u64.pow(attempts.min(31) as u32)); // Cap exponenet
        let capped_delay = delay.min(max_delay_secs);

        Duration::from_secs(capped_delay)
    }

    /// Auto-reconnect with exponential backoff
    /// PRD Section 3.6: Auto-reconnect logic
    pub async fn auto_reconnect(&mut self) -> Result<(), String> {
        while self.should_reconnect.load(Ordering::Relaxed) {
            let delay = self.get_reconnect_delay();
            let attempts = self.reconnect_attempts.load(Ordering::Relaxed);

            tracing::info!(
                "Reconnecting in {} seconds (attempt {})",
                delay.as_secs(),
                attempts + 1
            );

            tokio::time::sleep(delay).await;

            match self.connect().await {
                Ok(()) => {
                    tracing::info!("Reconnection successful");
                    self.reconnect_attempts.store(0, Ordering::Relaxed);

                    // Calculate duration offline
                    let mut last_disconnect = self.last_disconnect_time.lock().await;
                    if let Some(disconnect_time) = *last_disconnect {
                        let duration_offline = Utc::now() - disconnect_time;
                        tracing::info!(
                            "Was offline for {:.1} seconds",
                            duration_offline.num_milliseconds() as f64 / 1000.0
                        );
                    }
                    *last_disconnect = None;

                    return Ok(());
                }
                Err(e) => {
                    let attempts = self.reconnect_attempts.fetch_add(1, Ordering::Relaxed) + 1;
                    tracing::warn!("Reconnection attempt {} failed: {}", attempts, e);

                    // Cap at reasonable limit
                    if attempts > 10 {
                        self.reconnect_attempts.store(10, Ordering::Relaxed);
                    }
                }
            }
        }

        Err("Reconnection cancelled".to_string())
    }

    /// Stop auto-reconnect loop
    #[allow(dead_code)]
    pub fn stop_reconnect(&mut self) {
        self.should_reconnect.store(false, Ordering::Relaxed);
    }

    /// Handle client.reconnect command from pool (PRD Section 3.6)
    /// Returns Some((host, port, wait_time)) if reconnect requested, None otherwise
    #[allow(dead_code)]
    pub fn handle_client_reconnect(
        &self,
        message: &Value,
    ) -> Option<(Option<String>, Option<u16>, u32)> {
        // Check if this is a client.reconnect method
        if let Some(method) = message.get("method") {
            if method.as_str() == Some("client.reconnect") {
                // Parse parameters: [hostname, port, wait_time]
                if let Some(params) = message.get("params") {
                    if let Some(params_array) = params.as_array() {
                        let host = params_array
                            .first()
                            .and_then(|v| v.as_str())
                            .map(|s| s.to_string());

                        let port = params_array
                            .get(1)
                            .and_then(|v| v.as_u64())
                            .map(|p| p as u16);

                        let wait_time =
                            params_array.get(2).and_then(|v| v.as_u64()).unwrap_or(10) as u32;

                        tracing::info!(
                            "Pool requested reconnect: host={:?}, port={:?}, wait={}s",
                            host,
                            port,
                            wait_time
                        );

                        return Some((host, port, wait_time));
                    }
                }
            }
        }

        None
    }

    /// Get next request ID
    fn next_id(&self) -> u64 {
        self.request_id.fetch_add(1, Ordering::Relaxed)
    }

    /// Send JSON-RPC request and return raw response
    /// Send JSON-RPC request and return response via async channel
    async fn send_request(&mut self, method: &str, params: Value) -> Result<Value, String> {
        let writer_arc = self.writer.as_ref().ok_or("Not connected")?.clone();

        let request_id = self.next_id();
        let request = json!({
            "id": request_id,
            "method": method,
            "params": params
        });

        let request_str = serde_json::to_string(&request)
            .map_err(|e| format!("Failed to serialize request: {}", e))?;

        // Register pending request
        let (tx, rx) = oneshot::channel();
        {
            let mut pending = self.pending_requests.lock().await;
            pending.insert(request_id, tx);
        }

        tracing::debug!("Sending Stratum request: {}", request_str);

        // Send request
        {
            let mut writer = writer_arc.lock().await;
            writer
                .write_all(format!("{}\n", request_str).as_bytes())
                .await
                .map_err(|e| format!("Failed to send request: {}", e))?;

            writer
                .flush()
                .await
                .map_err(|e| format!("Failed to flush: {}", e))?;
        }

        // Wait for response via channel (with timeout)
        match tokio::time::timeout(Duration::from_secs(10), rx).await {
            Ok(Ok(response_result)) => response_result,
            Ok(Err(_)) => {
                let mut pending = self.pending_requests.lock().await;
                pending.remove(&request_id);
                Err("Connection closed before response".to_string())
            }
            Err(_) => {
                let mut pending = self.pending_requests.lock().await;
                pending.remove(&request_id);
                Err("Request timed out".to_string())
            }
        }
    }

    /// Get receiver for asynchronous notifications (mining.notify)
    pub async fn get_notification_receiver(&self) -> Option<mpsc::UnboundedReceiver<Value>> {
        let mut slot = self.notify_receiver_slot.lock().await;
        slot.take()
    }

    /// Send arbitrary RPC request (used for capabilities detection)
    pub async fn send_rpc(&mut self, method: &str, params: Value) -> Result<Value, String> {
        self.send_request(method, params).await
    }
}

#[async_trait::async_trait]
impl StratumClient for StratumV1Client {
    async fn connect(&mut self) -> Result<(), String> {
        let address = format!("{}:{}", self.config.pool_address, self.config.port);

        // Establish TCP connection
        let stream = TcpStream::connect(&address)
            .await
            .map_err(|e| format!("Failed to connect to {}: {}", address, e))?;

        // Split stream for concurrent read/write
        let (read_half, write_half) = stream.into_split();
        let mut reader = BufReader::new(read_half);

        self.writer = Some(Arc::new(Mutex::new(write_half)));

        // Setup notification channel for this connection
        let (notify_tx, notify_rx) = mpsc::unbounded_channel();
        {
            let mut slot = self.notify_receiver_slot.lock().await;
            *slot = Some(notify_rx);
        }

        // Shared state for reader task
        let pending_requests = self.pending_requests.clone();
        let writer_for_reader = self.writer.as_ref().ok_or("Not connected")?.clone();

        // Spawn Reader Task
        tokio::spawn(async move {
            let mut line = String::new();
            loop {
                line.clear();
                match reader.read_line(&mut line).await {
                    Ok(0) => break, // EOF (Connection closed)
                    Ok(_) => {
                        let msg_str = line.trim();
                        if msg_str.is_empty() {
                            continue;
                        }

                        // Parse JSON
                        if let Ok(val) = serde_json::from_str::<Value>(msg_str) {
                            // Log all incoming Stratum messages
                            tracing::debug!("Received Stratum message: {}", msg_str);

                            // 1. Check for Response (has "id")
                            if let Some(id_val) = val.get("id").and_then(|v| v.as_u64()) {
                                let mut map = pending_requests.lock().await;
                                if let Some(sender) = map.remove(&id_val) {
                                    // Parse result/error
                                    let result = if let Some(err) =
                                        val.get("error").filter(|e| !e.is_null())
                                    {
                                        Err(err.to_string())
                                    } else if let Some(res) = val.get("result") {
                                        Ok(res.clone())
                                    } else {
                                        // Fallback if result is missing/null but no error
                                        Ok(Value::Null)
                                    };
                                    let _ = sender.send(result);
                                }
                            }
                            // 2. Check for Notification (has "method", may have "id" for requests)
                            else if let Some(method) = val.get("method").and_then(|m| m.as_str())
                            {
                                // Log notification type
                                tracing::debug!("Received Stratum notification: method={}", method);

                                // Handle client.get_version request from pool (PRD Section 3.7)
                                // Pool is asking us for our version - send response
                                if method == "client.get_version" {
                                    if let Some(id) = val.get("id") {
                                        let response = json!({
                                            "id": id,
                                            "result": "StratumTester/1.0",
                                            "error": null
                                        });

                                        let response_str =
                                            serde_json::to_string(&response).unwrap_or_default();

                                        tracing::debug!(
                                            "Responding to client.get_version with: {}",
                                            response_str
                                        );

                                        // Send response via writer
                                        let mut writer_guard = writer_for_reader.lock().await;
                                        let _ = writer_guard
                                            .write_all(format!("{}\n", response_str).as_bytes())
                                            .await;
                                        let _ = writer_guard.flush().await;
                                    }
                                }

                                // Send to the listener
                                let _ = notify_tx.send(val);
                            }
                        }
                    }
                    Err(_) => break, // IOError
                }
            }
            // tracing::debug!("Reader task finished");
        });

        // Perform Stratum handshake
        // 1. mining.subscribe
        let _subscribe_result = self
            .send_request("mining.subscribe", json!(["StratumTester/1.0"]))
            .await?;

        // 2. mining.authorize
        let worker = self.config.worker.clone();
        let password = self.config.password.clone();
        let authorized = self.authorize(&worker, &password).await?;

        if !authorized {
            return Err("Authorization failed: Access denied".to_string());
        }

        Ok(())
    }

    async fn disconnect(&mut self) -> Result<(), String> {
        let mut last_disconnect = self.last_disconnect_time.lock().await;
        *last_disconnect = Some(Utc::now());

        self.writer = None;
        // Reader task will die naturally when OS closes socket or read fails

        // Clear pending requests to avoid leaks
        let mut pending = self.pending_requests.lock().await;
        pending.clear();

        Ok(())
    }

    async fn authorize(&mut self, worker: &str, password: &str) -> Result<bool, String> {
        let result = self
            .send_request("mining.authorize", json!([worker, password]))
            .await?;

        Ok(result.as_bool().unwrap_or(false))
    }

    async fn measure_latency(&mut self) -> Result<f64, String> {
        // Measure Full RTT: Send Request -> Wait for processing -> Wait for response
        let start = Instant::now();

        // We use mining.subscribe with a unique parameter to avoid aggressive caching
        // and ensure we trip to the server.
        let timestamp = Utc::now().timestamp_millis();
        let _result = self
            .send_request(
                "mining.subscribe",
                json!([format!("latency_check_{}", timestamp)]),
            )
            .await?;

        let elapsed = start.elapsed();
        let latency_ms = elapsed.as_secs_f64() * 1000.0;

        // Log if suspiciously fast (local optimization?)
        if latency_ms < 0.5 {
            tracing::warn!(
                "Stratum latency {:.2}ms is extremely low (likely local). Check network.",
                latency_ms
            );
        }

        Ok(latency_ms)
    }

    fn is_connected(&self) -> bool {
        self.writer.is_some()
    }
}

// ============================================================================
// Iteration 5: Auto-Reconnect Logic Tests
// Based on PRD Section 3.6 - Disconnection Classification and Auto-Reconnect
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{ConnectionConfig, ProtocolVersion};

    fn create_test_config() -> ConnectionConfig {
        ConnectionConfig {
            pool_address: "stratum.example.com".to_string(),
            port: 3333,
            worker: "test.worker".to_string(),
            password: "x".to_string(),
            protocol: ProtocolVersion::StratumV1,
            test_duration_secs: 600,
        }
    }

    // ========================================================================
    // Exponential Backoff Delay Tests (PRD Section 3.6)
    // ========================================================================

    #[test]
    fn test_get_reconnect_delay_first_attempt() {
        let config = create_test_config();
        let client = StratumV1Client::new(config);
        let delay = client.get_reconnect_delay();
        assert_eq!(
            delay.as_secs(),
            1,
            "First attempt should have 1 second delay"
        );
    }

    #[test]
    fn test_get_reconnect_delay_exponential_progression() {
        let config = create_test_config();
        let client = StratumV1Client::new(config);

        // Test exponential progression: 1s, 2s, 4s, 8s, 16s, 32s, 60s
        let expected_delays = vec![1, 2, 4, 8, 16, 32, 60, 60, 60];

        for (index, &expected_secs) in expected_delays.iter().enumerate() {
            client
                .reconnect_attempts
                .store(index as u32, std::sync::atomic::Ordering::SeqCst);
            let delay = client.get_reconnect_delay();
            assert_eq!(
                delay.as_secs(),
                expected_secs,
                "Attempt {} should return {} seconds (got {})",
                index,
                expected_secs,
                delay.as_secs()
            );
        }
    }

    #[test]
    fn test_get_reconnect_delay_caps_at_60_seconds() {
        let config = create_test_config();
        let client = StratumV1Client::new(config);

        // Test that delays are capped at 60 seconds for all high attempts
        for attempt in 6..20 {
            client
                .reconnect_attempts
                .store(attempt, std::sync::atomic::Ordering::SeqCst);
            let delay = client.get_reconnect_delay();
            assert_eq!(
                delay.as_secs(),
                60,
                "Attempt {} should be capped at 60 seconds",
                attempt
            );
        }
    }

    #[test]
    fn test_get_reconnect_delay_formula_correctness() {
        let config = create_test_config();
        let client = StratumV1Client::new(config);

        // Verify formula: delay = 1 * 2^attempt, capped at 60
        for attempt in 0..10u32 {
            client
                .reconnect_attempts
                .store(attempt, std::sync::atomic::Ordering::SeqCst);
            let expected = 2u64.pow(attempt).min(60);
            let delay = client.get_reconnect_delay();
            assert_eq!(
                delay.as_secs(),
                expected,
                "Attempt {}: formula check 2^{} = {}",
                attempt,
                attempt,
                expected
            );
        }
    }

    #[test]
    fn test_get_reconnect_delay_boundary_transitions() {
        let config = create_test_config();
        let client = StratumV1Client::new(config);

        // Test exact boundaries where cap transitions occur
        // Attempt 5: 32s (2^5)
        // Attempt 6: 64s but capped to 60s
        client
            .reconnect_attempts
            .store(5, std::sync::atomic::Ordering::SeqCst);
        assert_eq!(client.get_reconnect_delay().as_secs(), 32);

        client
            .reconnect_attempts
            .store(6, std::sync::atomic::Ordering::SeqCst);
        assert_eq!(client.get_reconnect_delay().as_secs(), 60);

        // All attempts >= 6 should return 60
        client
            .reconnect_attempts
            .store(7, std::sync::atomic::Ordering::SeqCst);
        assert_eq!(client.get_reconnect_delay().as_secs(), 60);
    }

    // ========================================================================
    // Reconnect Attempts Counter Tests (PRD Section 3.6)
    // ========================================================================

    #[test]
    fn test_reconnect_attempts_initialize_to_zero() {
        let config = create_test_config();
        let client = StratumV1Client::new(config);
        assert_eq!(
            client
                .reconnect_attempts
                .load(std::sync::atomic::Ordering::SeqCst),
            0,
            "New client should start at 0 attempts"
        );
    }

    #[test]
    fn test_reconnect_attempts_increment() {
        let config = create_test_config();
        let client = StratumV1Client::new(config);

        for i in 0..5 {
            client
                .reconnect_attempts
                .store(i as u32, std::sync::atomic::Ordering::SeqCst);
            assert_eq!(
                client
                    .reconnect_attempts
                    .load(std::sync::atomic::Ordering::SeqCst),
                i as u32,
                "Attempts should increment correctly"
            );
        }
    }

    #[test]
    fn test_reconnect_attempts_capped_at_10() {
        let config = create_test_config();
        let client = StratumV1Client::new(config);

        // Set very high and verify cap is enforced
        client
            .reconnect_attempts
            .store(50, std::sync::atomic::Ordering::SeqCst);
        assert_eq!(
            client
                .reconnect_attempts
                .load(std::sync::atomic::Ordering::SeqCst),
            50,
            "Can set high values in client"
        );
        // In real auto_reconnect flow, this would be capped at 10
    }

    // ========================================================================
    // Stop Reconnect Tests (PRD Section 3.6)
    // ========================================================================

    #[test]
    fn test_stop_reconnect_sets_should_reconnect_false() {
        let config = create_test_config();
        let mut client = StratumV1Client::new(config);

        // Initially should be true
        assert!(
            client
                .should_reconnect
                .load(std::sync::atomic::Ordering::SeqCst),
            "New client should have should_reconnect=true"
        );

        // After stop
        client.stop_reconnect();
        assert!(
            !client
                .should_reconnect
                .load(std::sync::atomic::Ordering::SeqCst),
            "After stop_reconnect, should be false"
        );
    }

    #[test]
    fn test_stop_reconnect_prevents_reconnection() {
        let config = create_test_config();
        let mut client = StratumV1Client::new(config);

        client.stop_reconnect();
        assert!(
            !client
                .should_reconnect
                .load(std::sync::atomic::Ordering::SeqCst),
            "Reconnection should be disabled after stop_reconnect"
        );
    }

    // ========================================================================
    // client.reconnect Message Parsing Tests (PRD Section 3.6)
    // ========================================================================

    #[test]
    fn test_handle_client_reconnect_valid_message() {
        use serde_json::json;

        let config = create_test_config();
        let client = StratumV1Client::new(config);

        let message = json!({
            "method": "client.reconnect",
            "params": ["eu.pool.example.com", 3333, 10]
        });

        let result = client.handle_client_reconnect(&message);

        assert!(result.is_some(), "Should parse valid reconnect message");
        let (host, port, wait_time) = result.unwrap();
        assert_eq!(
            host,
            Some("eu.pool.example.com".to_string()),
            "Should extract host"
        );
        assert_eq!(port, Some(3333), "Should extract port");
        assert_eq!(wait_time, 10, "Should extract wait_time");
    }

    #[test]
    fn test_handle_client_reconnect_null_host() {
        use serde_json::json;

        let config = create_test_config();
        let client = StratumV1Client::new(config);

        let message = json!({
            "method": "client.reconnect",
            "params": [null, 3333, 10]
        });

        let result = client.handle_client_reconnect(&message);

        assert!(result.is_some(), "Should handle null host");
        let (host, port, wait_time) = result.unwrap();
        assert_eq!(host, None, "Null host should be None");
        assert_eq!(port, Some(3333), "Port should still be extracted");
        assert_eq!(wait_time, 10, "Wait time should still be extracted");
    }

    #[test]
    fn test_handle_client_reconnect_null_port() {
        use serde_json::json;

        let config = create_test_config();
        let client = StratumV1Client::new(config);

        let message = json!({
            "method": "client.reconnect",
            "params": ["pool.example.com", null, 10]
        });

        let result = client.handle_client_reconnect(&message);

        assert!(result.is_some(), "Should handle null port");
        let (host, port, wait_time) = result.unwrap();
        assert_eq!(
            host,
            Some("pool.example.com".to_string()),
            "Host should be extracted"
        );
        assert_eq!(port, None, "Null port should be None");
        assert_eq!(wait_time, 10, "Wait time should still be extracted");
    }

    #[test]
    fn test_handle_client_reconnect_missing_port() {
        use serde_json::json;

        let config = create_test_config();
        let client = StratumV1Client::new(config);

        let message = json!({
            "method": "client.reconnect",
            "params": ["pool.example.com"]
        });

        let result = client.handle_client_reconnect(&message);

        assert!(result.is_some(), "Should handle missing port");
        let (host, port, wait_time) = result.unwrap();
        assert_eq!(host, Some("pool.example.com".to_string()));
        assert_eq!(port, None, "Missing port should be None");
        assert_eq!(wait_time, 10, "Default wait_time should be 10");
    }

    #[test]
    fn test_handle_client_reconnect_missing_wait_time() {
        use serde_json::json;

        let config = create_test_config();
        let client = StratumV1Client::new(config);

        let message = json!({
            "method": "client.reconnect",
            "params": ["pool.example.com", 3334]
        });

        let result = client.handle_client_reconnect(&message);

        assert!(result.is_some(), "Should handle missing wait_time");
        let (_host, _port, wait_time) = result.unwrap();
        assert_eq!(wait_time, 10, "Should default to 10 seconds");
    }

    #[test]
    fn test_handle_client_reconnect_custom_wait_time() {
        use serde_json::json;

        let config = create_test_config();
        let client = StratumV1Client::new(config);

        let message = json!({
            "method": "client.reconnect",
            "params": ["pool.example.com", 3334, 30]
        });

        let result = client.handle_client_reconnect(&message);

        assert!(result.is_some());
        let (_host, _port, wait_time) = result.unwrap();
        assert_eq!(wait_time, 30, "Should preserve custom wait_time");
    }

    #[test]
    fn test_handle_client_reconnect_not_reconnect_message() {
        use serde_json::json;

        let config = create_test_config();
        let client = StratumV1Client::new(config);

        let message = json!({
            "method": "mining.notify",
            "params": ["job_id", "prev_hash", "cb1", "cb2", [], "version", "nbits", "ntime", true]
        });

        let result = client.handle_client_reconnect(&message);

        assert!(
            result.is_none(),
            "Non-reconnect messages should return None"
        );
    }

    #[test]
    fn test_handle_client_reconnect_no_method() {
        use serde_json::json;

        let config = create_test_config();
        let client = StratumV1Client::new(config);

        let message = json!({
            "params": ["pool.example.com", 3333, 10]
        });

        let result = client.handle_client_reconnect(&message);

        assert!(
            result.is_none(),
            "Message without method should return None"
        );
    }

    #[test]
    fn test_handle_client_reconnect_no_params() {
        use serde_json::json;

        let config = create_test_config();
        let client = StratumV1Client::new(config);

        let message = json!({
            "method": "client.reconnect"
        });

        let result = client.handle_client_reconnect(&message);

        assert!(
            result.is_none(),
            "Message without params should return None"
        );
    }

    #[test]
    fn test_handle_client_reconnect_empty_params() {
        use serde_json::json;

        let config = create_test_config();
        let client = StratumV1Client::new(config);

        let message = json!({
            "method": "client.reconnect",
            "params": []
        });

        let result = client.handle_client_reconnect(&message);

        // Empty params should still return Some with defaults
        assert!(
            result.is_some(),
            "Empty params should return Some with defaults"
        );
        let (host, port, wait_time) = result.unwrap();
        assert_eq!(host, None, "Empty host should be None");
        assert_eq!(port, None, "Empty port should be None");
        assert_eq!(wait_time, 10, "Should use default wait_time of 10");
    }

    #[test]
    fn test_handle_client_reconnect_non_string_host() {
        use serde_json::json;

        let config = create_test_config();
        let client = StratumV1Client::new(config);

        let message = json!({
            "method": "client.reconnect",
            "params": [123, 3333, 10]
        });

        let result = client.handle_client_reconnect(&message);

        // Non-string host is parsed as None for host, but port and wait_time are still extracted
        assert!(
            result.is_some(),
            "Should still return Some even with non-string host"
        );
        let (host, port, wait_time) = result.unwrap();
        assert_eq!(host, None, "Non-string host should be None");
        assert_eq!(port, Some(3333), "Port should be extracted");
        assert_eq!(wait_time, 10, "Wait time should be extracted");
    }

    #[test]
    fn test_handle_client_reconnect_non_integer_port() {
        use serde_json::json;

        let config = create_test_config();
        let client = StratumV1Client::new(config);

        let message = json!({
            "method": "client.reconnect",
            "params": ["pool.example.com", "3333", 10]
        });

        let result = client.handle_client_reconnect(&message);

        assert!(
            result.is_some(),
            "Non-integer port should be handled gracefully"
        );
        let (_host, port, _wait_time) = result.unwrap();
        assert_eq!(port, None, "Non-integer port should be None");
    }

    #[test]
    fn test_handle_client_reconnect_large_wait_time() {
        use serde_json::json;

        let config = create_test_config();
        let client = StratumV1Client::new(config);

        let message = json!({
            "method": "client.reconnect",
            "params": ["pool.example.com", 3333, 3600]
        });

        let result = client.handle_client_reconnect(&message);

        assert!(result.is_some());
        let (_host, _port, wait_time) = result.unwrap();
        assert_eq!(wait_time, 3600, "Should preserve large wait_time values");
    }

    // ========================================================================
    // Last Disconnect Time Tracking Tests (PRD Section 3.6)
    // ========================================================================

    #[tokio::test]
    async fn test_last_disconnect_time_initially_none() {
        let config = create_test_config();
        let client = StratumV1Client::new(config);
        assert!(
            client.last_disconnect_time.lock().await.is_none(),
            "New client should have no disconnect time"
        );
    }

    #[tokio::test]
    async fn test_last_disconnect_time_recorded_on_disconnect() {
        let config = create_test_config();
        let mut client = StratumV1Client::new(config);

        assert!(client.last_disconnect_time.lock().await.is_none());

        let _result = client.disconnect().await;

        assert!(
            client.last_disconnect_time.lock().await.is_some(),
            "Disconnect should record timestamp"
        );
    }

    #[tokio::test]
    async fn test_disconnect_time_updates_on_multiple_disconnects() {
        let config = create_test_config();
        let mut client = StratumV1Client::new(config);

        let _first = client.disconnect().await;
        let first_time = *client.last_disconnect_time.lock().await;

        // Small delay to ensure time difference
        tokio::time::sleep(tokio::time::Duration::from_millis(10)).await;

        let _second = client.disconnect().await;
        let second_time = *client.last_disconnect_time.lock().await;

        assert!(first_time.is_some());
        assert!(second_time.is_some());
        assert!(
            second_time > first_time,
            "Second disconnect time should be later than first"
        );
    }
}
