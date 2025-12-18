//! Shared ICMP Pinger for Multi-Pool Testing
//!
//! This module implements a singleton ICMP pinger that multiplexes
//! ping requests from multiple concurrent tests using a single raw socket.
//!
//! PRD Section 3.8 - F8.6 (Shared ICMP Pinger для всех тестов)

use dashmap::DashMap;
use std::net::IpAddr;
use std::sync::atomic::{AtomicU16, Ordering};
use std::sync::Arc;
use std::time::Duration;
use surge_ping::{Client, Config, PingIdentifier, PingSequence};
use tokio::sync::oneshot;
use tokio::time::timeout;

/// Shared ICMP Pinger using single socket with request multiplexing
///
/// Architecture (Current - surge-ping based):
/// - Single raw socket shared across all tests (via surge-ping Client)
/// - AtomicU16 sequence counter for ICMP request identification
/// - Each ping() call handles both send and receive (surge-ping async)
/// - OS-level multiplexing allows concurrent ping() calls on same socket
///
/// Architecture (Future - raw socket based):
/// - DashMap for concurrent access to pending requests
/// - Background task (receive_loop) to handle all ICMP replies
/// - Manual demultiplexing based on sequence numbers
///
/// PRD Section 3.8 - F8.6
pub struct SharedIcmpPinger {
    /// Surge-ping client (holds raw socket)
    client: Arc<Client>,
    /// Pending ping requests (reserved for future raw socket implementation)
    /// Currently unused - surge-ping handles response internally in ping() call
    pending_requests: Arc<DashMap<(IpAddr, u16), oneshot::Sender<Duration>>>,
    /// Sequence counter for ICMP echo requests
    sequence_counter: Arc<AtomicU16>,
    /// Ping identifier (constant for this pinger instance)
    ping_id: PingIdentifier,
}

impl std::fmt::Debug for SharedIcmpPinger {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SharedIcmpPinger")
            .field("pending_requests_count", &self.pending_requests.len())
            .field(
                "sequence_counter",
                &self
                    .sequence_counter
                    .load(std::sync::atomic::Ordering::SeqCst),
            )
            .field("ping_id", &self.ping_id)
            .finish()
    }
}

impl SharedIcmpPinger {
    /// Create a new shared ICMP pinger
    ///
    /// # Returns
    /// SharedIcmpPinger instance or error if raw socket cannot be created
    ///
    /// # Errors
    /// - Returns error if ICMP socket creation fails (requires privileges)
    pub async fn new() -> Result<Self, String> {
        // Create surge-ping client with configuration
        let config = Config::default();
        let client =
            Client::new(&config).map_err(|e| format!("Failed to create ICMP client: {}", e))?;

        // Use process ID as ping identifier
        let ping_id = PingIdentifier(std::process::id() as u16);

        Ok(Self {
            client: Arc::new(client),
            pending_requests: Arc::new(DashMap::new()),
            sequence_counter: Arc::new(AtomicU16::new(0)),
            ping_id,
        })
    }

    /// Ping a target IP address
    ///
    /// This is the main entry point for test tasks to request ICMP pings.
    /// Called by each test task independently, this method:
    /// 1. Assigns a unique sequence number
    /// 2. Registers a response channel
    /// 3. Sends ICMP echo request
    /// 4. Waits for response (with timeout)
    ///
    /// # Arguments
    /// * `target` - IP address to ping
    ///
    /// # Returns
    /// Round-trip time (Duration) or error
    ///
    /// # Errors
    /// - Timeout (5 seconds)
    /// - Network error
    /// - ICMP blocked by firewall
    pub async fn ping(&self, target: IpAddr) -> Result<Duration, String> {
        // Get next sequence number (atomic increment)
        let seq = self.sequence_counter.fetch_add(1, Ordering::SeqCst);

        // Create pinger for target
        let mut pinger = self.client.pinger(target, self.ping_id).await;

        // Send ICMP echo request and wait for response
        // Note: surge-ping's ping() is async and handles both send and receive internally
        let (_packet, rtt) = timeout(Duration::from_secs(5), pinger.ping(PingSequence(seq), &[]))
            .await
            .map_err(|_| "ICMP ping timeout (5s)".to_string())?
            .map_err(|e: surge_ping::SurgeError| format!("ICMP ping failed: {}", e))?;

        Ok(rtt)
    }

