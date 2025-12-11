/// Integration tests for Tauri IPC commands
///
/// Tests the complete workflow of the StratumTest application through Tauri commands:
/// - start_test (configuration validation, session creation)
/// - get_current_metrics (real-time dashboard data)
/// - stop_test (session termination)
/// - get_report (report generation from accumulated data)
/// - export_report (format-specific export)
///
/// These tests verify the integration between frontend commands and backend state management.
use stratum_test_lib::models::*;
use uuid::Uuid;

// Note: These are unit-level integration tests that test the command logic
// without running the actual Tauri application. For full E2E testing with
// real network operations, see stratumtest_e2e_integration.rs

mod ipc_commands {
    use super::*;

    // ========================================================================
    // HELPER FUNCTIONS
    // ========================================================================

    fn valid_config() -> ConnectionConfig {
        ConnectionConfig {
            pool_address: "stratum.example.com".to_string(),
            port: 3333,
            worker: "wallet.worker1".to_string(),
            password: "x".to_string(),
            protocol: ProtocolVersion::StratumV1,
            test_duration_secs: 300,
        }
    }

    fn invalid_config_no_pool() -> ConnectionConfig {
        ConnectionConfig {
            pool_address: String::new(),
            port: 3333,
            worker: "wallet.worker1".to_string(),
            password: "x".to_string(),
            protocol: ProtocolVersion::StratumV1,
            test_duration_secs: 300,
        }
    }

    fn invalid_config_invalid_port() -> ConnectionConfig {
        ConnectionConfig {
            pool_address: "stratum.example.com".to_string(),
            port: 0,
            worker: "wallet.worker1".to_string(),
            password: "x".to_string(),
            protocol: ProtocolVersion::StratumV1,
            test_duration_secs: 300,
        }
    }

    fn invalid_config_too_short_duration() -> ConnectionConfig {
        ConnectionConfig {
            pool_address: "stratum.example.com".to_string(),
            port: 3333,
            worker: "wallet.worker1".to_string(),
            password: "x".to_string(),
            protocol: ProtocolVersion::StratumV1,
            test_duration_secs: 30, // Less than 60 seconds
        }
    }

    // ========================================================================
    // START_TEST COMMAND TESTS
    // ========================================================================

    #[test]
    fn test_start_test_valid_config() {
        let config = valid_config();

        // Validation should pass
        let result = config.validate();
        assert!(result.is_ok(), "Valid config should pass validation");
    }

    #[test]
    fn test_start_test_invalid_pool_address() {
        let config = invalid_config_no_pool();

        let result = config.validate();
        assert!(result.is_err(), "Empty pool address should fail validation");

        match result {
            Err(ModelError::InvalidPoolAddress(_)) => {} // Expected
            _ => panic!("Expected InvalidPoolAddress error"),
        }
    }

    #[test]
    fn test_start_test_invalid_port() {
        let config = invalid_config_invalid_port();

        let result = config.validate();
        assert!(result.is_err(), "Port 0 should fail validation");

        match result {
            Err(ModelError::InvalidPort(0)) => {} // Expected
            _ => panic!("Expected InvalidPort error"),
        }
    }

    #[test]
    fn test_start_test_invalid_duration() {
        let config = invalid_config_too_short_duration();

        let result = config.validate();
        assert!(
            result.is_err(),
            "Duration < 60 seconds should fail validation"
        );

        match result {
            Err(ModelError::InvalidDuration(_)) => {} // Expected
            _ => panic!("Expected InvalidDuration error"),
        }
    }

    #[test]
    fn test_start_test_creates_session() {
        let config = valid_config();
        assert!(config.validate().is_ok());

        let session = TestSession::new(config);

        // Verify session is properly initialized
        assert_eq!(session.status, SessionStatus::Running);
        assert!(session.end_time.is_none());
        assert_eq!(session.jobs_received, 0);
        assert!(session.measurements.is_empty());
        assert!(session.events.is_empty());
    }

    #[test]
    fn test_start_test_session_id_unique() {
        let config1 = valid_config();
        let config2 = valid_config();

        let session1 = TestSession::new(config1);
        let session2 = TestSession::new(config2);

        assert_ne!(session1.id, session2.id);
    }

    // ========================================================================
    // GET_CURRENT_METRICS COMMAND TESTS
    // ========================================================================

