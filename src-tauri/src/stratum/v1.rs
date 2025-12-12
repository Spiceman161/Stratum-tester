/// Stratum V1 protocol implementation (JSON-RPC over TCP)
///
/// Based on PRD Section 3.1 and standard Stratum V1 specification
use super::*;
use serde_json::{json, Value};
use std::sync::Arc;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;
use tokio::sync::Mutex;
use tokio::time::Instant;

/// Stratum V1 client with full JSON-RPC implementation
pub struct StratumV1Client {
    config: ConnectionConfig,
    connection: Option<Arc<Mutex<Connection>>>,
    request_id: std::sync::atomic::AtomicU64,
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
        }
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
        let authorized = self
            .authorize(&worker, &password)
            .await?;

        if !authorized {
            return Err("Authorization failed".to_string());
        }

        Ok(())
    }

    async fn disconnect(&mut self) -> Result<(), String> {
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
}
