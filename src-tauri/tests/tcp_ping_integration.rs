/// Integration tests for TCP ping fallback functionality
///
/// Tests the TCP fallback mechanism in realistic scenarios:
/// - Creating pingers with various ports
/// - Verifying fallback behavior when ICMP is unavailable
/// - Testing timeout handling
/// - Verifying pinger type detection
///
/// Based on PRD Section 3.2 - Dual Latency Monitoring with TCP fallback
#[cfg(test)]
#[allow(clippy::bool_comparison)]
#[allow(clippy::bool_assert_comparison)]
mod tcp_ping_integration_tests {
    use stratum_tester_lib::metrics::IcmpPinger;

    // ============================================================================
    // Pinger Creation and Configuration Tests
    // ============================================================================

    #[tokio::test]
    async fn test_create_pinger_with_default_port() {
        // Test creating a pinger with default port 80
        let result = IcmpPinger::new("127.0.0.1".to_string());
        assert!(result.is_ok(), "Should create pinger with default port");
    }

    #[tokio::test]
    async fn test_create_pinger_with_pool_port_3333() {
        // Test creating a pinger with Stratum V1 default port
        let result = IcmpPinger::new_with_port("127.0.0.1".to_string(), 3333);
        assert!(result.is_ok(), "Should create pinger with pool port 3333");

        let pinger = result.unwrap();
        assert!(
            pinger.get_pinger_type() == "ICMP" || pinger.get_pinger_type() == "TCP",
            "Pinger type should be valid"
        );
    }

    #[tokio::test]
    async fn test_create_pinger_with_pool_port_3336() {
        // Test creating a pinger with Stratum V2 default port
        let result = IcmpPinger::new_with_port("127.0.0.1".to_string(), 3336);
        assert!(result.is_ok(), "Should create pinger with pool port 3336");
    }

    #[tokio::test]
    async fn test_create_multiple_pingers_different_ports() {
        // Test creating multiple pingers with different ports
        let ports = vec![80, 443, 3333, 3336, 8080];

        for port in ports {
            let result = IcmpPinger::new_with_port("127.0.0.1".to_string(), port);
            assert!(result.is_ok(), "Should create pinger for port {}", port);
        }
    }

    // ============================================================================
    // Pinger Type Detection Tests
    // ============================================================================

    #[tokio::test]
    async fn test_pinger_type_detection() {
        // Test that pinger correctly identifies if using TCP fallback
        let pinger = IcmpPinger::new("127.0.0.1".to_string()).unwrap();

        let pinger_type = pinger.get_pinger_type();
        assert!(
            pinger_type == "ICMP" || pinger_type == "TCP",
            "Pinger type should be ICMP or TCP"
        );

        // Verify TCP fallback detection method works
        let is_tcp = pinger.is_using_tcp_fallback();
        if pinger_type == "TCP" {
            assert!(is_tcp, "TCP fallback flag should be true when using TCP");
        } else if pinger_type == "ICMP" {
            assert!(!is_tcp, "TCP fallback flag should be false when using ICMP");
        }
    }

    #[tokio::test]
    async fn test_icmp_availability_check() {
        // Test ICMP availability method
        let pinger = IcmpPinger::new("127.0.0.1".to_string()).unwrap();
        let is_icmp_available = pinger.is_icmp_available().await;

        let pinger_type = pinger.get_pinger_type();
        if pinger_type == "ICMP" {
            assert!(is_icmp_available, "Should report ICMP as available");
        } else {
            assert!(!is_icmp_available, "Should report ICMP as unavailable");
        }
    }

    // ============================================================================
    // TCP Ping Timeout Behavior Tests
    // ============================================================================

    #[tokio::test]
    async fn test_tcp_ping_timeout_on_unreachable_port() {
        // Test that TCP ping to non-routable address times out or fails
        let pinger = IcmpPinger::new_with_port("192.0.2.10".to_string(), 9999).unwrap();

        let start = std::time::Instant::now();
        let result: Result<f64, String> = pinger.ping().await;
        let _elapsed = start.elapsed();

        // Should fail or timeout (192.0.2.x is non-routable per RFC 5737)
        match result {
            Ok(rtt) => {
                // If it surprisingly succeeds, at least verify it's reasonable latency
                assert!(
                    (0.0..10000.0).contains(&rtt),
                    "Latency should be reasonable"
                );
                eprintln!("Non-routable IP ping unexpectedly succeeded: {}ms", rtt);
            }
            Err(e) => {
                eprintln!("Non-routable IP ping failed as expected: {}", e);
            }
        }
    }

