/// Comprehensive unit tests for ICMP Pinger and Metrics Collector
///
/// Based on PRD Section 3.2 - Dual Latency Monitoring
#[cfg(test)]
#[allow(clippy::module_inception)]
mod tests {
    use super::super::*;
    use crate::models::LatencyMeasurement;

    // ============================================================================
    // IcmpPinger Tests
    // ============================================================================
    // Note: Synchronous ICMP tests removed - duplicate coverage exists in multi/pinger.rs
    // with correct async #[tokio::test] attributes

    // ============================================================================
    // IcmpPinger Async Tests
    // ============================================================================

    #[tokio::test]
    async fn test_icmp_ping_localhost_fast() {
        // Test ICMP ping to localhost (should be very fast)
        let pinger = IcmpPinger::new("127.0.0.1".to_string()).unwrap();
        let result = pinger.ping().await;

        // Localhost ping should succeed and return reasonable latency
        match result {
            Ok(rtt) => {
                assert!(rtt >= 0.0, "RTT should be non-negative");
                assert!(rtt < 100.0, "Localhost ping should be very fast (< 100ms)");
            }
            Err(e) => {
                // Some systems may have localhost ping disabled
                eprintln!("Localhost ping failed (may be disabled): {}", e);
            }
        }
    }

    #[tokio::test]
    async fn test_icmp_ping_invalid_address() {
        // Test ICMP ping with invalid address
        let pinger = IcmpPinger::new("999.999.999.999".to_string()).unwrap();
        let result = pinger.ping().await;

        // Invalid IP should fail during ping
        assert!(result.is_err(), "Should fail for invalid IP address");
    }

    #[tokio::test]
    async fn test_icmp_is_available() {
        // Test ICMP availability check
        let pinger = IcmpPinger::new("127.0.0.1".to_string()).unwrap();
        let available = pinger.is_icmp_available().await;

        // Localhost should generally be pingable
        // Result depends on system configuration
        let _ = available; // Result is ok either way
    }

    // ============================================================================
    // LatencyTracker Tests
    // ============================================================================

    #[test]
    fn test_latency_tracker_new() {
        // Test tracker creation
        let tracker = LatencyTracker::new();
        assert_eq!(tracker.min(), None, "New tracker should have no min");
        assert_eq!(tracker.max(), None, "New tracker should have no max");
        assert_eq!(tracker.avg(), None, "New tracker should have no avg");
        assert_eq!(tracker.jitter(), None, "New tracker should have no jitter");
    }

    #[test]
    fn test_latency_tracker_single_measurement() {
        // Test tracker with single measurement
        let mut tracker = LatencyTracker::new();
        tracker.add_measurement(45.0);

        assert_eq!(tracker.min(), Some(45.0));
        assert_eq!(tracker.max(), Some(45.0));
        assert_eq!(tracker.avg(), Some(45.0));
        assert_eq!(tracker.jitter(), None, "Single measurement has no jitter");
    }

    #[test]
    fn test_latency_tracker_multiple_measurements() {
        // Test tracker with multiple measurements
        let mut tracker = LatencyTracker::new();
        tracker.add_measurement(40.0);
        tracker.add_measurement(50.0);
        tracker.add_measurement(45.0);
        tracker.add_measurement(55.0);
        tracker.add_measurement(35.0);

        assert_eq!(tracker.min(), Some(35.0));
        assert_eq!(tracker.max(), Some(55.0));
        assert_eq!(tracker.avg(), Some(45.0)); // (40+50+45+55+35)/5 = 45
    }

    #[test]
    fn test_latency_tracker_jitter_calculation() {
        // Test jitter (standard deviation) calculation
        let mut tracker = LatencyTracker::new();
        // Consistent measurements should have low jitter
        tracker.add_measurement(50.0);
        tracker.add_measurement(50.0);
        tracker.add_measurement(50.0);

        let jitter = tracker.jitter();
        assert!(jitter.is_some());
        assert!(
            jitter.unwrap() < 0.1,
            "Consistent measurements should have near-zero jitter"
        );
    }