    #[test]
    fn test_get_current_metrics_running_session() {
        let config = valid_config();
        let session = TestSession::new(config);

        let metrics = session.get_current_metrics();
        assert_eq!(metrics.status, SessionStatus::Running);
        assert!(metrics.elapsed_secs >= 0);
    }

    #[test]
    fn test_get_current_metrics_with_measurements() {
        let config = valid_config();
        let mut session = TestSession::new(config);

        // Add measurements
        session.add_measurement(LatencyMeasurement::new(Some(50.0), Some(60.0), true));
        session.add_measurement(LatencyMeasurement::new(Some(52.0), Some(62.0), true));

        let metrics = session.get_current_metrics();
        assert_eq!(metrics.icmp_current_ms, Some(52.0)); // Latest value
        assert_eq!(metrics.stratum_current_ms, Some(62.0));
        assert_eq!(metrics.connection_active, true);
    }

    #[test]
    fn test_get_current_metrics_disconnected() {
        let config = valid_config();
        let mut session = TestSession::new(config);

        // Add measurement showing disconnection
        session.add_measurement(LatencyMeasurement::new(None, None, false));

        let metrics = session.get_current_metrics();
        assert_eq!(metrics.connection_active, false);
    }

    #[test]
    fn test_get_current_metrics_jobs_count() {
        let config = valid_config();
        let mut session = TestSession::new(config);

        session.record_job("job1".to_string());
        session.record_job("job2".to_string());
        session.record_job("job3".to_string());

        let metrics = session.get_current_metrics();
        assert_eq!(metrics.jobs_received, 3);
    }

    #[test]
    fn test_get_current_metrics_disconnects_count() {
        let config = valid_config();
        let mut session = TestSession::new(config);

        // Add disconnect events
        session.add_event(ConnectionEvent::new(
            EventType::Disconnected {
                classification: DisconnectType::NetworkError {
                    error_code: None,
                    error_message: "test".to_string(),
                },
            },
            None,
        ));
        session.add_event(ConnectionEvent::new(
            EventType::Disconnected {
                classification: DisconnectType::PoolIdleTimeout {
                    idle_duration_sec: 600,
                },
            },
            None,
        ));

        let metrics = session.get_current_metrics();
        assert_eq!(metrics.total_disconnects, 2);
    }

    #[test]
    fn test_get_current_metrics_session_id() {
        let config = valid_config();
        let session = TestSession::new(config);
        let session_id = session.id.to_string();

        let metrics = session.get_current_metrics();
        assert_eq!(metrics.session_id, session_id);
    }

    // ========================================================================
    // STOP_TEST COMMAND TESTS
    // ========================================================================

    #[test]
    fn test_stop_test_changes_status() {
        let config = valid_config();
        let mut session = TestSession::new(config);

        assert_eq!(session.status, SessionStatus::Running);
        session.stop();
        assert_eq!(session.status, SessionStatus::Stopped);
    }

    #[test]
    fn test_stop_test_sets_end_time() {
        let config = valid_config();
        let mut session = TestSession::new(config);

        assert!(session.end_time.is_none());
        session.stop();
        assert!(session.end_time.is_some());
    }

    // ========================================================================
    // GET_REPORT COMMAND TESTS
    // ========================================================================

    #[test]
    fn test_get_report_insufficient_data() {
        let config = valid_config();
        let session = TestSession::new(config);

        let result = session.generate_report();
        assert!(result.is_err());
        assert!(matches!(result, Err(ModelError::InsufficientData)));
    }

    #[test]
    fn test_get_report_with_measurements() {
        let config = valid_config();
        let mut session = TestSession::new(config);

        // Add measurements
        session.add_measurement(LatencyMeasurement::new(Some(45.0), Some(55.0), true));
        session.add_measurement(LatencyMeasurement::new(Some(50.0), Some(60.0), true));
        session.add_measurement(LatencyMeasurement::new(Some(48.0), Some(58.0), true));

        let report = session.generate_report().unwrap();

        // Verify statistics
        assert_eq!(report.icmp_min_ms, 45.0);
        assert_eq!(report.icmp_max_ms, 50.0);
        assert!(report.icmp_avg_ms > 45.0 && report.icmp_avg_ms < 51.0);

        assert_eq!(report.stratum_min_ms, 55.0);
        assert_eq!(report.stratum_max_ms, 60.0);
    }

