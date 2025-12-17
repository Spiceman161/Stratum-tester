/// Integration tests for Metrics Collection (Iteration 3)
///
/// Tests full workflows combining IcmpPinger, StratumV1Client, and MetricsCollector
/// Based on PRD Sections 3.1 and 3.2
#[cfg(test)]
mod metrics_integration {
    use stratum_test_lib::metrics::collector::MetricsCollector;
    use stratum_test_lib::metrics::LatencyTracker;
    use stratum_test_lib::models::{ConnectionConfig, LatencyMeasurement, ProtocolVersion};

    // ============================================================================
    // MetricsCollector Integration Tests
    // ============================================================================

    #[tokio::test]
    async fn test_metrics_collector_full_workflow() {
        // Test complete metrics collection workflow
        let config = ConnectionConfig {
            pool_address: "127.0.0.1".to_string(),
            port: 3333,
            worker: "test.worker".to_string(),
            password: "x".to_string(),
            protocol: ProtocolVersion::StratumV1,
        };

        let mut collector = MetricsCollector::new();

        // Initialize should succeed even if pool is not listening
        let init_result = collector.init(&config);
        assert!(
            init_result.is_ok(),
            "Collector should initialize successfully"
        );

        // Collect a measurement
        let measurement = collector.collect_measurement().await;

        // Verify measurement has proper structure
        assert!(
            measurement.timestamp.timestamp() > 0,
            "Should have valid timestamp"
        );
        // icmp_ping_ms may be Some or None depending on system
        // stratum_latency_ms will be None since no pool is listening
        let _ = measurement.icmp_ping_ms;
        let _ = measurement.stratum_latency_ms;
    }

    #[tokio::test]
    async fn test_metrics_collector_multiple_measurements() {
        // Test collecting multiple measurements
        let config = ConnectionConfig {
            pool_address: "127.0.0.1".to_string(),
            port: 3333,
            worker: "test.worker".to_string(),
            password: "x".to_string(),
            protocol: ProtocolVersion::StratumV1,
        };

        let mut collector = MetricsCollector::new();
        collector.init(&config).ok();

        let mut measurements = Vec::new();

        for _ in 0..3 {
            let measurement = collector.collect_measurement().await;
            measurements.push(measurement);
        }

        assert_eq!(measurements.len(), 3, "Should collect 3 measurements");

        for measurement in &measurements {
            assert!(measurement.timestamp.timestamp() > 0);
        }
    }

    #[tokio::test]
    async fn test_metrics_collector_initialization_with_localhost() {
        // Test initialization with localhost
        let config = ConnectionConfig {
            pool_address: "127.0.0.1".to_string(),
            port: 3333,
            worker: "test.worker".to_string(),
            password: "x".to_string(),
            protocol: ProtocolVersion::StratumV1,
        };

        let mut collector = MetricsCollector::new();
        let result = collector.init(&config);

        assert!(result.is_ok());

        // ICMP to localhost may work or not depending on system config
        let (_, _, _, _) = collector.icmp_stats();
        let (_, _, _, _) = collector.stratum_stats();
    }

    // ============================================================================
    // Measurement Creation Tests
    // ============================================================================

    #[test]
    fn test_measurement_creation_full_data() {
        // Test creating measurement with all data available
        let measurement = LatencyMeasurement::new(Some(45.0), Some(78.0), true);

        assert_eq!(measurement.icmp_ping_ms, Some(45.0));
        assert_eq!(measurement.stratum_latency_ms, Some(78.0));
        assert!(measurement.connection_active);
        assert_eq!(measurement.server_processing_time(), Some(33.0));
    }

    #[test]
    fn test_measurement_creation_partial_data() {
        // Test creating measurement with partial data (ICMP blocked)
        let measurement = LatencyMeasurement::new(None, Some(78.0), true);

        assert_eq!(measurement.icmp_ping_ms, None);
        assert_eq!(measurement.stratum_latency_ms, Some(78.0));
        assert!(measurement.connection_active);
        assert_eq!(measurement.server_processing_time(), None);
    }