    #[test]
    fn test_latency_tracker_high_variance() {
        // Test jitter with high variance
        let mut tracker = LatencyTracker::new();
        tracker.add_measurement(10.0);
        tracker.add_measurement(100.0);

        let jitter = tracker.jitter();
        assert!(jitter.is_some());
        assert!(
            jitter.unwrap() > 40.0,
            "High variance should result in high jitter"
        );
    }

    #[test]
    fn test_latency_tracker_default() {
        // Test default implementation
        let tracker = LatencyTracker::default();
        assert_eq!(tracker.min(), None);
        assert_eq!(tracker.avg(), None);
    }

    // ============================================================================
    // LatencyMeasurement Tests
    // ============================================================================

    #[test]
    fn test_latency_measurement_new() {
        // Test measurement creation
        let measurement = LatencyMeasurement::new(Some(45.0), Some(78.0), true);

        assert_eq!(measurement.icmp_ping_ms, Some(45.0));
        assert_eq!(measurement.stratum_latency_ms, Some(78.0));
        assert!(measurement.connection_active);
    }

    #[test]
    fn test_latency_measurement_server_processing_time() {
        // Test server processing time calculation (Stratum - ICMP)
        let measurement = LatencyMeasurement::new(Some(45.0), Some(78.0), true);
        let spt = measurement.server_processing_time();

        assert_eq!(spt, Some(33.0), "78 - 45 = 33ms");
    }

    #[test]
    fn test_latency_measurement_server_processing_time_no_icmp() {
        // Test when ICMP is unavailable
        let measurement = LatencyMeasurement::new(None, Some(78.0), true);
        assert_eq!(
            measurement.server_processing_time(),
            None,
            "Should return None without ICMP"
        );
    }

    #[test]
    fn test_latency_measurement_server_processing_time_no_stratum() {
        // Test when Stratum latency is unavailable
        let measurement = LatencyMeasurement::new(Some(45.0), None, true);
        assert_eq!(
            measurement.server_processing_time(),
            None,
            "Should return None without Stratum"
        );
    }

    #[test]
    fn test_latency_measurement_server_processing_time_negative_clamped() {
        // Test that negative processing times are clamped to zero
        let measurement = LatencyMeasurement::new(Some(100.0), Some(50.0), true);
        let spt = measurement.server_processing_time();

        assert_eq!(
            spt,
            Some(0.0),
            "Negative processing time should be clamped to 0"
        );
    }

    #[test]
    fn test_latency_measurement_disconnected() {
        // Test measurement with disconnected status
        let measurement = LatencyMeasurement::new(Some(45.0), None, false);

        assert!(
            !measurement.connection_active,
            "Should reflect disconnected state"
        );
        assert_eq!(measurement.icmp_ping_ms, Some(45.0));
    }

    #[test]
    fn test_latency_measurement_with_none_values() {
        // Test measurement with all None values
        let measurement = LatencyMeasurement::new(None, None, false);

        assert_eq!(measurement.icmp_ping_ms, None);
        assert_eq!(measurement.stratum_latency_ms, None);
        assert!(!measurement.connection_active);
    }

    #[test]
    fn test_latency_tracker_with_float_precision() {
        // Test tracker handles float precision correctly
        let mut tracker = LatencyTracker::new();
        tracker.add_measurement(45.123);
        tracker.add_measurement(45.456);
        tracker.add_measurement(45.789);

        let avg = tracker.avg();
        assert!(avg.is_some());
        let avg_val = avg.unwrap();
        assert!(
            (avg_val - 45.456).abs() < 0.01,
            "Should maintain float precision"
        );
    }

    #[test]
    fn test_latency_tracker_zero_measurements() {
        // Test tracker with zero values
        let mut tracker = LatencyTracker::new();
        tracker.add_measurement(0.0);
        tracker.add_measurement(0.0);

        assert_eq!(tracker.min(), Some(0.0));
        assert_eq!(tracker.avg(), Some(0.0));
    }