    #[test]
    fn test_get_report_includes_config() {
        let config = valid_config();
        let mut session = TestSession::new(config.clone());

        session.add_measurement(LatencyMeasurement::new(Some(50.0), Some(60.0), true));

        let report = session.generate_report().unwrap();
        assert_eq!(report.config.pool_address, config.pool_address);
        assert_eq!(report.config.port, config.port);
        assert_eq!(report.config.worker, config.worker);
    }

    #[test]
    fn test_get_report_includes_ratings() {
        let config = valid_config();
        let mut session = TestSession::new(config);

        // Add excellent metrics
        for _ in 0..10 {
            session.add_measurement(LatencyMeasurement::new(Some(40.0), Some(50.0), true));
        }

        let report = session.generate_report().unwrap();

        // Excellent latency should give excellent network rating
        assert_eq!(report.network_rating, Rating::Excellent);
        assert!(report.overall_score >= 85);
    }

    #[test]
    fn test_get_report_includes_disconnect_stats() {
        let config = valid_config();
        let mut session = TestSession::new(config);

        // Add events
        session.add_event(ConnectionEvent::new(
            EventType::Disconnected {
                classification: DisconnectType::NetworkError {
                    error_code: Some(54),
                    error_message: "Connection reset".to_string(),
                },
            },
            None,
        ));
        session.add_event(ConnectionEvent::new(
            EventType::Disconnected {
                classification: DisconnectType::PoolIdleTimeout {
                    idle_duration_sec: 600,
                },
            },
            None,
        ));

        // Add measurement for report generation
        session.add_measurement(LatencyMeasurement::new(Some(50.0), Some(60.0), true));

        let report = session.generate_report().unwrap();
        assert_eq!(report.disconnect_stats.network_errors, 1);
        assert_eq!(report.disconnect_stats.pool_idle_timeouts, 1);
        assert_eq!(report.disconnect_stats.total, 2);
    }

    #[test]
    fn test_get_report_overall_score_calculation() {
        let config = valid_config();
        let mut session = TestSession::new(config);

        // Add excellent measurements
        for _ in 0..20 {
            session.add_measurement(LatencyMeasurement::new(Some(40.0), Some(50.0), true));
        }

        let report = session.generate_report().unwrap();

        // Overall score should be based on:
        // - Network: 40% (excellent = 95)
        // - Stability: 30% (excellent = 95)
        // - Packet Loss: 20% (excellent = 95)
        // - Jitter: 10% (excellent = 95)
        // Score = 0.4*95 + 0.3*95 + 0.2*95 + 0.1*95 = 95
        assert!(report.overall_score >= 90);
    }

    #[test]
    fn test_get_report_pool_connection_string() {
        let config = valid_config();
        let mut session = TestSession::new(config);

        session.add_measurement(LatencyMeasurement::new(Some(50.0), Some(60.0), true));

        let report = session.generate_report().unwrap();
        assert_eq!(
            report.pool_connection_string(),
            "stratum+tcp://stratum.example.com:3333"
        );
    }

    // ========================================================================
    // WORKFLOW INTEGRATION TESTS
    // ========================================================================

    #[test]
    fn test_complete_test_lifecycle() {
        let config = valid_config();
        assert!(config.validate().is_ok());

        // 1. Create session (start_test)
        let mut session = TestSession::new(config);
        let session_id = session.id;

        // 2. Simulate some activity
        session.add_measurement(LatencyMeasurement::new(Some(50.0), Some(60.0), true));
        session.record_job("job1".to_string());
        session.add_measurement(LatencyMeasurement::new(Some(48.0), Some(58.0), true));
        session.record_job("job2".to_string());

        // 3. Get current metrics (get_current_metrics)
        let metrics = session.get_current_metrics();
        assert_eq!(metrics.session_id, session_id.to_string());
        assert_eq!(metrics.jobs_received, 2);
        assert_eq!(metrics.status, SessionStatus::Running);

        // 4. Stop test (stop_test)
        session.stop();
        assert_eq!(session.status, SessionStatus::Stopped);

        // 5. Generate report (get_report)
        let report = session.generate_report().unwrap();
        assert_eq!(report.session_id, session_id);
        assert_eq!(report.total_jobs_received, 2);
    }