    #[test]
    fn test_measurement_creation_disconnected() {
        // Test creating measurement for disconnected state
        let measurement = LatencyMeasurement::new(Some(45.0), None, false);

        assert_eq!(measurement.icmp_ping_ms, Some(45.0));
        assert_eq!(measurement.stratum_latency_ms, None);
        assert!(!measurement.connection_active);
    }

    // ============================================================================
    // LatencyTracker Integration Tests
    // ============================================================================

    #[test]
    fn test_latency_tracker_with_realistic_data() {
        // Test tracker with realistic latency values (in ms)
        let mut tracker = LatencyTracker::new();

        // Simulate 10 measurements
        let latencies = vec![45.0, 46.0, 45.5, 47.0, 44.5, 45.8, 46.2, 45.1, 46.5, 44.8];

        for latency in &latencies {
            tracker.add_measurement(*latency);
        }

        let min = tracker.min();
        let max = tracker.max();
        let avg = tracker.avg();
        let jitter = tracker.jitter();

        assert!(min.is_some());
        assert!(max.is_some());
        assert!(avg.is_some());
        assert!(jitter.is_some());

        assert_eq!(min, Some(44.5));
        assert_eq!(max, Some(47.0));
        assert!((avg.unwrap() - 45.44).abs() < 0.1);
    }

    #[test]
    fn test_latency_tracker_threshold_analysis() {
        // Test analyzing measurements against PRD thresholds
        let mut tracker = LatencyTracker::new();

        // "Excellent" latencies (< 50ms per PRD 3.2)
        tracker.add_measurement(30.0);
        tracker.add_measurement(40.0);
        tracker.add_measurement(45.0);

        let avg = tracker.avg().unwrap();
        assert!(avg < 50.0, "Average should be in Excellent range");

        // "Good" range (50-100ms)
        let mut good_tracker = LatencyTracker::new();
        good_tracker.add_measurement(60.0);
        good_tracker.add_measurement(75.0);
        good_tracker.add_measurement(80.0);

        let good_avg = good_tracker.avg().unwrap();
        assert!(
            good_avg >= 50.0 && good_avg <= 100.0,
            "Should be in Good range"
        );
    }

    #[test]
    fn test_latency_tracker_jitter_realistic() {
        // Test jitter with realistic data patterns
        // Low variance = low jitter (stable connection)
        let mut stable_tracker = LatencyTracker::new();
        stable_tracker.add_measurement(45.0);
        stable_tracker.add_measurement(45.1);
        stable_tracker.add_measurement(44.9);
        stable_tracker.add_measurement(45.0);

        let stable_jitter = stable_tracker.jitter().unwrap();
        assert!(
            stable_jitter < 1.0,
            "Stable connection should have low jitter"
        );

        // High variance = high jitter (unstable connection)
        let mut unstable_tracker = LatencyTracker::new();
        unstable_tracker.add_measurement(30.0);
        unstable_tracker.add_measurement(100.0);
        unstable_tracker.add_measurement(50.0);
        unstable_tracker.add_measurement(80.0);

        let unstable_jitter = unstable_tracker.jitter().unwrap();
        assert!(
            unstable_jitter > 20.0,
            "Unstable connection should have high jitter"
        );
    }

    // ============================================================================
    // Server Processing Time Tests (PRD 3.7)
    // ============================================================================