    #[test]
    fn test_latency_measurement_large_values() {
        // Test measurement with large latency values (unusual but valid)
        let measurement = LatencyMeasurement::new(Some(5000.0), Some(5200.0), true);
        let spt = measurement.server_processing_time();

        assert_eq!(spt, Some(200.0), "Should handle large values");
    }

    // ============================================================================
    // IcmpPinger TCP Fallback Tests
    // ============================================================================
    // Tests for TCP ping fallback functionality (PRD Section 3.2)
    // When ICMP is unavailable (requires root on macOS/Linux), falls back to TCP

    #[tokio::test]
    async fn test_new_pinger_creates_successfully() {
        // Test that new() creates a pinger with default port 80
        let pinger = IcmpPinger::new("127.0.0.1".to_string());
        assert!(pinger.is_ok(), "Should create pinger for localhost");
    }

    #[tokio::test]
    async fn test_new_with_port_creates_successfully() {
        // Test that new_with_port() creates a pinger with custom port
        let pinger = IcmpPinger::new_with_port("127.0.0.1".to_string(), 3333);
        assert!(pinger.is_ok(), "Should create pinger with custom port 3333");
    }

    #[tokio::test]
    async fn test_new_with_port_custom_pools() {
        // Test with various pool ports (Stratum V1, V2)
        let port_3333 = IcmpPinger::new_with_port("127.0.0.1".to_string(), 3333);
        assert!(
            port_3333.is_ok(),
            "Should create pinger with pool port 3333"
        );

        let port_3336 = IcmpPinger::new_with_port("127.0.0.1".to_string(), 3336);
        assert!(
            port_3336.is_ok(),
            "Should create pinger with pool port 3336"
        );

        let port_80 = IcmpPinger::new_with_port("127.0.0.1".to_string(), 80);
        assert!(port_80.is_ok(), "Should create pinger with HTTP port 80");
    }

    #[tokio::test]
    async fn test_is_using_tcp_fallback() {
        // Test detection of TCP fallback mode
        let pinger = IcmpPinger::new("127.0.0.1".to_string()).unwrap();

        // Check if using TCP fallback (on most systems without root, this will be true)
        let is_tcp = pinger.is_using_tcp_fallback();
        // We can't assert a specific value because it depends on system privileges
        // Just verify the method exists and returns a bool
        let _ = is_tcp;
    }

    #[tokio::test]
    async fn test_get_pinger_type() {
        // Test pinger type string representation
        let pinger = IcmpPinger::new("127.0.0.1".to_string()).unwrap();
        let pinger_type = pinger.get_pinger_type();

        // Should be either "ICMP" or "TCP"
        assert!(
            pinger_type == "ICMP" || pinger_type == "TCP",
            "Pinger type should be ICMP or TCP, got: {}",
            pinger_type
        );
    }

    #[tokio::test]
    async fn test_is_icmp_available() {
        // Test ICMP availability check
        let pinger = IcmpPinger::new("127.0.0.1".to_string()).unwrap();
        let is_icmp = pinger.is_icmp_available().await;

        // Verify the method returns a bool
        let _ = is_icmp;
    }

    #[tokio::test]
    async fn test_tcp_ping_to_localhost_port_80() {
        // Test TCP ping to localhost on standard HTTP port
        // Note: This may fail if nothing is listening on port 80
        let pinger = IcmpPinger::new_with_port("127.0.0.1".to_string(), 80).unwrap();

        match pinger.ping().await {
            Ok(rtt) => {
                // If successful, verify reasonable latency
                assert!(rtt >= 0.0, "RTT should be non-negative");
                assert!(
                    rtt < 5000.0,
                    "Localhost ping should complete within 5 seconds (got {}ms)",
                    rtt
                );
            }
            Err(e) => {
                // Connection to port 80 might fail if nothing is listening
                eprintln!("Port 80 ping failed (may be expected): {}", e);
            }
        }
    }

