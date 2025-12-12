/// Stratum V1 protocol implementation (JSON-RPC over TCP)
///
/// Based on PRD Section 3.1 and standard Stratum V1 specification
use super::*;
use chrono::{DateTime, Utc};
use serde_json::{json, Value};
use std::sync::Arc;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;
use tokio::sync::Mutex;
use tokio::time::{Duration, Instant};

/// Stratum V1 client with full JSON-RPC implementation
pub struct StratumV1Client {
    config: ConnectionConfig,
    connection: Option<Arc<Mutex<Connection>>>,
    request_id: std::sync::atomic::AtomicU64,

    // Auto-reconnect tracking (PRD Section 3.6)
    last_disconnect_time: Option<DateTime<Utc>>,
    reconnect_attempts: u32,
    should_reconnect: bool,
}

struct Connection {
    reader: BufReader<tokio::net::tcp::OwnedReadHalf>,
    writer: tokio::net::tcp::OwnedWriteHalf,
}

impl StratumV1Client {
    pub fn new(config: ConnectionConfig) -> Self {
        Self {
            config,
            connection: None,
            request_id: std::sync::atomic::AtomicU64::new(1),
            last_disconnect_time: None,
            reconnect_attempts: 0,
            should_reconnect: true,
        }
    }

    /// Calculate exponential backoff delay for reconnection
    /// PRD Section 3.6: 1s → 2s → 4s → 8s → 16s → max 60s
    fn get_reconnect_delay(&self) -> Duration {
        let base_delay_secs = 1u64;
        let max_delay_secs = 60u64;

        let delay = base_delay_secs * (2u64.pow(self.reconnect_attempts));
        let capped_delay = delay.min(max_delay_secs);

        Duration::from_secs(capped_delay)
    }

    /// Auto-reconnect with exponential backoff
    /// PRD Section 3.6: Auto-reconnect logic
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

                    // Calculate duration offline if last disconnect time is known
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

                    // Cap at reasonable limit to prevent overflow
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

    /// Handle client.reconnect command from pool (PRD Section 3.6)
    /// Returns Some((host, port, wait_time)) if reconnect requested, None otherwise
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
                            .get(0)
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
        self.request_id
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    }

    /// Send JSON-RPC request and return raw response
    async fn send_request(&mut self, method: &str, params: Value) -> Result<Value, String> {
        let conn = self.connection.as_ref().ok_or("Not connected")?.clone();

        let request_id = self.next_id();
        let request = json!({
            "id": request_id,
            "method": method,
            "params": params
        });

        let request_str = serde_json::to_string(&request)
            .map_err(|e| format!("Failed to serialize request: {}", e))?;

        // Send request
        let mut conn_guard = conn.lock().await;
        conn_guard
            .writer
            .write_all(format!("{}\n", request_str).as_bytes())
            .await
            .map_err(|e| format!("Failed to send request: {}", e))?;

        conn_guard
            .writer
            .flush()
            .await
            .map_err(|e| format!("Failed to flush: {}", e))?;

        // Read response
        let mut response_line = String::new();
        conn_guard
            .reader
            .read_line(&mut response_line)
            .await
            .map_err(|e| format!("Failed to read response: {}", e))?;

        drop(conn_guard); // Release lock

        // Parse response
        let response: Value = serde_json::from_str(&response_line)
            .map_err(|e| format!("Failed to parse response: {}", e))?;

        // Check for error
        if let Some(error) = response.get("error") {
            if !error.is_null() {
                return Err(format!("RPC error: {}", error));
            }
        }

        // Return result
        response
            .get("result")
            .cloned()
            .ok_or_else(|| "No result in response".to_string())
    }

    /// Receive mining.notify message (async)
    #[allow(dead_code)]
    pub async fn receive_notify(&mut self) -> Result<Value, String> {
        let conn = self.connection.as_ref().ok_or("Not connected")?.clone();

        let mut conn_guard = conn.lock().await;

        let mut line = String::new();
        conn_guard
            .reader
            .read_line(&mut line)
            .await
            .map_err(|e| format!("Failed to read notify: {}", e))?;

        drop(conn_guard);

        let message: Value =
            serde_json::from_str(&line).map_err(|e| format!("Failed to parse notify: {}", e))?;

        // Check if it's a notification (method without id response)
        if message.get("method").is_some() && message.get("id").is_none() {
            Ok(message)
        } else {
            Err("Not a notification message".to_string())
        }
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
        let reader = BufReader::new(read_half);

        self.connection = Some(Arc::new(Mutex::new(Connection {
            reader,
            writer: write_half,
        })));

        // Perform mining.subscribe
        let subscribe_result = self
            .send_request(
                "mining.subscribe",
                json!([
                    "StratumTest/1.0",
                    null,
                    self.config.pool_address,
                    self.config.port
                ]),
            )
            .await?;

        tracing::debug!("Subscribe result: {:?}", subscribe_result);

        // Perform mining.authorize
        let worker = self.config.worker.clone();
        let password = self.config.password.clone();
        let authorized = self.authorize(&worker, &password).await?;

        if !authorized {
            return Err("Authorization failed".to_string());
        }

        Ok(())
    }

    async fn disconnect(&mut self) -> Result<(), String> {
        // Track disconnect time for duration_offline calculation (PRD Section 3.6)
        self.last_disconnect_time = Some(Utc::now());
        self.connection = None;
        Ok(())
    }

    async fn authorize(&mut self, worker: &str, password: &str) -> Result<bool, String> {
        let result = self
            .send_request("mining.authorize", json!([worker, password]))
            .await?;

        Ok(result.as_bool().unwrap_or(false))
    }

    async fn measure_latency(&mut self) -> Result<f64, String> {
        // Measure latency by sending a simple request and timing the response
        // Use mining.subscribe as a lightweight ping
        let start = Instant::now();

        let _result = self
            .send_request(
                "mining.subscribe",
                json!([
                    "StratumTest/1.0",
                    null,
                    self.config.pool_address,
                    self.config.port
                ]),
            )
            .await?;

        let elapsed = start.elapsed();
        let latency_ms = elapsed.as_secs_f64() * 1000.0;

        Ok(latency_ms)
    }

    fn is_connected(&self) -> bool {
        self.connection.is_some()
    }

    /// Test-only getter for config field
    #[cfg(test)]
    pub fn config(&self) -> &ConnectionConfig {
        &self.config
    }
}