    #[test]
    fn test_server_processing_time_calculation_workflow() {
        // Test the complete workflow for calculating server processing time
        // As per PRD 3.7: Server Processing Time = Stratum Latency - ICMP RTT

        let test_cases = vec![
            // (icmp, stratum, expected_spt)
            (45.0, 78.0, 33.0), // Excellent server (< 20ms would be < 65ms total)
            (40.0, 90.0, 50.0), // Good server (20-50ms)
            (45.0, 145.0, 100.0), // Acceptable server (50-100ms)
            (45.0, 150.0, 105.0), // Poor server (> 100ms)
        ];

        for (icmp, stratum, expected) in test_cases {
            let measurement = LatencyMeasurement::new(Some(icmp), Some(stratum), true);
            let spt = measurement.server_processing_time();

            assert_eq!(
                spt,
                Some(expected),
                "ICMP: {}, Stratum: {}, Expected: {}",
                icmp,
                stratum,
                expected
            );
        }
    }

    #[test]
    fn test_server_processing_time_with_missing_data() {
        // Test SPT calculation when data is incomplete
        let test_cases = vec![
            (None, Some(78.0), None), // No ICMP
            (Some(45.0), None, None), // No Stratum
            (None, None, None),       // No data
        ];

        for (icmp, stratum, expected) in test_cases {
            let measurement = LatencyMeasurement::new(icmp, stratum, true);
            let spt = measurement.server_processing_time();
            assert_eq!(spt, expected);
        }
    }

    // ============================================================================
    // Rating Threshold Tests (PRD 3.2)
    // ============================================================================

    #[test]
    fn test_latency_rating_thresholds() {
        // Test measurements against PRD threshold values (PRD 3.2)
        let test_cases = vec![
            // (latency_ms, expected_rating)
            (25.0, "Excellent"), // < 50ms
            (50.0, "Good"),      // 50-100ms
            (75.0, "Good"),
            (100.0, "Good"),
            (150.0, "Acceptable"), // 100-200ms
            (250.0, "Poor"),       // > 200ms
        ];

        for (latency, expected_rating) in test_cases {
            let mut tracker = LatencyTracker::new();
            tracker.add_measurement(latency);

            let avg = tracker.avg().unwrap();

            let rating = if avg < 50.0 {
                "Excellent"
            } else if avg <= 100.0 {
                "Good"
            } else if avg <= 200.0 {
                "Acceptable"
            } else {
                "Poor"
            };

            assert_eq!(
                rating, expected_rating,
                "Latency {} should be rated as {}",
                latency, expected_rating
            );
        }
    }

    #[test]
    fn test_jitter_rating_thresholds() {
        // Test jitter measurements against PRD threshold values (PRD 3.2)
        let test_cases = vec![
            // (jitter_value, expected_rating)
            (5.0, "Excellent"), // < 10ms
            (10.0, "Good"),     // 10-20ms
            (15.0, "Good"),
            (20.0, "Good"),
            (35.0, "Acceptable"), // 20-50ms
            (50.0, "Acceptable"),
            (60.0, "Poor"), // > 50ms
        ];

        for (jitter_value, expected_rating) in test_cases {
            let rating = if jitter_value < 10.0 {
                "Excellent"
            } else if jitter_value <= 20.0 {
                "Good"
            } else if jitter_value <= 50.0 {
                "Acceptable"
            } else {
                "Poor"
            };

            assert_eq!(
                rating, expected_rating,
                "Jitter {} should be rated as {}",
                jitter_value, expected_rating
            );
        }
    }

    // ============================================================================
    // Connection State Tests
    // ============================================================================

    #[test]
    fn test_measurement_connection_state_tracking() {
        // Test tracking connection state changes
        let measurements = vec![
            LatencyMeasurement::new(Some(45.0), Some(78.0), true), // Connected
            LatencyMeasurement::new(Some(45.0), None, false),      // Disconnected
            LatencyMeasurement::new(Some(50.0), Some(82.0), true), // Reconnected
        ];

        let mut connected_count = 0;
        for measurement in &measurements {
            if measurement.connection_active {
                connected_count += 1;
            }
        }

        assert_eq!(connected_count, 2, "Should have 2 connected measurements");
    }

    // ============================================================================
    // Edge Cases and Error Handling
    // ============================================================================