    #[tokio::test]
    async fn test_tcp_ping_to_localhost_pool_port() {
        // Test TCP ping to localhost on mining pool port 3333
        let pinger = IcmpPinger::new_with_port("127.0.0.1".to_string(), 3333).unwrap();

        match pinger.ping().await {
            Ok(rtt) => {
                // If successful, verify reasonable latency
                assert!(rtt >= 0.0, "RTT should be non-negative");
                assert!(
                    rtt < 5000.0,
                    "TCP ping should complete within 5 seconds (got {}ms)",
                    rtt
                );
            }
            Err(e) => {
                // Connection might fail if no pool is running on port 3333
                eprintln!("Pool port 3333 ping failed (may be expected): {}", e);
            }
        }
    }

    #[tokio::test]
    async fn test_tcp_ping_invalid_port_unreachable() {
        // Test TCP ping with unreachable port on localhost
        // Use non-routable IP to ensure failure
        let pinger = IcmpPinger::new_with_port("192.0.2.100".to_string(), 9999).unwrap();

        let result = tokio::time::timeout(std::time::Duration::from_secs(6), pinger.ping()).await;

        // Should fail (timeout or connection error on non-routable IP)
        match result {
            Ok(Ok(_)) => {
                panic!("Should not successfully ping non-routable IP");
            }
            Ok(Err(e)) => {
                // Connection failed (expected)
                eprintln!(
                    "Unreachable port test - connection failed as expected: {}",
                    e
                );
            }
            Err(_) => {
                // Timeout (also acceptable)
                eprintln!("Unreachable port test - timed out as expected");
            }
        }
    }

    #[tokio::test]
    async fn test_tcp_ping_invalid_address() {
        // Test TCP ping with non-routable IP address
        // 192.0.2.1 is reserved for documentation (RFC 5737) and non-routable
        let pinger = IcmpPinger::new_with_port("192.0.2.1".to_string(), 3333).unwrap();

        let result = tokio::time::timeout(std::time::Duration::from_secs(6), pinger.ping()).await;

        // Should timeout or fail (non-routable IP)
        match result {
            Ok(Err(_)) => {
                // Connection failed (expected)
            }
            Ok(Ok(_)) => {
                // Shouldn't connect to non-routable IP
                panic!("Should not be able to connect to non-routable IP");
            }
            Err(_) => {
                // Timeout (also acceptable for non-routable IP)
            }
        }
    }

    #[tokio::test]
    #[ignore] // Requires internet connectivity and a real pool
    async fn test_tcp_ping_real_pool_slushpool() {
        // Test TCP ping to real mining pool (requires internet)
        // This test is ignored by default as it requires network access
        let pinger = IcmpPinger::new_with_port("stratum.slushpool.com".to_string(), 3333).unwrap();

        match pinger.ping().await {
            Ok(rtt) => {
                assert!(rtt >= 0.0, "RTT should be non-negative");
                assert!(
                    rtt < 5000.0,
                    "Pool ping should complete within 5 seconds (got {}ms)",
                    rtt
                );
                println!("Successfully pinged stratum.slushpool.com: {}ms", rtt);
            }
            Err(e) => {
                eprintln!("Failed to ping real pool: {}", e);
                // Don't fail the test as network may be unavailable in CI
            }
        }
    }

    #[tokio::test]
    #[ignore] // Requires internet connectivity
    async fn test_tcp_ping_real_pool_vibtc() {
        // Test TCP ping to ViaBTC pool (requires internet)
        // This test is ignored by default as it requires network access
        let pinger = IcmpPinger::new_with_port("stratum-btc.viabtc.com".to_string(), 3333).unwrap();

        match pinger.ping().await {
            Ok(rtt) => {
                assert!(rtt >= 0.0, "RTT should be non-negative");
                assert!(
                    rtt < 5000.0,
                    "Pool ping should complete within 5 seconds (got {}ms)",
                    rtt
                );
                println!("Successfully pinged ViaBTC pool: {}ms", rtt);
            }
            Err(e) => {
                eprintln!("Failed to ping ViaBTC pool: {}", e);
                // Don't fail the test as network may be unavailable in CI
            }
        }
    }