    #[test]
    fn test_poor_network_conditions() {
        let config = valid_config();
        let mut session = TestSession::new(config);

        // Simulate poor network (high latency, some packet loss)
        for _ in 0..5 {
            session.add_measurement(LatencyMeasurement::new(Some(250.0), Some(260.0), true));
        }
        for _ in 0..5 {
            session.add_measurement(LatencyMeasurement::new(None, None, false));
            // Packet loss
        }

        let report = session.generate_report().unwrap();

        // Should show poor rating
        assert_eq!(report.network_rating, Rating::Poor);
        assert_eq!(report.packet_loss_percent, 50.0);
        assert!(report.overall_score < 70);
    }

    #[test]
    fn test_acceptable_network_conditions() {
        let config = valid_config();
        let mut session = TestSession::new(config);

        // Simulate acceptable network
        for _ in 0..10 {
            session.add_measurement(LatencyMeasurement::new(Some(120.0), Some(130.0), true));
        }

        let report = session.generate_report().unwrap();

        // Should show acceptable rating
        assert_eq!(report.network_rating, Rating::Acceptable);
        assert_eq!(report.packet_loss_percent, 0.0);
        assert!(report.overall_score >= 50 && report.overall_score < 85);
    }

    #[test]
    fn test_stratum_v2_config() {
        let mut config = valid_config();
        config.protocol = ProtocolVersion::StratumV2;
        config.port = 3336; // V2 default port

        assert!(config.validate().is_ok());

        let session = TestSession::new(config);
        assert_eq!(session.config.protocol, ProtocolVersion::StratumV2);
    }

    // ========================================================================
    // ERROR HANDLING & EDGE CASES
    // ========================================================================

    #[test]
    fn test_multiple_measurements_rapid_fire() {
        let config = valid_config();
        let mut session = TestSession::new(config);

        // Add 100 rapid measurements
        for i in 0..100 {
            let latency = 50.0 + (i as f64 * 0.1);
            session.add_measurement(LatencyMeasurement::new(
                Some(latency),
                Some(latency + 10.0),
                true,
            ));
        }

        let report = session.generate_report().unwrap();
        assert_eq!(report.icmp_min_ms, 50.0);
        assert!(report.icmp_avg_ms > 50.0);
    }

    #[test]
    fn test_mixed_connectivity_status() {
        let config = valid_config();
        let mut session = TestSession::new(config);

        // Simulate connection drops
        session.add_measurement(LatencyMeasurement::new(Some(50.0), Some(60.0), true));
        session.add_measurement(LatencyMeasurement::new(None, None, false));
        session.add_measurement(LatencyMeasurement::new(None, None, false));
        session.add_measurement(LatencyMeasurement::new(Some(50.0), Some(60.0), true));

        // Set explicit end_time to ensure duration > 0
        let start = session.start_time;
        session.end_time = Some(start + chrono::Duration::seconds(60));

        let report = session.generate_report().unwrap();
        assert_eq!(report.uptime_percent, 50.0);
        assert_eq!(report.packet_loss_percent, 50.0);
    }

    #[test]
    fn test_classification_all_types() {
        // Test all disconnect classification types

        // 1. NetworkError
        let net_err = DisconnectType::classify(
            false,
            None,
            Some(chrono::Duration::seconds(60)),
            Some((54, "Connection reset".to_string())),
        );
        assert!(matches!(net_err, DisconnectType::NetworkError { .. }));

        // 2. PoolIdleTimeout
        let idle =
            DisconnectType::classify(false, None, Some(chrono::Duration::seconds(600)), None);
        assert!(matches!(idle, DisconnectType::PoolIdleTimeout { .. }));

        // 3. PoolRequested
        let requested = DisconnectType::classify(
            true,
            Some((Some("new.pool.com".to_string()), Some(3333), 5)),
            None,
            None,
        );
        assert!(matches!(requested, DisconnectType::PoolRequested { .. }));
    }

    #[test]
    fn test_protocol_version_display() {
        assert_eq!(ProtocolVersion::StratumV1.to_string(), "Stratum V1");
        assert_eq!(ProtocolVersion::StratumV2.to_string(), "Stratum V2");
    }

    #[test]
    fn test_export_format_serialization() {
        // Test that export formats can be serialized/deserialized
        let formats = vec![ExportFormat::Html, ExportFormat::Pdf, ExportFormat::Png];

        for format in formats {
            let json = serde_json::to_string(&format).unwrap();
            let _deserialized: ExportFormat = serde_json::from_str(&json).unwrap();
        }
    }
}