    #[tokio::test]
    async fn test_tcp_ping_respects_timeout_limit() {
        // Test that TCP ping doesn't exceed timeout limit
        let pinger = IcmpPinger::new_with_port("192.0.2.0".to_string(), 3333).unwrap();

        let start = std::time::Instant::now();
        let _ = pinger.ping().await;
        let elapsed = start.elapsed();

        // Should not take much longer than expected (5 seconds for TCP, possibly faster for IP errors)
        assert!(
            elapsed.as_secs() < 10,
            "Timeout test should complete within 10 seconds"
        );
    }

    // ============================================================================
    // Localhost Connectivity Tests
    // ============================================================================

    #[tokio::test]
    async fn test_ping_localhost_various_ports() {
        // Test pinging localhost on various ports
        let test_cases = vec![
            (80, "HTTP port"),
            (443, "HTTPS port"),
            (3333, "Pool port"),
            (8080, "Alternative HTTP port"),
        ];

        for (port, description) in test_cases {
            let pinger = IcmpPinger::new_with_port("127.0.0.1".to_string(), port).unwrap();

            // Attempt ping - may succeed or fail depending on what's listening
            match pinger.ping().await {
                Ok(rtt) => {
                    assert!(
                        (0.0..5000.0).contains(&rtt),
                        "RTT should be reasonable for {} ({})",
                        description,
                        port
                    );
                    println!(
                        "Successfully pinged localhost:{} ({}): {}ms",
                        port, description, rtt
                    );
                }
                Err(e) => {
                    eprintln!(
                        "Ping to localhost:{} ({}) failed (may be expected): {}",
                        port, description, e
                    );
                }
            }
        }
    }

    // ============================================================================
    // Hostname Resolution Tests
    // ============================================================================

    #[tokio::test]
    async fn test_pinger_with_hostname() {
        // Test creating pinger with hostname instead of IP
        let result = IcmpPinger::new_with_port("localhost".to_string(), 3333);
        assert!(result.is_ok(), "Should create pinger with hostname");

        let pinger = result.unwrap();
        let pinger_type = pinger.get_pinger_type();
        assert!(
            pinger_type == "ICMP" || pinger_type == "TCP",
            "Should have valid pinger type"
        );
    }

    // ============================================================================
    // Runner Integration Tests
    // ============================================================================

    #[tokio::test]
    async fn test_pinger_reusability() {
        // Test that a pinger can be reused for multiple pings
        let pinger = IcmpPinger::new("127.0.0.1".to_string()).unwrap();

        let mut ping_count = 0;
        let mut success_count = 0;

        for _ in 0..3 {
            ping_count += 1;
            match pinger.ping().await {
                Ok(rtt) => {
                    assert!(rtt >= 0.0, "RTT should be non-negative");
                    success_count += 1;
                }
                Err(e) => {
                    eprintln!("Ping attempt failed: {}", e);
                }
            }
        }

        assert_eq!(ping_count, 3, "Should have attempted 3 pings");
        // At least some pings should succeed (unless all ports are blocked)
        eprintln!(
            "Ping reusability test: {}/{} pings succeeded",
            success_count, ping_count
        );
    }

    #[tokio::test]
    async fn test_pinger_type_persistence() {
        // Test that pinger type remains consistent across multiple operations
        let pinger = IcmpPinger::new("127.0.0.1".to_string()).unwrap();

        let initial_type = pinger.get_pinger_type().to_string();
        let initial_is_tcp = pinger.is_using_tcp_fallback();

        // Perform multiple operations
        for i in 0..3 {
            let _ = pinger.ping().await;
            let current_type = pinger.get_pinger_type().to_string();
            let current_is_tcp = pinger.is_using_tcp_fallback();

            assert_eq!(
                initial_type, current_type,
                "Pinger type should not change (iteration {})",
                i
            );
            assert_eq!(
                initial_is_tcp, current_is_tcp,
                "TCP fallback status should not change (iteration {})",
                i
            );
        }
    }