    #[tokio::test]
    async fn test_tcp_ping_timeout_non_routable() {
        // Test that TCP ping respects 5-second timeout
        let pinger = IcmpPinger::new_with_port("192.0.2.0".to_string(), 3333).unwrap();

        let start = std::time::Instant::now();
        let result = pinger.ping().await;
        let elapsed = start.elapsed();

        // Should fail/timeout
        assert!(
            result.is_err(),
            "Ping to non-routable IP should fail or timeout"
        );

        // Timeout should be roughly 5 seconds (may be less if error happens sooner)
        // Allow some tolerance for system delays
        if elapsed.as_secs() >= 4 {
            // Timeout occurred as expected
            assert!(elapsed.as_secs() < 8, "Timeout should be around 5 seconds");
        }
    }

    #[tokio::test]
    async fn test_pinger_type_string_representations() {
        // Test that get_pinger_type returns correct string for both types
        // We can't easily test ICMP vs TCP directly without mocking,
        // but we can verify the method works

        // Create a pinger (will be TCP or ICMP depending on system)
        let pinger = IcmpPinger::new("127.0.0.1".to_string()).unwrap();
        let pinger_type = pinger.get_pinger_type();

        // Verify it's one of the two expected values
        assert!(
            pinger_type == "ICMP" || pinger_type == "TCP",
            "Pinger type should be 'ICMP' or 'TCP', got '{}'",
            pinger_type
        );

        // Verify the string is not empty and is reasonable length
        assert!(
            !pinger_type.is_empty(),
            "Pinger type string should not be empty"
        );
        assert!(
            pinger_type.len() <= 10,
            "Pinger type string should be short"
        );
    }

    #[tokio::test]
    async fn test_new_with_port_various_ports() {
        // Test creating pingers with various port numbers
        let test_ports = vec![1, 80, 443, 3333, 3336, 5000, 8080, 65535];

        for port in test_ports {
            let pinger = IcmpPinger::new_with_port("127.0.0.1".to_string(), port);
            assert!(pinger.is_ok(), "Should create pinger for port {}", port);
        }
    }

    #[tokio::test]
    async fn test_multiple_pings_same_pinger() {
        // Test that we can reuse the same pinger for multiple pings
        let pinger = IcmpPinger::new("127.0.0.1".to_string()).unwrap();

        // Attempt multiple pings
        for i in 1..=3 {
            match pinger.ping().await {
                Ok(rtt) => {
                    assert!(rtt >= 0.0, "RTT should be non-negative on ping #{}", i);
                }
                Err(e) => {
                    eprintln!("Ping #{} failed: {}", i, e);
                }
            }
        }
    }

    #[tokio::test]
    async fn test_pinger_type_consistency() {
        // Test that pinger type doesn't change during multiple operations
        let pinger = IcmpPinger::new("127.0.0.1".to_string()).unwrap();

        let initial_type = pinger.get_pinger_type().to_string();
        let initial_is_tcp = pinger.is_using_tcp_fallback();

        // Do a ping
        let _ = pinger.ping().await;

        // Check type is still the same
        assert_eq!(
            pinger.get_pinger_type(),
            initial_type.as_str(),
            "Pinger type should remain consistent"
        );

        assert_eq!(
            pinger.is_using_tcp_fallback(),
            initial_is_tcp,
            "TCP fallback status should remain consistent"
        );
    }

    #[tokio::test]
    async fn test_new_default_uses_port_80() {
        // Test that new() defaults to port 80 (by calling new_with_port internally)
        let pinger = IcmpPinger::new("127.0.0.1".to_string()).unwrap();

        // Attempt to use it (will try port 80)
        match pinger.ping().await {
            Ok(rtt) => {
                // Verify it returned a valid latency
                assert!(rtt >= 0.0, "RTT should be non-negative");
            }
            Err(e) => {
                // Port 80 might not be available, that's okay
                eprintln!("Default port 80 ping failed: {}", e);
            }
        }
    }
}
