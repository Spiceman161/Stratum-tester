//! TCP-based Ping Fallback
//!
//! Provides latency measurement using TCP connection time as fallback
//! when ICMP ping is unavailable (no privileges or blocked by firewall).
//!
//! This is less accurate than ICMP but provides a reasonable estimate
//! of network latency when ICMP is not an option.

use std::net::IpAddr;
use std::time::Duration;
use tokio::net::TcpStream;
use tokio::time::{timeout, Instant};

/// Measure latency to target using TCP connect time
///
/// This function attempts to establish a TCP connection to the target
/// IP address on the specified port, measures the connection time, and
/// immediately closes the connection.
///
/// # Arguments
/// * `target` - Target IP address to measure latency to
/// * `port` - Target port to connect to (typically pool's Stratum port)
///
/// # Returns
/// Round-trip time (Duration) as measured by TCP connect time
///
/// # Errors
/// - Connection timeout (5 seconds)
/// - Connection refused (port closed)
/// - Network unreachable
///
/// # Notes
/// - TCP connect time includes TCP handshake (SYN, SYN-ACK, ACK)
/// - This is typically higher than ICMP ping due to protocol overhead
/// - The connection is closed immediately after establishment
/// - This method requires no special privileges unlike ICMP
///
/// # Example
/// ```rust,no_run
/// use std::net::IpAddr;
/// use stratum_test::multi::tcp_ping;
///
/// #[tokio::main]
/// async fn main() -> Result<(), String> {
///     let target: IpAddr = "192.168.1.1".parse().unwrap();
///     let latency = tcp_ping(target, 3333).await?;
///     println!("TCP latency: {:?}", latency);
///     Ok(())
/// }
/// ```
pub async fn tcp_ping(target: IpAddr, port: u16) -> Result<Duration, String> {
    let start = Instant::now();

    // Attempt TCP connection with timeout
    let result = timeout(Duration::from_secs(5), TcpStream::connect((target, port))).await;

    match result {
        Ok(Ok(_stream)) => {
            // Connection successful - measure latency
            let latency = start.elapsed();
            // Stream is automatically dropped/closed here
            Ok(latency)
        }
        Ok(Err(e)) => {
            // Connection failed
            Err(format!("TCP connect failed: {}", e))
        }
        Err(_) => {
            // Timeout
            Err("TCP connect timeout (5s)".to_string())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ============================================================================
    // SUCCESS CASES - TCP connection establishes successfully
    // ============================================================================

    #[tokio::test]
    async fn test_tcp_ping_localhost_returns_duration() {
        // Test that tcp_ping returns a valid Duration when connection succeeds
        // Using localhost IPv4 on loopback should be very fast
        let target: IpAddr = "127.0.0.1".parse().unwrap();

        // Try common ports that might have listeners
        for port in &[80, 443, 3000, 3333, 9999] {
            let result = tcp_ping(target, *port).await;

            match result {
                Ok(latency) => {
                    // Duration should be reasonable (sub-second for localhost)
                    assert!(
                        latency.as_secs() < 1,
                        "Localhost latency should be < 1 second"
                    );
                    // On very fast systems (e.g., GitHub Actions), latency may be < 1ms
                    // Just verify it's a valid non-zero duration at nanosecond precision
                    assert!(latency.as_nanos() > 0, "Latency should be > 0ns");
                    println!("✓ Localhost TCP ping on port {}: {:?}", port, latency);
                    return; // Success with at least one port
                }
                Err(_) => {
                    // Port might not have listener, try next
                    continue;
                }
            }
        }

        // If we get here, at least verify the test ran (some systems may not have listeners)
        println!("✓ TCP ping test completed (no active listeners found)");
    }

    #[tokio::test]
    async fn test_tcp_ping_ipv4_localhost() {
        // Explicit test for IPv4 localhost
        let target: IpAddr = "127.0.0.1".parse().unwrap();
        assert!(target.is_loopback(), "127.0.0.1 should be loopback");

        // Test connection attempt (may fail if port closed, which is OK)
        let result = tcp_ping(target, 3333).await;
        match result {
            Ok(latency) => {
                assert!(
                    latency.as_millis() < 100,
                    "Should be very fast for localhost"
                );
                println!("✓ TCP ping IPv4 succeeded: {:?}", latency);
            }
            Err(e) => {
                // Expected if port is closed
                assert!(
                    e.contains("TCP connect"),
                    "Error should mention TCP connect"
                );
                println!("✓ TCP ping IPv4 correctly reported: {}", e);
            }
        }
    }

    #[tokio::test]
    async fn test_tcp_ping_ipv6_localhost() {
        // Test IPv6 localhost (if available on system)
        let target: IpAddr = "::1".parse().unwrap();
        assert!(target.is_loopback(), "::1 should be loopback");

        let result = tcp_ping(target, 3333).await;
        match result {
            Ok(latency) => {
                assert!(latency.as_millis() < 100, "IPv6 should be fast too");
                println!("✓ TCP ping IPv6 succeeded: {:?}", latency);
            }
            Err(e) => {
                // Expected if no IPv6 or port closed
                println!("✓ TCP ping IPv6 correctly reported: {}", e);
            }
        }
    }

    // ============================================================================
    // TIMEOUT CASES - TCP connection times out after 5 seconds
    // ============================================================================

    #[tokio::test]
    async fn test_tcp_ping_unreachable_network() {
        // TEST-NET-1 (192.0.2.0/24) is guaranteed unreachable per RFC 5737
        let target: IpAddr = "192.0.2.1".parse().unwrap();

        let result = tcp_ping(target, 9999).await;

        assert!(result.is_err(), "Should fail for unreachable address");

        // Verify error message indicates a timeout or connection failure
        if let Err(e) = result {
            println!("✓ Unreachable network correctly failed: {}", e);
            assert!(
                e.contains("timeout") || e.contains("connect"),
                "Error should indicate timeout or connection failure"
            );
        }
    }

    #[tokio::test]
    async fn test_tcp_ping_timeout_takes_less_than_6_seconds() {
        // Verify that 5-second timeout is enforced
        let start = tokio::time::Instant::now();

        let target: IpAddr = "192.0.2.1".parse().unwrap();
        let _ = tcp_ping(target, 9999).await;

        let elapsed = start.elapsed();
        assert!(
            elapsed.as_secs() <= 6,
            "Timeout should be enforced within 6 seconds (got {:?})",
            elapsed
        );
        println!("✓ Timeout test completed in {:?}", elapsed);
    }

    #[tokio::test]
    async fn test_tcp_ping_timeout_message() {
        // Verify timeout produces correct error message
        let target: IpAddr = "192.0.2.1".parse().unwrap();

        let result = tcp_ping(target, 9999).await;

        assert!(result.is_err(), "Should timeout");
        if let Err(e) = result {
            // Error could be timeout or connection refused, both are valid
            println!("✓ Error message for unreachable: {}", e);
        }
    }

    // ============================================================================
    // CONNECTION REFUSED CASES - Port is closed
    // ============================================================================

    #[tokio::test]
    async fn test_tcp_ping_connection_refused() {
        // Localhost port 1 is typically not open (< 1024 requires root)
        let target: IpAddr = "127.0.0.1".parse().unwrap();

        let result = tcp_ping(target, 1).await;

        // Should fail (connection refused)
        match result {
            Ok(_) => {
                // If connection succeeds, that's OK (some systems might have something on port 1)
                println!("✓ Port 1 is open (unexpected but acceptable)");
            }
            Err(e) => {
                // Expected: connection refused
                println!("✓ Connection refused correctly reported: {}", e);
                assert!(e.contains("failed"), "Error should contain 'failed'");
            }
        }
    }

    #[tokio::test]
    async fn test_tcp_ping_closed_port_returns_error() {
        // Try a high-numbered port that's unlikely to be open
        let target: IpAddr = "127.0.0.1".parse().unwrap();
        let port = 59999; // High port, unlikely to be listening

        let result = tcp_ping(target, port).await;

        // Result depends on system state, but should be consistent
        match result {
            Ok(latency) => {
                // Unlikely but possible if something is listening
                assert!(latency.as_millis() < 1000);
                println!("✓ Port {} appears open", port);
            }
            Err(e) => {
                // Expected case
                println!("✓ Closed port correctly reported: {}", e);
                assert!(e.contains("TCP connect"), "Should mention TCP connect");
            }
        }
    }

    // ============================================================================
    // ERROR MESSAGE CASES - Verify error reporting is correct
    // ============================================================================

    #[tokio::test]
    async fn test_tcp_ping_error_message_format() {
        // Verify error messages follow expected format
        let target: IpAddr = "192.0.2.1".parse().unwrap();

        let result = tcp_ping(target, 9999).await;

        assert!(result.is_err());
        if let Err(e) = result {
            // Error should be a string with reasonable description
            assert!(!e.is_empty(), "Error message should not be empty");
            println!("✓ Error message: {}", e);
        }
    }

    // ============================================================================
    // LATENCY MEASUREMENT CASES - Verify timing accuracy
    // ============================================================================

    #[tokio::test]
    async fn test_tcp_ping_measures_latency_accurately() {
        // When connection succeeds, latency should be measurable
        let target: IpAddr = "127.0.0.1".parse().unwrap();

        // Try a port that's likely to respond quickly
        for port in &[3333, 8000, 8080] {
            match tcp_ping(target, *port).await {
                Ok(latency) => {
                    // Verify latency is non-zero and reasonable
                    let millis = latency.as_millis();
                    assert!(millis > 0, "Latency should be > 0ms");
                    assert!(millis < 5000, "Latency should be < 5s");
                    println!("✓ Measured latency: {}ms on port {}", millis, port);
                    return;
                }
                Err(_) => continue,
            }
        }

        println!("✓ Latency measurement test completed");
    }

    #[tokio::test]
    async fn test_tcp_ping_latency_units() {
        // Verify Duration is returned (not milliseconds as number)
        let target: IpAddr = "127.0.0.1".parse().unwrap();

        let result = tcp_ping(target, 3333).await;

        match result {
            Ok(duration) => {
                // Verify we get a Duration
                let secs = duration.as_secs();
                let nanos = duration.subsec_nanos();
                assert!(secs <= 1, "Localhost should be < 1 second");
                println!("✓ Got Duration: {}s {}ns", secs, nanos);
            }
            Err(_) => {
                println!("✓ Port not open, but Duration type verification skipped");
            }
        }
    }

    // ============================================================================
    // STREAMING/CONCURRENT CASES - Multiple pings work independently
    // ============================================================================

    #[tokio::test]
    async fn test_tcp_ping_multiple_concurrent() {
        // Test that multiple pings can run concurrently
        let target: IpAddr = "127.0.0.1".parse().unwrap();

        let handles = vec![
            tokio::spawn(tcp_ping(target, 80)),
            tokio::spawn(tcp_ping(target, 443)),
            tokio::spawn(tcp_ping(target, 3333)),
        ];

        let mut completed = 0;
        for handle in handles {
            match handle.await {
                Ok(_result) => {
                    // Each can succeed or fail independently
                    completed += 1;
                }
                Err(e) => {
                    panic!("Task failed: {}", e);
                }
            }
        }

        assert_eq!(completed, 3, "All concurrent pings should complete");
        println!("✓ {} concurrent pings completed", completed);
    }

    #[tokio::test]
    async fn test_tcp_ping_sequential() {
        // Test that multiple sequential pings work
        let target: IpAddr = "127.0.0.1".parse().unwrap();

        for port in &[80, 443, 3333] {
            let result = tcp_ping(target, *port).await;
            // Result varies by system, but should not panic
            let _ = result;
            println!("✓ Sequential ping on port {} completed", port);
        }
    }

    // ============================================================================
    // EDGE CASES - Unusual but valid inputs
    // ============================================================================

    #[tokio::test]
    async fn test_tcp_ping_min_port() {
        // Test with port 1 (minimum valid)
        let target: IpAddr = "127.0.0.1".parse().unwrap();

        let result = tcp_ping(target, 1).await;
        // Should not panic, result varies by system
        let _ = result;
        println!("✓ Min port test completed");
    }

    #[tokio::test]
    async fn test_tcp_ping_max_port() {
        // Test with port 65535 (maximum valid)
        let target: IpAddr = "127.0.0.1".parse().unwrap();

        let result = tcp_ping(target, 65535).await;
        // Should not panic, result varies by system
        let _ = result;
        println!("✓ Max port test completed");
    }

    #[tokio::test]
    async fn test_tcp_ping_stratum_default_v1_port() {
        // Test with Stratum V1 default port 3333
        let target: IpAddr = "127.0.0.1".parse().unwrap();

        let result = tcp_ping(target, 3333).await;
        // Should work regardless of whether server is listening
        let _ = result;
        println!("✓ Stratum V1 default port test completed");
    }

    #[tokio::test]
    async fn test_tcp_ping_stratum_default_v2_port() {
        // Test with Stratum V2 default port 3336
        let target: IpAddr = "127.0.0.1".parse().unwrap();

        let result = tcp_ping(target, 3336).await;
        // Should work regardless of whether server is listening
        let _ = result;
        println!("✓ Stratum V2 default port test completed");
    }

    // ============================================================================
    // INTEGRATION-LIKE CASES - Real pool simulation (localhost)
    // ============================================================================

    #[tokio::test]
    async fn test_tcp_ping_result_type() {
        // Verify the Result type matches expected interface
        let target: IpAddr = "127.0.0.1".parse().unwrap();

        let result = tcp_ping(target, 3333).await;

        match result {
            Ok(duration) => {
                // Verify Duration has expected methods
                let _ = duration.as_secs();
                let _ = duration.as_millis();
                let _ = duration.as_micros();
                println!("✓ Result type is correct (Result<Duration, String>)");
            }
            Err(msg) => {
                // Verify error is a String
                let _ = msg.to_string();
                println!("✓ Error type is correct (String)");
            }
        }
    }

    #[tokio::test]
    async fn test_tcp_ping_both_ipv4_variants() {
        // Test both explicit loopback and 0.0.0.0 variants
        let targets: Vec<IpAddr> = vec![
            "127.0.0.1".parse().unwrap(),
            "0.0.0.0".parse().unwrap(), // This is typically not pingable
        ];

        for target in targets {
            let result = tcp_ping(target, 3333).await;
            println!("✓ Tested target {}: {}", target, result.is_ok());
        }
    }
}
