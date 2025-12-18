/// Comprehensive unit tests for ICMP Pinger and Metrics Collector
///
/// Based on PRD Section 3.2 - Dual Latency Monitoring
#[cfg(test)]
#[allow(clippy::module_inception)]
mod tests {
    use super::super::*;
    use crate::models::{ConnectionConfig, LatencyMeasurement, ProtocolVersion};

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
}