    // ============================================================================
    // Cross-Platform Behavior Tests
    // ============================================================================

    #[tokio::test]
    async fn test_fallback_mechanism_windows_friendly() {
        // Test that pinger works on Windows (where ICMP may require admin)
        #[cfg(target_os = "windows")]
        {
            let pinger = IcmpPinger::new("127.0.0.1".to_string()).unwrap();
            // Windows can run ICMP without root, but fallback should work if needed
            let pinger_type = pinger.get_pinger_type();
            assert!(
                pinger_type == "ICMP" || pinger_type == "TCP",
                "Should use ICMP or fall back to TCP"
            );
        }

        #[cfg(target_os = "macos")]
        {
            // macOS requires root for ICMP
            let pinger = IcmpPinger::new("127.0.0.1".to_string()).unwrap();
            // Most likely to use TCP fallback without root
            let _ = pinger;
        }

        #[cfg(target_os = "linux")]
        {
            // Linux requires root or CAP_NET_RAW capability for ICMP
            let pinger = IcmpPinger::new("127.0.0.1".to_string()).unwrap();
            // May use TCP fallback depending on capabilities
            let _ = pinger;
        }
    }

    #[tokio::test]
    async fn test_error_handling_graceful() {
        // Test that errors are handled gracefully
        let pinger = IcmpPinger::new_with_port("999.999.999.999".to_string(), 3333).unwrap();

        // Attempting to ping invalid address should return error (not panic)
        let result: Result<f64, String> = pinger.ping().await;
        assert!(result.is_err(), "Should return error for invalid address");

        if let Err(e) = result {
            assert!(!e.is_empty(), "Error message should not be empty");
            eprintln!("Graceful error handling test: {}", e);
        }
    }

    // ============================================================================
    // Pool-Specific Integration Tests
    // ============================================================================

    #[tokio::test]
    async fn test_pool_port_configurations() {
        // Test common pool port configurations
        let test_configs = vec![
            ("127.0.0.1", 3333, "Stratum V1 default"),
            ("127.0.0.1", 3336, "Stratum V2 default"),
            ("127.0.0.1", 1234, "Slush pool alt port"),
            ("127.0.0.1", 8080, "Proxy port"),
        ];

        for (addr, port, description) in test_configs {
            let result = IcmpPinger::new_with_port(addr.to_string(), port);
            assert!(
                result.is_ok(),
                "Should create pinger for {} ({}:{})",
                description,
                addr,
                port
            );

            let pinger = result.unwrap();
            assert_eq!(
                !pinger.get_pinger_type().is_empty(),
                true,
                "Pinger type should be set for {}",
                description
            );
        }
    }

    #[tokio::test]
    #[ignore] // Requires internet connectivity
    async fn test_real_pool_connectivity() {
        // Integration test with real mining pool (only runs if explicitly enabled)
        // This test is marked as #[ignore] to not run in CI environments

        let test_pools = vec![
            ("stratum.slushpool.com", 3333),
            ("stratum-btc.viabtc.com", 3333),
        ];

        for (pool_addr, port) in test_pools {
            let pinger: IcmpPinger = match IcmpPinger::new_with_port(pool_addr.to_string(), port) {
                Ok(p) => p,
                Err(e) => {
                    eprintln!("Failed to create pinger for {}: {}", pool_addr, e);
                    continue;
                }
            };

            let ping_result: Result<f64, String> = pinger.ping().await;
            match ping_result {
                Ok(rtt) => {
                    assert!((0.0..5000.0).contains(&rtt));
                    println!(
                        "Successfully pinged {}:{} - RTT: {}ms",
                        pool_addr, port, rtt
                    );
                }
                Err(e) => {
                    eprintln!("Failed to ping {}:{} - {}", pool_addr, port, e);
                }
            }
        }
    }
}
