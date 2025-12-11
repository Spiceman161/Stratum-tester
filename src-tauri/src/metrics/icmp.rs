/// ICMP pinger for network latency measurement
///
/// Based on PRD Section 3.2 - uses surge-ping for ICMP Echo Request/Reply
use std::time::Duration;
use surge_ping::{Client, Config, PingIdentifier, PingSequence};

pub struct IcmpPinger {
    target: String,
    client: Client,
    sequence: std::sync::atomic::AtomicU16,
}

impl IcmpPinger {
    /// Create new ICMP pinger for target address
    ///
    /// # Arguments
    /// * `target` - IP address or hostname to ping
    ///
    /// # Returns
    /// Result with IcmpPinger or error if ICMP socket cannot be created
    pub fn new(target: String) -> Result<Self, String> {
        // Create ICMP client with 2-second timeout
        let config = Config::builder().timeout(Duration::from_secs(2)).build();

        let client = Client::new(&config).map_err(|e| {
            format!(
                "Failed to create ICMP client (may need elevated privileges): {}",
                e
            )
        })?;

        Ok(Self {
            target,
            client,
            sequence: std::sync::atomic::AtomicU16::new(0),
        })
    }

    /// Perform ICMP ping and return round-trip time in milliseconds
    ///
    /// # Returns
    /// - Ok(rtt_ms) - Round-trip time in milliseconds
    /// - Err(msg) - Error message if ping failed
    pub async fn ping(&self) -> Result<f64, String> {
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
        let mut pinger = self
            .client
            .pinger(target_ip, PingIdentifier(std::process::id() as u16))
            .await;

        let start = std::time::Instant::now();

        pinger
            .ping(PingSequence(seq), &payload)
            .await
            .map_err(|e| format!("Ping failed: {}", e))?;

        let rtt = start.elapsed();
        let rtt_ms = rtt.as_secs_f64() * 1000.0;

        Ok(rtt_ms)
    }

    /// Check if ICMP is available (not blocked by firewall)
    ///
    /// Attempts a single ping to verify ICMP functionality
    pub async fn is_icmp_available(&self) -> bool {
        self.ping().await.is_ok()
    }
}