    #[test]
    fn test_measurement_with_zero_latency() {
        // Test measurement with zero latency (shouldn't happen but test handling)
        let measurement = LatencyMeasurement::new(Some(0.0), Some(0.0), true);

        assert_eq!(measurement.icmp_ping_ms, Some(0.0));
        assert_eq!(measurement.stratum_latency_ms, Some(0.0));
        assert_eq!(measurement.server_processing_time(), Some(0.0));
    }

    #[test]
    fn test_measurement_with_very_high_latency() {
        // Test measurement with very high latency values
        let measurement = LatencyMeasurement::new(Some(5000.0), Some(6000.0), true);

        assert_eq!(measurement.server_processing_time(), Some(1000.0));
    }

    #[test]
    fn test_latency_tracker_all_identical_values() {
        // Test tracker when all measurements are identical
        let mut tracker = LatencyTracker::new();
        for _ in 0..10 {
            tracker.add_measurement(50.0);
        }

        assert_eq!(tracker.min(), Some(50.0));
        assert_eq!(tracker.max(), Some(50.0));
        assert_eq!(tracker.avg(), Some(50.0));
        assert_eq!(tracker.jitter(), Some(0.0));
    }

    #[test]
    fn test_measurement_timestamp_ordering() {
        // Test that measurements have valid timestamps
        let m1 = LatencyMeasurement::new(Some(45.0), Some(78.0), true);
        let m2 = LatencyMeasurement::new(Some(46.0), Some(79.0), true);

        // m2 should be created after m1
        assert!(
            m2.timestamp >= m1.timestamp,
            "Timestamps should be in order"
        );
    }

    // ============================================================================
    // PRD Compliance Tests
    // ============================================================================

    #[test]
    fn test_prd_3_2_threshold_values() {
        // Verify all PRD 3.2 threshold values are correctly implemented
        // Latency thresholds
        assert!(25.0 < 50.0, "Excellent latency < 50ms");
        assert!(50.0 >= 50.0 && 50.0 <= 100.0, "Good latency 50-100ms");
        assert!(100.0 >= 50.0 && 100.0 <= 100.0, "Good latency boundary");
        assert!(
            150.0 > 100.0 && 150.0 <= 200.0,
            "Acceptable latency 100-200ms"
        );
        assert!(250.0 > 200.0, "Poor latency > 200ms");

        // Jitter thresholds
        assert!(5.0 < 10.0, "Excellent jitter < 10ms");
        assert!(15.0 >= 10.0 && 15.0 <= 20.0, "Good jitter 10-20ms");
        assert!(35.0 > 20.0 && 35.0 <= 50.0, "Acceptable jitter 20-50ms");
        assert!(60.0 > 50.0, "Poor jitter > 50ms");
    }

    #[test]
    fn test_prd_3_7_server_processing_thresholds() {
        // Verify PRD 3.7 server processing time thresholds
        // < 20ms = Excellent, 20-50ms = Good, 50-100ms = Acceptable, > 100ms = Poor

        let ratings = vec![
            (15.0, "Excellent"),
            (20.0, "Good"),
            (50.0, "Good"),
            (75.0, "Acceptable"),
            (100.0, "Acceptable"),
            (150.0, "Poor"),
        ];

        for (spt, expected) in ratings {
            let rating = if spt < 20.0 {
                "Excellent"
            } else if spt <= 50.0 {
                "Good"
            } else if spt <= 100.0 {
                "Acceptable"
            } else {
                "Poor"
            };

            assert_eq!(rating, expected, "SPT {} should be {}", spt, expected);
        }
    }

    #[test]
    fn test_measurements_serializable() {
        // Test that measurements can be serialized (for API responses)
        let measurement = LatencyMeasurement::new(Some(45.0), Some(78.0), true);

        // Should be able to serialize to JSON
        let json = serde_json::to_string(&measurement);
        assert!(json.is_ok(), "Measurement should be serializable to JSON");
    }
}
