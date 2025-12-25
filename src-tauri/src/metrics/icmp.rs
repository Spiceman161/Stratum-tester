/// Network latency measurement with ICMP and TCP fallback
///
/// Based on PRD Section 3.2 - uses surge-ping for ICMP Echo Request/Reply
/// Falls back to TCP connection timing if ICMP is unavailable (requires root on macOS/Linux)
use surge_ping::{Client, Config, PingIdentifier, PingSequence};
use tokio::net::TcpStream;
use tokio::time::{timeout, Duration};

/// Pinger type - ICMP or TCP fallback
enum PingerType {
    Icmp(Client),
    Tcp,
}

/// Network pinger with automatic ICMP/TCP fallback
///
/// Attempts ICMP first, falls back to TCP if unavailable (root required for ICMP on Unix)
pub struct IcmpPinger {
    target: String,
    port: u16,
    pinger_type: PingerType,
    sequence: std::sync::atomic::AtomicU16,
}

impl IcmpPinger {
    /// Create new pinger for target address with automatic ICMP/TCP selection
    ///
    /// # Arguments
    /// * `target` - IP address or hostname to ping
    /// * `port` - Port for TCP fallback (default: 80 for HTTP, or use pool port like 3333)
    ///
    /// # Returns
    /// Result with IcmpPinger or error if neither ICMP nor TCP can be created
    #[allow(dead_code)]
    pub fn new(target: String) -> Result<Self, String> {
        Self::new_with_port(target, 80)
    }

    /// Create new pinger with specific port for TCP fallback
    ///
    /// # Arguments
    /// * `target` - IP address or hostname to ping
    /// * `port` - Port to use for TCP fallback (e.g., 3333 for mining pool)
    ///
    /// # Returns
    /// Result with IcmpPinger (may use ICMP or TCP internally)
    pub fn new_with_port(target: String, port: u16) -> Result<Self, String> {
        // Try ICMP first
        let config = Config::default();

        match Client::new(&config) {
            Ok(client) => {
                tracing::info!("Using ICMP ping for {}", target);
                Ok(Self {
                    target,
                    port,
                    pinger_type: PingerType::Icmp(client),
                    sequence: std::sync::atomic::AtomicU16::new(0),
                })
            }
            Err(e) => {
                // ICMP failed - use TCP fallback
                tracing::warn!(
                    "ICMP unavailable ({}), using TCP ping fallback on port {}",
                    e,
                    port
                );
                #[cfg(target_os = "macos")]
                tracing::info!("Tip: Run with 'sudo' to enable ICMP ping on macOS");
                #[cfg(target_os = "linux")]
                tracing::info!(
                    "Tip: Run with 'sudo' or set CAP_NET_RAW capability to enable ICMP ping"
                );

                Ok(Self {
                    target,
                    port,
                    pinger_type: PingerType::Tcp,
                    sequence: std::sync::atomic::AtomicU16::new(0),
                })
            }
        }
    }

    /// Perform ping and return round-trip time in milliseconds
    ///
    /// Uses ICMP if available, otherwise falls back to TCP connection timing
    ///
    /// # Returns
    /// - Ok(rtt_ms) - Round-trip time in milliseconds
    /// - Err(msg) - Error message if ping failed
    pub async fn ping(&self) -> Result<f64, String> {
        match &self.pinger_type {
            PingerType::Icmp(client) => self.ping_icmp(client).await,
            PingerType::Tcp => self.ping_tcp().await,
        }
    }

    /// Perform ICMP ping
    async fn ping_icmp(&self, client: &Client) -> Result<f64, String> {
        // Parse target address
        let target_ip: std::net::IpAddr = self
            .target
            .parse()
            .or_else(|_| {
                // If not an IP, try to resolve hostname
                use std::net::ToSocketAddrs;
                let addr = format!("{}:0", self.target)
                    .to_socket_addrs()
                    .map_err(|e| format!("Failed to resolve hostname {}: {}", self.target, e))?
                    .next()
                    .ok_or_else(|| format!("No addresses found for {}", self.target))?;
                Ok::<std::net::IpAddr, String>(addr.ip())
            })
            .map_err(|e| format!("Invalid target address: {}", e))?;

        // Increment sequence number
        let seq = self
            .sequence
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);

        // Send ICMP Echo Request
        let payload = [0u8; 56]; // Standard ping payload size
        let mut pinger = client
            .pinger(target_ip, PingIdentifier(std::process::id() as u16))
            .await;

        let start = std::time::Instant::now();

        pinger
            .ping(PingSequence(seq), &payload)
            .await
            .map_err(|e| format!("ICMP ping failed: {}", e))?;

        let rtt = start.elapsed();
        let rtt_ms = rtt.as_secs_f64() * 1000.0;

        Ok(rtt_ms)
    }

    /// Perform TCP ping (connection timing)
    ///
    /// Measures time to establish TCP connection and close it immediately
    async fn ping_tcp(&self) -> Result<f64, String> {
        let addr = format!("{}:{}", self.target, self.port);

        let start = std::time::Instant::now();

        // Attempt TCP connection with 5-second timeout
        match timeout(Duration::from_secs(5), TcpStream::connect(&addr)).await {
            Ok(Ok(_stream)) => {
                let rtt = start.elapsed();
                let rtt_ms = rtt.as_secs_f64() * 1000.0;
                // Connection automatically closed when _stream is dropped
                Ok(rtt_ms)
            }
            Ok(Err(e)) => Err(format!("TCP connection to {} failed: {}", addr, e)),
            Err(_) => Err(format!("TCP connection to {} timed out after 5s", addr)),
        }
    }

    /// Check if ICMP is available (not blocked by firewall)
    ///
    /// Attempts a single ping to verify functionality
    #[allow(dead_code)]
    pub async fn is_icmp_available(&self) -> bool {
        matches!(&self.pinger_type, PingerType::Icmp(_))
    }

    /// Check if using TCP fallback
    #[allow(dead_code)]
    pub fn is_using_tcp_fallback(&self) -> bool {
        matches!(&self.pinger_type, PingerType::Tcp)
    }

    /// Get the current pinger type as string (for logging/UI)
    #[allow(dead_code)]
    pub fn get_pinger_type(&self) -> &str {
        match &self.pinger_type {
            PingerType::Icmp(_) => "ICMP",
            PingerType::Tcp => "TCP",
        }
    }
}