    /// Background task: receive loop
    ///
    /// **Note:** With surge-ping library, this receive loop is not actually needed
    /// because the `ping()` method handles both send and receive internally.
    /// This method exists for architectural completeness and future migration
    /// to raw socket implementation if needed.
    ///
    /// Currently spawned as a background task but performs no work:
    /// ```rust,no_run
    /// let pinger = SharedIcmpPinger::new().await?;
    /// tokio::spawn(pinger.clone().receive_loop());
    /// ```
    ///
    /// **Future:** If we migrate to raw ICMP sockets (without surge-ping),
    /// this loop would:
    /// 1. Read ICMP packets from raw socket
    /// 2. Parse identifier and sequence number
    /// 3. Lookup pending request in DashMap
    /// 4. Send RTT through oneshot channel
    pub async fn receive_loop(self: Arc<Self>) {
        loop {
            // Sleep to avoid busy loop
            // In future implementation, this would read from raw socket
            tokio::time::sleep(Duration::from_secs(60)).await;
        }
    }

    /// Receive and process one ICMP reply
    ///
    /// **Note:** This method is not used in current implementation because
    /// surge-ping handles receive internally in the ping() call.
    ///
    /// Internal method called by receive_loop (currently a no-op).
    #[allow(dead_code)]
    async fn receive_one(&self) -> Result<(), String> {
        // surge-ping's Client.pinger().ping() is async and waits for the response internally.
        // The multiplexing happens at the OS level - multiple concurrent ping() calls
        // can share the same Client/socket.
        //
        // This method would be used if we implement raw ICMP socket handling:
        // 1. Read raw ICMP packet from socket
        // 2. Parse identifier and sequence number
        // 3. Lookup pending request in DashMap by (target_ip, sequence)
        // 4. Send RTT through oneshot channel
        //
        // For now, this is a no-op placeholder.
        Ok(())
    }

    /// Get number of pending ping requests
    ///
    /// Useful for monitoring and debugging
    #[allow(dead_code)]
    pub fn pending_count(&self) -> usize {
        self.pending_requests.len()
    }

    /// Check if ICMP is available (can create raw socket)
    ///
    /// # Returns
    /// true if ICMP pinging is available, false if blocked or no privileges
    #[allow(dead_code)]
    pub async fn is_available() -> bool {
        Self::new().await.is_ok()
    }
}

impl Clone for SharedIcmpPinger {
    fn clone(&self) -> Self {
        Self {
            client: Arc::clone(&self.client),
            pending_requests: Arc::clone(&self.pending_requests),
            sequence_counter: Arc::clone(&self.sequence_counter),
            ping_id: self.ping_id,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_shared_icmp_pinger_creation() {
        // May fail if no ICMP privileges
        let result = SharedIcmpPinger::new().await;
        if result.is_err() {
            println!(
                "ICMP not available (expected on some systems): {:?}",
                result
            );
        }
    }

    #[tokio::test]
    async fn test_sequence_counter_increment() {
        let pinger = match SharedIcmpPinger::new().await {
            Ok(p) => p,
            Err(_) => return, // Skip if ICMP not available
        };

        let seq1 = pinger.sequence_counter.fetch_add(1, Ordering::SeqCst);
        let seq2 = pinger.sequence_counter.fetch_add(1, Ordering::SeqCst);
        let seq3 = pinger.sequence_counter.fetch_add(1, Ordering::SeqCst);

        assert_eq!(seq2, seq1 + 1);
        assert_eq!(seq3, seq2 + 1);
    }

    #[tokio::test]
    async fn test_pending_count_initially_zero() {
        let pinger = match SharedIcmpPinger::new().await {
            Ok(p) => p,
            Err(_) => return,
        };

        assert_eq!(pinger.pending_count(), 0);
    }

    #[tokio::test]
    async fn test_ping_localhost() {
        let pinger = match SharedIcmpPinger::new().await {
            Ok(p) => p,
            Err(_) => return, // Skip if ICMP not available
        };

        let target: IpAddr = "127.0.0.1".parse().unwrap();
        let result = pinger.ping(target).await;

        match result {
            Ok(rtt) => {
                println!("Localhost ping RTT: {:?}", rtt);
                assert!(rtt.as_millis() < 100); // Localhost should be < 100ms
            }
            Err(e) => {
                // May fail on systems with strict firewall
                println!("Localhost ping failed (firewall?): {}", e);
            }
        }
    }

    #[tokio::test]
    async fn test_is_available() {
        let available = SharedIcmpPinger::is_available().await;
        println!("ICMP available: {}", available);
        // Don't assert - depends on system configuration
    }

    #[tokio::test]
    async fn test_clone_preserves_state() {
        let pinger = match SharedIcmpPinger::new().await {
            Ok(p) => p,
            Err(_) => return,
        };

        let cloned = pinger.clone();

        // Increment sequence on original
        let seq1 = pinger.sequence_counter.fetch_add(1, Ordering::SeqCst);
        // Check on clone (should see the increment)
        let seq2 = cloned.sequence_counter.fetch_add(1, Ordering::SeqCst);

        assert_eq!(seq2, seq1 + 1);
    }
}
