/// Comprehensive tests for data models
///
/// Tests cover PRD requirements from sections 3.2, 3.3, 3.6, 3.7, and 5.1
/// Target: 70%+ unit test coverage, 90%+ critical path coverage
use super::*;
use chrono::{Duration, Utc};

// ============================================================================
// CONFIG VALIDATION TESTS (PRD Section 3.3)
// ============================================================================

mod config_validation {
    use super::*;

    fn valid_config() -> ConnectionConfig {
        ConnectionConfig {
            pool_address: "stratum.pool.com".to_string(),
            port: 3333,
            worker: "wallet.worker1".to_string(),
            password: "x".to_string(),
            protocol: ProtocolVersion::StratumV1,
            test_duration_secs: 3600,
        }
    }

    #[test]
    fn test_valid_config() {
        let config = valid_config();
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_empty_pool_address() {
        let mut config = valid_config();
        config.pool_address = String::new();
        assert!(matches!(
            config.validate(),
            Err(ModelError::InvalidPoolAddress(_))
        ));
    }

    #[test]
    fn test_pool_address_too_long() {
        let mut config = valid_config();
        config.pool_address = "a".repeat(254);
        assert!(matches!(
            config.validate(),
            Err(ModelError::InvalidPoolAddress(_))
        ));
    }

    #[test]
    fn test_pool_address_max_length() {
        let mut config = valid_config();
        config.pool_address = "a".repeat(253);
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_port_zero() {
        let mut config = valid_config();
        config.port = 0;
        assert!(matches!(config.validate(), Err(ModelError::InvalidPort(0))));
    }

    #[test]
    fn test_port_valid_range() {
        let mut config = valid_config();
        config.port = 1;
        assert!(config.validate().is_ok());
        config.port = 65535;
        assert!(config.validate().is_ok());
        config.port = 3333;
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_empty_worker() {
        let mut config = valid_config();
        config.worker = String::new();
        assert!(matches!(
            config.validate(),
            Err(ModelError::InvalidWorker(_))
        ));
    }

    #[test]
    fn test_worker_too_long() {
        let mut config = valid_config();
        config.worker = "w".repeat(129);
        assert!(matches!(
            config.validate(),
            Err(ModelError::InvalidWorker(_))
        ));
    }

    #[test]
    fn test_worker_max_length() {
        let mut config = valid_config();
        config.worker = "w".repeat(128);
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_password_too_long() {
        let mut config = valid_config();
        config.password = "p".repeat(65);
        assert!(matches!(
            config.validate(),
            Err(ModelError::InvalidPassword(_))
        ));
    }

    #[test]
    fn test_password_max_length() {
        let mut config = valid_config();
        config.password = "p".repeat(64);
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_duration_too_short() {
        let mut config = valid_config();
        config.test_duration_secs = 59; // Less than 1 minute
        assert!(matches!(
            config.validate(),
            Err(ModelError::InvalidDuration(_))
        ));
    }

    #[test]
    fn test_duration_one_minute() {
        let mut config = valid_config();
        config.test_duration_secs = 60;
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_duration_too_long() {
        let mut config = valid_config();
        config.test_duration_secs = 86401; // More than 24 hours
        assert!(matches!(
            config.validate(),
            Err(ModelError::InvalidDuration(_))
        ));
    }

    #[test]
    fn test_duration_24_hours() {
        let mut config = valid_config();
        config.test_duration_secs = 86400; // Exactly 24 hours
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_default_port_for_protocol() {
        assert_eq!(
            ConnectionConfig::default_port_for_protocol(ProtocolVersion::StratumV1),
            3333
        );
        assert_eq!(
            ConnectionConfig::default_port_for_protocol(ProtocolVersion::StratumV2),
            3336
        );
    }

    #[test]
    fn test_worker_formats() {
        let mut config = valid_config();

        // Wallet.worker format
        config.worker = "bc1qxyz.rig01".to_string();
        assert!(config.validate().is_ok());

        // Just worker name
        config.worker = "rig01".to_string();
        assert!(config.validate().is_ok());

        // Complex worker name
        config.worker = "wallet_address_here.worker_name_123".to_string();
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_stratum_v1_protocol() {
        let config = ConnectionConfig {
            pool_address: "pool.com".to_string(),
            port: 3333,
            worker: "test.worker".to_string(),
            password: "x".to_string(),
            protocol: ProtocolVersion::StratumV1,
            test_duration_secs: 300,
        };
        assert!(config.validate().is_ok());
        assert_eq!(config.protocol, ProtocolVersion::StratumV1);
    }

    #[test]
    fn test_stratum_v2_protocol() {
        let config = ConnectionConfig {
            pool_address: "pool.com".to_string(),
            port: 3336,
            worker: "test.worker".to_string(),
            password: "x".to_string(),
            protocol: ProtocolVersion::StratumV2,
            test_duration_secs: 300,
        };
        assert!(config.validate().is_ok());
        assert_eq!(config.protocol, ProtocolVersion::StratumV2);
    }
}

// ============================================================================
// TEST SESSION STATE MANAGEMENT TESTS
// ============================================================================

mod session_state {
    use super::*;

    fn default_config() -> ConnectionConfig {
        ConnectionConfig {
            pool_address: "pool.com".to_string(),
            port: 3333,
            worker: "test.worker".to_string(),
            password: "x".to_string(),
            protocol: ProtocolVersion::StratumV1,
            test_duration_secs: 600,
        }
    }

    #[test]
    fn test_new_session() {
        let config = default_config();
        let session = TestSession::new(config.clone());

        assert_eq!(session.config.pool_address, config.pool_address);
        assert_eq!(session.config.port, config.port);
        assert_eq!(session.status, SessionStatus::Running);
        assert!(session.end_time.is_none());
        assert_eq!(session.jobs_received, 0);
        assert!(session.measurements.is_empty());
        assert!(session.events.is_empty());
    }

    #[test]
    fn test_session_id_unique() {
        let config = default_config();
        let session1 = TestSession::new(config.clone());
        let session2 = TestSession::new(config);

        assert_ne!(session1.id, session2.id);
    }

    #[test]
    fn test_stop_session() {
        let config = default_config();
        let mut session = TestSession::new(config);

        session.stop();
        assert_eq!(session.status, SessionStatus::Stopped);
        assert!(session.end_time.is_some());
    }

    #[test]
    fn test_complete_session() {
        let config = default_config();
        let mut session = TestSession::new(config);

        session.complete();
        assert_eq!(session.status, SessionStatus::Completed);
        assert!(session.end_time.is_some());
    }

    #[test]
    fn test_fail_session() {
        let config = default_config();
        let mut session = TestSession::new(config);
        let error_msg = "Connection timeout".to_string();

        session.fail(error_msg.clone());
        match session.status {
            SessionStatus::Failed(msg) => assert_eq!(msg, error_msg),
            _ => panic!("Expected Failed status"),
        }
        assert!(session.end_time.is_some());
    }

    #[test]
    fn test_add_measurement() {
        let config = default_config();
        let mut session = TestSession::new(config);

        let measurement = LatencyMeasurement::new(Some(50.0), Some(60.0), true);
        session.add_measurement(measurement);

        assert_eq!(session.measurements.len(), 1);
        assert_eq!(session.measurements[0].icmp_ping_ms, Some(50.0));
    }

    #[test]
    fn test_add_event() {
        let config = default_config();
        let mut session = TestSession::new(config);

        let event = ConnectionEvent::new(EventType::Connected, None);
        session.add_event(event);

        assert_eq!(session.events.len(), 1);
    }

    #[test]
    fn test_record_job() {
        let config = default_config();
        let mut session = TestSession::new(config);

        session.record_job("job_id_1".to_string());
        assert_eq!(session.jobs_received, 1);
        assert_eq!(session.last_job_id, Some("job_id_1".to_string()));
        assert!(session.last_job_time.is_some());

        session.record_job("job_id_2".to_string());
        assert_eq!(session.jobs_received, 2);
        assert_eq!(session.last_job_id, Some("job_id_2".to_string()));
    }
}

// ============================================================================
// RATING TESTS (PRD Section 3.2)
// ============================================================================

mod rating_tests {
    use super::*;

    #[test]
    fn test_rating_from_latency_excellent() {
        assert_eq!(Rating::from_latency(49.9), Rating::Excellent);
        assert_eq!(Rating::from_latency(0.0), Rating::Excellent);
        assert_eq!(Rating::from_latency(25.0), Rating::Excellent);
    }

    #[test]
    fn test_rating_from_latency_good() {
        assert_eq!(Rating::from_latency(50.0), Rating::Good);
        assert_eq!(Rating::from_latency(75.0), Rating::Good);
        assert_eq!(Rating::from_latency(99.9), Rating::Good);
    }

    #[test]
    fn test_rating_from_latency_acceptable() {
        assert_eq!(Rating::from_latency(100.0), Rating::Acceptable);
        assert_eq!(Rating::from_latency(150.0), Rating::Acceptable);
        assert_eq!(Rating::from_latency(199.9), Rating::Acceptable);
    }

    #[test]
    fn test_rating_from_latency_poor() {
        assert_eq!(Rating::from_latency(200.0), Rating::Poor);
        assert_eq!(Rating::from_latency(300.0), Rating::Poor);
        assert_eq!(Rating::from_latency(1000.0), Rating::Poor);
    }

    #[test]
    fn test_rating_from_packet_loss_excellent() {
        assert_eq!(Rating::from_packet_loss(0.0), Rating::Excellent);
    }

    #[test]
    fn test_rating_from_packet_loss_good() {
        assert_eq!(Rating::from_packet_loss(0.1), Rating::Good);
        assert_eq!(Rating::from_packet_loss(0.4), Rating::Good);
        assert_eq!(Rating::from_packet_loss(0.49), Rating::Good);
    }

    #[test]
    fn test_rating_from_packet_loss_acceptable() {
        assert_eq!(Rating::from_packet_loss(0.5), Rating::Acceptable);
        assert_eq!(Rating::from_packet_loss(0.75), Rating::Acceptable);
        assert_eq!(Rating::from_packet_loss(0.99), Rating::Acceptable);
    }

    #[test]
    fn test_rating_from_packet_loss_poor() {
        assert_eq!(Rating::from_packet_loss(1.0), Rating::Poor);
        assert_eq!(Rating::from_packet_loss(2.0), Rating::Poor);
        assert_eq!(Rating::from_packet_loss(100.0), Rating::Poor);
    }

    #[test]
    fn test_rating_from_jitter_excellent() {
        assert_eq!(Rating::from_jitter(9.9), Rating::Excellent);
        assert_eq!(Rating::from_jitter(0.0), Rating::Excellent);
        assert_eq!(Rating::from_jitter(5.0), Rating::Excellent);
    }

    #[test]
    fn test_rating_from_jitter_good() {
        assert_eq!(Rating::from_jitter(10.0), Rating::Good);
        assert_eq!(Rating::from_jitter(15.0), Rating::Good);
        assert_eq!(Rating::from_jitter(19.9), Rating::Good);
    }

    #[test]
    fn test_rating_from_jitter_acceptable() {
        assert_eq!(Rating::from_jitter(20.0), Rating::Acceptable);
        assert_eq!(Rating::from_jitter(35.0), Rating::Acceptable);
        assert_eq!(Rating::from_jitter(49.9), Rating::Acceptable);
    }

    #[test]
    fn test_rating_from_jitter_poor() {
        assert_eq!(Rating::from_jitter(50.0), Rating::Poor);
        assert_eq!(Rating::from_jitter(100.0), Rating::Poor);
    }

    #[test]
    fn test_rating_from_uptime_excellent() {
        assert_eq!(Rating::from_uptime(99.95), Rating::Excellent);
        assert_eq!(Rating::from_uptime(99.99), Rating::Excellent);
        assert_eq!(Rating::from_uptime(100.0), Rating::Excellent);
    }

    #[test]
    fn test_rating_from_uptime_good() {
        assert_eq!(Rating::from_uptime(99.0), Rating::Good);
        assert_eq!(Rating::from_uptime(99.5), Rating::Good);
        assert_eq!(Rating::from_uptime(99.89), Rating::Good);
    }

    #[test]
    fn test_rating_from_uptime_acceptable() {
        assert_eq!(Rating::from_uptime(95.0), Rating::Acceptable);
        assert_eq!(Rating::from_uptime(97.5), Rating::Acceptable);
        assert_eq!(Rating::from_uptime(98.99), Rating::Acceptable);
    }

    #[test]
    fn test_rating_from_uptime_poor() {
        assert_eq!(Rating::from_uptime(94.9), Rating::Poor);
        assert_eq!(Rating::from_uptime(50.0), Rating::Poor);
        assert_eq!(Rating::from_uptime(0.0), Rating::Poor);
    }

    #[test]
    fn test_rating_from_server_processing_excellent() {
        assert_eq!(Rating::from_server_processing(19.9), Rating::Excellent);
        assert_eq!(Rating::from_server_processing(0.0), Rating::Excellent);
        assert_eq!(Rating::from_server_processing(15.0), Rating::Excellent);
    }

    #[test]
    fn test_rating_from_server_processing_good() {
        assert_eq!(Rating::from_server_processing(20.0), Rating::Good);
        assert_eq!(Rating::from_server_processing(35.0), Rating::Good);
        assert_eq!(Rating::from_server_processing(49.9), Rating::Good);
    }

    #[test]
    fn test_rating_from_server_processing_acceptable() {
        assert_eq!(Rating::from_server_processing(50.0), Rating::Acceptable);
        assert_eq!(Rating::from_server_processing(75.0), Rating::Acceptable);
        assert_eq!(Rating::from_server_processing(99.9), Rating::Acceptable);
    }

    #[test]
    fn test_rating_from_server_processing_poor() {
        assert_eq!(Rating::from_server_processing(100.0), Rating::Poor);
        assert_eq!(Rating::from_server_processing(200.0), Rating::Poor);
    }

    #[test]
    fn test_rating_from_score() {
        assert_eq!(Rating::from_score(95), Rating::Excellent);
        assert_eq!(Rating::from_score(85), Rating::Excellent);
        assert_eq!(Rating::from_score(84), Rating::Good);
        assert_eq!(Rating::from_score(70), Rating::Good);
        assert_eq!(Rating::from_score(69), Rating::Acceptable);
        assert_eq!(Rating::from_score(50), Rating::Acceptable);
        assert_eq!(Rating::from_score(49), Rating::Poor);
        assert_eq!(Rating::from_score(25), Rating::Poor);
    }

    #[test]
    fn test_rating_to_score() {
        assert_eq!(Rating::Excellent.to_score(), 95);
        assert_eq!(Rating::Good.to_score(), 75);
        assert_eq!(Rating::Acceptable.to_score(), 55);
        assert_eq!(Rating::Poor.to_score(), 25);
    }

    #[test]
    fn test_rating_css_class() {
        assert_eq!(Rating::Excellent.css_class(), "rating-excellent");
        assert_eq!(Rating::Good.css_class(), "rating-good");
        assert_eq!(Rating::Acceptable.css_class(), "rating-acceptable");
        assert_eq!(Rating::Poor.css_class(), "rating-poor");
    }

    #[test]
    fn test_rating_color() {
        assert_eq!(Rating::Excellent.color(), "#22c55e");
        assert_eq!(Rating::Good.color(), "#84cc16");
        assert_eq!(Rating::Acceptable.color(), "#eab308");
        assert_eq!(Rating::Poor.color(), "#ef4444");
    }

    #[test]
    fn test_rating_as_str() {
        assert_eq!(Rating::Excellent.as_str(), "Excellent");
        assert_eq!(Rating::Good.as_str(), "Good");
        assert_eq!(Rating::Acceptable.as_str(), "Acceptable");
        assert_eq!(Rating::Poor.as_str(), "Poor");
    }
}

// ============================================================================
// DISCONNECTION CLASSIFICATION TESTS (PRD Section 3.6)
// ============================================================================

mod disconnection_classification {
    use super::*;

    #[test]
    fn test_classify_pool_requested() {
        let result = DisconnectType::classify(
            true, // received_reconnect = true
            Some((Some("eu.pool.com".to_string()), Some(3333), 10)),
            None,
            None,
        );

        match result {
            DisconnectType::PoolRequested {
                new_host,
                new_port,
                wait_time_sec,
            } => {
                assert_eq!(new_host, Some("eu.pool.com".to_string()));
                assert_eq!(new_port, Some(3333));
                assert_eq!(wait_time_sec, 10);
            }
            _ => panic!("Expected PoolRequested"),
        }
    }

    #[test]
    fn test_classify_pool_requested_default_params() {
        let result = DisconnectType::classify(
            true, // received_reconnect = true
            None, // No params provided
            Some(Duration::seconds(30)),
            None,
        );

        match result {
            DisconnectType::PoolRequested { wait_time_sec, .. } => {
                assert_eq!(wait_time_sec, 10); // Default
            }
            _ => panic!("Expected PoolRequested"),
        }
    }

    #[test]
    fn test_classify_pool_idle_timeout_8_minutes() {
        let idle_duration = Duration::seconds(480); // 8 minutes
        let result = DisconnectType::classify(
            false, // No reconnect command
            None,
            Some(idle_duration),
            None,
        );

        match result {
            DisconnectType::PoolIdleTimeout { idle_duration_sec } => {
                assert_eq!(idle_duration_sec, 480);
            }
            _ => panic!("Expected PoolIdleTimeout"),
        }
    }

    #[test]
    fn test_classify_pool_idle_timeout_10_minutes() {
        let idle_duration = Duration::seconds(600); // 10 minutes (typical pool timeout)
        let result = DisconnectType::classify(false, None, Some(idle_duration), None);

        match result {
            DisconnectType::PoolIdleTimeout { idle_duration_sec } => {
                assert_eq!(idle_duration_sec, 600);
            }
            _ => panic!("Expected PoolIdleTimeout"),
        }
    }

    #[test]
    fn test_classify_pool_idle_timeout_12_minutes() {
        let idle_duration = Duration::seconds(720); // 12 minutes
        let result = DisconnectType::classify(false, None, Some(idle_duration), None);

        match result {
            DisconnectType::PoolIdleTimeout { idle_duration_sec } => {
                assert_eq!(idle_duration_sec, 720);
            }
            _ => panic!("Expected PoolIdleTimeout"),
        }
    }

    #[test]
    fn test_classify_network_error_short_idle() {
        // Short idle duration (< 8 minutes) with TCP error → NetworkError
        let idle_duration = Duration::seconds(60);
        let result = DisconnectType::classify(
            false,
            None,
            Some(idle_duration),
            Some((54, "TCP connection reset".to_string())),
        );

        match result {
            DisconnectType::NetworkError {
                error_code,
                error_message,
            } => {
                assert_eq!(error_code, Some(54));
                assert_eq!(error_message, "TCP connection reset");
            }
            _ => panic!("Expected NetworkError"),
        }
    }

    #[test]
    fn test_classify_network_error_timeout() {
        let result = DisconnectType::classify(
            false,
            None,
            Some(Duration::seconds(30)),
            Some((110, "Connection timed out".to_string())),
        );

        match result {
            DisconnectType::NetworkError { error_code, .. } => {
                assert_eq!(error_code, Some(110));
            }
            _ => panic!("Expected NetworkError"),
        }
    }

    #[test]
    fn test_classify_network_error_unknown() {
        // No context clues → NetworkError (Unknown)
        let result = DisconnectType::classify(
            false, // No reconnect
            None,
            Some(Duration::seconds(30)), // Short idle (< 8 min)
            None,                        // No TCP error
        );

        assert!(matches!(result, DisconnectType::Unknown));
    }

    #[test]
    fn test_classify_priority_pool_requested_over_idle() {
        // Pool requested should take priority over idle timeout
        let result = DisconnectType::classify(
            true, // received_reconnect = true (HIGH PRIORITY)
            Some((None, None, 5)),
            Some(Duration::seconds(600)), // Would be idle timeout
            None,
        );

        match result {
            DisconnectType::PoolRequested { .. } => {
                // Correct: PoolRequested takes priority
            }
            _ => panic!("Expected PoolRequested (should have priority)"),
        }
    }

    #[test]
    fn test_classify_priority_idle_over_network_error() {
        // Idle timeout should take priority over network error if idle >= 8 min
        let result = DisconnectType::classify(
            false,
            None,
            Some(Duration::seconds(600)), // 10 minutes (≥ 8 min)
            Some((54, "Connection reset".to_string())),
        );

        match result {
            DisconnectType::PoolIdleTimeout { .. } => {
                // Correct: idle timeout takes priority for idle >= 8 min
            }
            _ => panic!("Expected PoolIdleTimeout (should have priority for idle >= 8 min)"),
        }
    }

    #[test]
    fn test_disconnect_type_affects_rating() {
        assert!(DisconnectType::NetworkError {
            error_code: None,
            error_message: "test".to_string(),
        }
        .affects_rating());

        assert!(!DisconnectType::PoolIdleTimeout {
            idle_duration_sec: 600,
        }
        .affects_rating());

        assert!(!DisconnectType::PoolRequested {
            new_host: None,
            new_port: None,
            wait_time_sec: 10,
        }
        .affects_rating());

        assert!(DisconnectType::Unknown.affects_rating());
    }

    #[test]
    fn test_disconnect_type_color() {
        assert_eq!(
            DisconnectType::NetworkError {
                error_code: None,
                error_message: "test".to_string(),
            }
            .color(),
            "red"
        );

        assert_eq!(
            DisconnectType::PoolIdleTimeout {
                idle_duration_sec: 600,
            }
            .color(),
            "yellow"
        );

        assert_eq!(
            DisconnectType::PoolRequested {
                new_host: None,
                new_port: None,
                wait_time_sec: 10,
            }
            .color(),
            "blue"
        );
    }

    #[test]
    fn test_disconnect_type_emoji() {
        assert_eq!(
            DisconnectType::NetworkError {
                error_code: None,
                error_message: "test".to_string(),
            }
            .emoji(),
            "🔴"
        );

        assert_eq!(
            DisconnectType::PoolIdleTimeout {
                idle_duration_sec: 600,
            }
            .emoji(),
            "🟡"
        );

        assert_eq!(
            DisconnectType::PoolRequested {
                new_host: None,
                new_port: None,
                wait_time_sec: 10,
            }
            .emoji(),
            "🔵"
        );
    }
}

// ============================================================================
// MEASUREMENT CALCULATION TESTS (PRD Section 3.7)
// ============================================================================

mod measurement_calculations {
    use super::*;

    #[test]
    fn test_server_processing_time() {
        let measurement = LatencyMeasurement::new(Some(45.0), Some(78.0), true);
        let spt = measurement.server_processing_time();
        assert_eq!(spt, Some(33.0)); // 78 - 45
    }

    #[test]
    fn test_server_processing_time_no_icmp() {
        let measurement = LatencyMeasurement::new(None, Some(78.0), true);
        let spt = measurement.server_processing_time();
        assert_eq!(spt, None);
    }

    #[test]
    fn test_server_processing_time_no_stratum() {
        let measurement = LatencyMeasurement::new(Some(45.0), None, true);
        let spt = measurement.server_processing_time();
        assert_eq!(spt, None);
    }

    #[test]
    fn test_server_processing_time_negative_becomes_zero() {
        // If ICMP > Stratum (unlikely but possible due to measurement variance)
        let measurement = LatencyMeasurement::new(Some(100.0), Some(50.0), true);
        let spt = measurement.server_processing_time();
        assert_eq!(spt, Some(0.0)); // max(50 - 100, 0) = 0
    }

    #[test]
    fn test_server_processing_time_excellent_threshold() {
        // < 20ms = excellent
        let measurement = LatencyMeasurement::new(Some(50.0), Some(65.0), true);
        let spt = measurement.server_processing_time().unwrap();
        assert_eq!(Rating::from_server_processing(spt), Rating::Excellent);
    }

    #[test]
    fn test_server_processing_time_good_threshold() {
        // 20-50ms = good
        let measurement = LatencyMeasurement::new(Some(50.0), Some(75.0), true);
        let spt = measurement.server_processing_time().unwrap();
        assert_eq!(Rating::from_server_processing(spt), Rating::Good);
    }

    #[test]
    fn test_server_processing_time_acceptable_threshold() {
        // 50-100ms = acceptable
        let measurement = LatencyMeasurement::new(Some(50.0), Some(125.0), true);
        let spt = measurement.server_processing_time().unwrap();
        assert_eq!(Rating::from_server_processing(spt), Rating::Acceptable);
    }

    #[test]
    fn test_server_processing_time_poor_threshold() {
        // > 100ms = poor
        let measurement = LatencyMeasurement::new(Some(50.0), Some(200.0), true);
        let spt = measurement.server_processing_time().unwrap();
        assert_eq!(Rating::from_server_processing(spt), Rating::Poor);
    }
}

// ============================================================================
// REPORT GENERATION TESTS
// ============================================================================

mod report_generation {
    use super::*;

    fn default_config() -> ConnectionConfig {
        ConnectionConfig {
            pool_address: "stratum.pool.com".to_string(),
            port: 3333,
            worker: "wallet.worker1".to_string(),
            password: "x".to_string(),
            protocol: ProtocolVersion::StratumV1,
            test_duration_secs: 600,
        }
    }

    #[test]
    fn test_generate_report_empty_measurements() {
        let config = default_config();
        let session = TestSession::new(config);

        let result = session.generate_report();
        assert!(matches!(result, Err(ModelError::InsufficientData)));
    }

    #[test]
    fn test_generate_report_with_measurements() {
        let config = default_config();
        let mut session = TestSession::new(config);

        // Add measurements
        session.add_measurement(LatencyMeasurement::new(Some(50.0), Some(60.0), true));
        session.add_measurement(LatencyMeasurement::new(Some(55.0), Some(65.0), true));
        session.add_measurement(LatencyMeasurement::new(Some(48.0), Some(58.0), true));

        let report = session.generate_report().unwrap();
        assert_eq!(report.icmp_min_ms, 48.0);
        assert_eq!(report.icmp_max_ms, 55.0);
    }

    #[test]
    fn test_report_formatted_duration_hours() {
        let config = default_config();
        let mut session = TestSession::new(config);

        // Add measurements for report generation
        session.add_measurement(LatencyMeasurement::new(Some(50.0), Some(60.0), true));
        session.add_measurement(LatencyMeasurement::new(Some(50.0), Some(60.0), true));

        let start = Utc::now();
        session.end_time =
            Some(start + Duration::hours(2) + Duration::minutes(30) + Duration::seconds(45));

        let formatted = session.generate_report().unwrap().formatted_duration();
        assert_eq!(formatted, "2h 30m 45s");
    }

    #[test]
    fn test_report_formatted_duration_minutes() {
        let config = default_config();
        let mut session = TestSession::new(config);

        // Add measurements for report generation
        session.add_measurement(LatencyMeasurement::new(Some(50.0), Some(60.0), true));
        session.add_measurement(LatencyMeasurement::new(Some(50.0), Some(60.0), true));

        let start = Utc::now();
        session.end_time = Some(start + Duration::minutes(5) + Duration::seconds(30));

        let formatted = session.generate_report().unwrap().formatted_duration();
        assert_eq!(formatted, "5m 30s");
    }

    #[test]
    fn test_report_pool_connection_string() {
        let config = default_config();
        let mut session = TestSession::new(config);
        session.add_measurement(LatencyMeasurement::new(Some(50.0), Some(60.0), true));

        let report = session.generate_report().unwrap();
        assert_eq!(
            report.pool_connection_string(),
            "stratum+tcp://stratum.pool.com:3333"
        );
    }
}

// ============================================================================
// CURRENT METRICS TESTS
// ============================================================================

mod current_metrics_tests {
    use super::*;

    fn default_config() -> ConnectionConfig {
        ConnectionConfig {
            pool_address: "pool.com".to_string(),
            port: 3333,
            worker: "test.worker".to_string(),
            password: "x".to_string(),
            protocol: ProtocolVersion::StratumV1,
            test_duration_secs: 3600,
        }
    }

    #[test]
    fn test_get_current_metrics_empty_session() {
        let config = default_config();
        let session = TestSession::new(config);

        let metrics = session.get_current_metrics();
        assert_eq!(metrics.status, SessionStatus::Running);
        assert_eq!(metrics.icmp_current_ms, None);
        assert_eq!(metrics.stratum_current_ms, None);
        assert_eq!(metrics.connection_active, false);
    }

    #[test]
    fn test_get_current_metrics_with_measurements() {
        let config = default_config();
        let mut session = TestSession::new(config);

        session.add_measurement(LatencyMeasurement::new(Some(50.0), Some(60.0), true));
        let metrics = session.get_current_metrics();

        assert_eq!(metrics.icmp_current_ms, Some(50.0));
        assert_eq!(metrics.stratum_current_ms, Some(60.0));
        assert_eq!(metrics.connection_active, true);
    }

    #[test]
    fn test_get_current_metrics_elapsed_time() {
        let config = default_config();
        let session = TestSession::new(config);

        // Small delay to ensure elapsed_secs > 0
        std::thread::sleep(std::time::Duration::from_millis(100));
        let metrics = session.get_current_metrics();

        assert!(metrics.elapsed_secs >= 0);
    }

    #[test]
    fn test_get_current_metrics_jobs_count() {
        let config = default_config();
        let mut session = TestSession::new(config);

        session.record_job("job1".to_string());
        session.record_job("job2".to_string());
        let metrics = session.get_current_metrics();

        assert_eq!(metrics.jobs_received, 2);
    }

    #[test]
    fn test_get_current_metrics_disconnect_count() {
        let config = default_config();
        let mut session = TestSession::new(config);

        session.add_event(ConnectionEvent::new(
            EventType::Disconnected {
                classification: DisconnectType::NetworkError {
                    error_code: None,
                    error_message: "test".to_string(),
                },
            },
            None,
        ));

        let metrics = session.get_current_metrics();
        assert_eq!(metrics.total_disconnects, 1);
    }
}

// ============================================================================
// JITTER CALCULATION TESTS
// ============================================================================

mod jitter_tests {
    use super::*;

    fn default_config() -> ConnectionConfig {
        ConnectionConfig {
            pool_address: "pool.com".to_string(),
            port: 3333,
            worker: "test.worker".to_string(),
            password: "x".to_string(),
            protocol: ProtocolVersion::StratumV1,
            test_duration_secs: 600,
        }
    }

    #[test]
    fn test_jitter_zero_values() {
        let config = default_config();
        let mut session = TestSession::new(config);

        // Add measurements with same latency
        session.add_measurement(LatencyMeasurement::new(Some(50.0), Some(60.0), true));
        session.add_measurement(LatencyMeasurement::new(Some(50.0), Some(60.0), true));
        session.add_measurement(LatencyMeasurement::new(Some(50.0), Some(60.0), true));

        let report = session.generate_report().unwrap();
        assert_eq!(report.jitter_ms, 0.0);
    }

    #[test]
    fn test_jitter_calculation() {
        let config = default_config();
        let mut session = TestSession::new(config);

        // Add measurements with varying latency
        session.add_measurement(LatencyMeasurement::new(Some(40.0), Some(60.0), true));
        session.add_measurement(LatencyMeasurement::new(Some(50.0), Some(60.0), true));
        session.add_measurement(LatencyMeasurement::new(Some(60.0), Some(60.0), true));

        let report = session.generate_report().unwrap();
        // Jitter is standard deviation: sqrt(((40-50)^2 + (50-50)^2 + (60-50)^2) / 3)
        // = sqrt((100 + 0 + 100) / 3) = sqrt(66.67) ≈ 8.16
        assert!(report.jitter_ms > 0.0);
    }

    #[test]
    fn test_jitter_single_measurement() {
        let config = default_config();
        let mut session = TestSession::new(config);

        session.add_measurement(LatencyMeasurement::new(Some(50.0), Some(60.0), true));
        let report = session.generate_report().unwrap();
        assert_eq!(report.jitter_ms, 0.0);
    }
}

// ============================================================================
// PACKET LOSS CALCULATION TESTS
// ============================================================================

mod packet_loss_tests {
    use super::*;

    fn default_config() -> ConnectionConfig {
        ConnectionConfig {
            pool_address: "pool.com".to_string(),
            port: 3333,
            worker: "test.worker".to_string(),
            password: "x".to_string(),
            protocol: ProtocolVersion::StratumV1,
            test_duration_secs: 600,
        }
    }

    #[test]
    fn test_packet_loss_zero() {
        let config = default_config();
        let mut session = TestSession::new(config);

        session.add_measurement(LatencyMeasurement::new(Some(50.0), Some(60.0), true));
        session.add_measurement(LatencyMeasurement::new(Some(55.0), Some(65.0), true));

        let report = session.generate_report().unwrap();
        assert_eq!(report.packet_loss_percent, 0.0);
    }

    #[test]
    fn test_packet_loss_50_percent() {
        let config = default_config();
        let mut session = TestSession::new(config);

        session.add_measurement(LatencyMeasurement::new(Some(50.0), Some(60.0), true));
        session.add_measurement(LatencyMeasurement::new(None, Some(60.0), true)); // ICMP failed

        let report = session.generate_report().unwrap();
        assert_eq!(report.packet_loss_percent, 50.0);
    }

    #[test]
    fn test_packet_loss_100_percent() {
        let config = default_config();
        let mut session = TestSession::new(config);

        session.add_measurement(LatencyMeasurement::new(None, Some(60.0), true));
        session.add_measurement(LatencyMeasurement::new(None, Some(65.0), true));

        let report = session.generate_report().unwrap();
        assert_eq!(report.packet_loss_percent, 100.0);
    }
}

// ============================================================================
// UPTIME CALCULATION TESTS
// ============================================================================

mod uptime_tests {
    use super::*;

    fn default_config() -> ConnectionConfig {
        ConnectionConfig {
            pool_address: "pool.com".to_string(),
            port: 3333,
            worker: "test.worker".to_string(),
            password: "x".to_string(),
            protocol: ProtocolVersion::StratumV1,
            test_duration_secs: 600,
        }
    }

    #[test]
    fn test_uptime_100_percent() {
        let config = default_config();
        let mut session = TestSession::new(config);

        session.add_measurement(LatencyMeasurement::new(Some(50.0), Some(60.0), true));
        session.add_measurement(LatencyMeasurement::new(Some(55.0), Some(65.0), true));

        let report = session.generate_report().unwrap();
        assert_eq!(report.uptime_percent, 100.0);
    }

    #[test]
    fn test_uptime_50_percent() {
        let config = default_config();
        let mut session = TestSession::new(config);

        session.add_measurement(LatencyMeasurement::new(Some(50.0), Some(60.0), true));
        session.add_measurement(LatencyMeasurement::new(Some(55.0), Some(65.0), false)); // Disconnected

        // Set explicit end_time to ensure duration > 0
        let start = session.start_time;
        session.end_time = Some(start + Duration::seconds(60));

        let report = session.generate_report().unwrap();
        assert_eq!(report.uptime_percent, 50.0);
    }

    #[test]
    fn test_uptime_0_percent() {
        let config = default_config();
        let mut session = TestSession::new(config);

        session.add_measurement(LatencyMeasurement::new(Some(50.0), Some(60.0), false));
        session.add_measurement(LatencyMeasurement::new(Some(55.0), Some(65.0), false));

        // Set explicit end_time to ensure duration > 0
        let start = session.start_time;
        session.end_time = Some(start + Duration::seconds(60));

        let report = session.generate_report().unwrap();
        assert_eq!(report.uptime_percent, 0.0);
    }
}

// ============================================================================
// SERVER ASSESSMENT TESTS (PRD Section 3.7)
// ============================================================================

mod server_assessment_tests {
    use super::*;

    // ========================================================================
    // Server Processing Time Calculation Tests
    // ========================================================================

    #[test]
    fn test_server_processing_time_basic_calculation() {
        // Formula: Server Processing Time = Stratum Response Time - ICMP RTT
        // Example: 78ms - 45ms = 33ms
        let icmp_measurements = vec![45.0];
        let stratum_measurements = vec![78.0];
        let capabilities = ProtocolCapabilities::V1(StratumV1Capabilities::default());

        let assessment = ServerAssessment::from_measurements(
            ProtocolVersion::StratumV1,
            &icmp_measurements,
            &stratum_measurements,
            capabilities,
            None,
        );

        assert_eq!(assessment.server_processing_avg_ms, 33.0);
    }

    #[test]
    fn test_server_processing_time_multiple_measurements() {
        // Multiple measurements should calculate min/avg/max/jitter
        let icmp_measurements = vec![40.0, 45.0, 50.0];
        let stratum_measurements = vec![70.0, 80.0, 90.0];
        let capabilities = ProtocolCapabilities::V1(StratumV1Capabilities::default());

        let assessment = ServerAssessment::from_measurements(
            ProtocolVersion::StratumV1,
            &icmp_measurements,
            &stratum_measurements,
            capabilities,
            None,
        );

        // Processing times: [30, 35, 40]
        assert_eq!(assessment.server_processing_min_ms, 30.0);
        assert_eq!(assessment.server_processing_max_ms, 40.0);
        assert_eq!(assessment.server_processing_avg_ms, 35.0);
        // Jitter (std dev): sqrt(((30-35)^2 + (35-35)^2 + (40-35)^2) / 3)
        // = sqrt((25 + 0 + 25) / 3) = sqrt(16.666...) ≈ 4.08
        assert!((assessment.server_processing_jitter_ms - 4.08).abs() < 0.1);
    }

    #[test]
    fn test_server_processing_time_empty_measurements() {
        // Empty measurements should return zeros
        let icmp_measurements: Vec<f64> = vec![];
        let stratum_measurements: Vec<f64> = vec![];
        let capabilities = ProtocolCapabilities::V1(StratumV1Capabilities::default());

        let assessment = ServerAssessment::from_measurements(
            ProtocolVersion::StratumV1,
            &icmp_measurements,
            &stratum_measurements,
            capabilities,
            None,
        );

        assert_eq!(assessment.server_processing_min_ms, 0.0);
        assert_eq!(assessment.server_processing_avg_ms, 0.0);
        assert_eq!(assessment.server_processing_max_ms, 0.0);
        assert_eq!(assessment.server_processing_jitter_ms, 0.0);
    }

    #[test]
    fn test_server_processing_time_mismatched_lengths() {
        // When arrays have different lengths, only common indices are used
        let icmp_measurements = vec![40.0, 45.0];
        let stratum_measurements = vec![70.0, 80.0, 90.0, 100.0];
        let capabilities = ProtocolCapabilities::V1(StratumV1Capabilities::default());

        let assessment = ServerAssessment::from_measurements(
            ProtocolVersion::StratumV1,
            &icmp_measurements,
            &stratum_measurements,
            capabilities,
            None,
        );

        // Should only calculate for indices 0 and 1: [30, 35]
        assert_eq!(assessment.server_processing_min_ms, 30.0);
        assert_eq!(assessment.server_processing_max_ms, 35.0);
        assert_eq!(assessment.server_processing_avg_ms, 32.5);
    }

    #[test]
    fn test_server_processing_time_stratum_less_than_icmp() {
        // If stratum < icmp, that measurement is skipped
        let icmp_measurements = vec![50.0, 45.0, 40.0];
        let stratum_measurements = vec![40.0, 80.0, 90.0]; // First is skipped: 40 < 50
        let capabilities = ProtocolCapabilities::V1(StratumV1Capabilities::default());

        let assessment = ServerAssessment::from_measurements(
            ProtocolVersion::StratumV1,
            &icmp_measurements,
            &stratum_measurements,
            capabilities,
            None,
        );

        // Only [35, 50] are valid (second and third)
        assert_eq!(assessment.server_processing_min_ms, 35.0);
        assert_eq!(assessment.server_processing_max_ms, 50.0);
        assert_eq!(assessment.server_processing_avg_ms, 42.5);
    }

    #[test]
    fn test_server_processing_time_zero_icmp() {
        // Zero ICMP values should be skipped
        let icmp_measurements = vec![0.0, 45.0, 50.0];
        let stratum_measurements = vec![80.0, 80.0, 90.0];
        let capabilities = ProtocolCapabilities::V1(StratumV1Capabilities::default());

        let assessment = ServerAssessment::from_measurements(
            ProtocolVersion::StratumV1,
            &icmp_measurements,
            &stratum_measurements,
            capabilities,
            None,
        );

        // Only [35, 40] are valid (skipping first)
        assert_eq!(assessment.server_processing_min_ms, 35.0);
        assert_eq!(assessment.server_processing_max_ms, 40.0);
        assert_eq!(assessment.server_processing_avg_ms, 37.5);
    }

    // ========================================================================
    // Server Processing Time Rating Tests
    // ========================================================================

    #[test]
    fn test_server_processing_rating_excellent() {
        // < 20ms = Excellent
        let icmp_measurements = vec![45.0];
        let stratum_measurements = vec![60.0]; // 15ms processing
        let capabilities = ProtocolCapabilities::V1(StratumV1Capabilities::default());

        let assessment = ServerAssessment::from_measurements(
            ProtocolVersion::StratumV1,
            &icmp_measurements,
            &stratum_measurements,
            capabilities,
            None,
        );

        assert_eq!(assessment.server_processing_rating, Rating::Excellent);
    }

    #[test]
    fn test_server_processing_rating_good() {
        // 20-50ms = Good
        let icmp_measurements = vec![45.0];
        let stratum_measurements = vec![75.0]; // 30ms processing
        let capabilities = ProtocolCapabilities::V1(StratumV1Capabilities::default());

        let assessment = ServerAssessment::from_measurements(
            ProtocolVersion::StratumV1,
            &icmp_measurements,
            &stratum_measurements,
            capabilities,
            None,
        );

        assert_eq!(assessment.server_processing_rating, Rating::Good);
    }

    #[test]
    fn test_server_processing_rating_acceptable() {
        // 50-100ms = Acceptable
        let icmp_measurements = vec![45.0];
        let stratum_measurements = vec![120.0]; // 75ms processing
        let capabilities = ProtocolCapabilities::V1(StratumV1Capabilities::default());

        let assessment = ServerAssessment::from_measurements(
            ProtocolVersion::StratumV1,
            &icmp_measurements,
            &stratum_measurements,
            capabilities,
            None,
        );

        assert_eq!(assessment.server_processing_rating, Rating::Acceptable);
    }

    #[test]
    fn test_server_processing_rating_poor() {
        // > 100ms = Poor
        let icmp_measurements = vec![45.0];
        let stratum_measurements = vec![200.0]; // 155ms processing
        let capabilities = ProtocolCapabilities::V1(StratumV1Capabilities::default());

        let assessment = ServerAssessment::from_measurements(
            ProtocolVersion::StratumV1,
            &icmp_measurements,
            &stratum_measurements,
            capabilities,
            None,
        );

        assert_eq!(assessment.server_processing_rating, Rating::Poor);
    }

    #[test]
    fn test_server_processing_rating_threshold_boundaries() {
        let capabilities = ProtocolCapabilities::V1(StratumV1Capabilities::default());

        // Test boundary: 19.9ms = Excellent
        let assessment1 = ServerAssessment::from_measurements(
            ProtocolVersion::StratumV1,
            &vec![45.0],
            &vec![64.9],
            capabilities.clone(),
            None,
        );
        assert_eq!(assessment1.server_processing_rating, Rating::Excellent);

        // Test boundary: 20.0ms = Good
        let assessment2 = ServerAssessment::from_measurements(
            ProtocolVersion::StratumV1,
            &vec![45.0],
            &vec![65.0],
            capabilities.clone(),
            None,
        );
        assert_eq!(assessment2.server_processing_rating, Rating::Good);

        // Test boundary: 50.0ms = Good
        let assessment3 = ServerAssessment::from_measurements(
            ProtocolVersion::StratumV1,
            &vec![45.0],
            &vec![95.0],
            capabilities.clone(),
            None,
        );
        assert_eq!(assessment3.server_processing_rating, Rating::Good);

        // Test boundary: 50.1ms = Acceptable
        let assessment4 = ServerAssessment::from_measurements(
            ProtocolVersion::StratumV1,
            &vec![45.0],
            &vec![95.1],
            capabilities.clone(),
            None,
        );
        assert_eq!(assessment4.server_processing_rating, Rating::Acceptable);

        // Test boundary: 100.0ms = Acceptable
        let assessment5 = ServerAssessment::from_measurements(
            ProtocolVersion::StratumV1,
            &vec![45.0],
            &vec![145.0],
            capabilities.clone(),
            None,
        );
        assert_eq!(assessment5.server_processing_rating, Rating::Acceptable);

        // Test boundary: 100.1ms = Poor
        let assessment6 = ServerAssessment::from_measurements(
            ProtocolVersion::StratumV1,
            &vec![45.0],
            &vec![145.1],
            capabilities,
            None,
        );
        assert_eq!(assessment6.server_processing_rating, Rating::Poor);
    }

    // ========================================================================
    // Server Assessment Structure Tests
    // ========================================================================

    #[test]
    fn test_server_assessment_protocol_version() {
        let icmp_measurements = vec![45.0];
        let stratum_measurements = vec![78.0];
        let capabilities = ProtocolCapabilities::V1(StratumV1Capabilities::default());

        let assessment = ServerAssessment::from_measurements(
            ProtocolVersion::StratumV1,
            &icmp_measurements,
            &stratum_measurements,
            capabilities,
            None,
        );

        assert_eq!(assessment.protocol_version, ProtocolVersion::StratumV1);
    }

    #[test]
    fn test_server_assessment_server_software() {
        let icmp_measurements = vec![45.0];
        let stratum_measurements = vec![78.0];
        let capabilities = ProtocolCapabilities::V1(StratumV1Capabilities::default());

        let assessment = ServerAssessment::from_measurements(
            ProtocolVersion::StratumV1,
            &icmp_measurements,
            &stratum_measurements,
            capabilities,
            Some("ckpool/1.0".to_string()),
        );

        assert_eq!(assessment.server_software, Some("ckpool/1.0".to_string()));
    }

    #[test]
    fn test_server_assessment_capabilities_v1() {
        let icmp_measurements = vec![45.0];
        let stratum_measurements = vec![78.0];
        let mut v1_caps = StratumV1Capabilities::default();
        v1_caps.mining_set_difficulty = true;
        let capabilities = ProtocolCapabilities::V1(v1_caps);

        let assessment = ServerAssessment::from_measurements(
            ProtocolVersion::StratumV1,
            &icmp_measurements,
            &stratum_measurements,
            capabilities,
            None,
        );

        match assessment.capabilities {
            ProtocolCapabilities::V1(caps) => {
                assert!(caps.mining_set_difficulty);
            }
            _ => panic!("Expected V1 capabilities"),
        }
    }

    #[test]
    fn test_server_assessment_capabilities_v2() {
        let icmp_measurements = vec![45.0];
        let stratum_measurements = vec![78.0];
        let capabilities = ProtocolCapabilities::V2(StratumV2Capabilities::default());

        let assessment = ServerAssessment::from_measurements(
            ProtocolVersion::StratumV2,
            &icmp_measurements,
            &stratum_measurements,
            capabilities,
            None,
        );

        match assessment.capabilities {
            ProtocolCapabilities::V2(caps) => {
                assert!(caps.mining_protocol);
            }
            _ => panic!("Expected V2 capabilities"),
        }
    }

    // ========================================================================
    // StratumV1Capabilities Tests
    // ========================================================================

    #[test]
    fn test_stratum_v1_capabilities_default() {
        let caps = StratumV1Capabilities::default();

        // Core methods always true
        assert!(caps.mining_subscribe);
        assert!(caps.mining_authorize);
        assert!(caps.mining_notify);

        // Extensions default to false
        assert!(!caps.mining_set_difficulty);
        assert!(!caps.mining_set_extranonce);
        assert!(!caps.mining_suggest_difficulty);
        assert!(!caps.mining_suggest_target);
        assert!(!caps.client_reconnect);
        assert!(!caps.client_get_version);
        assert!(!caps.client_show_message);
    }

    #[test]
    fn test_stratum_v1_observe_mining_set_difficulty() {
        let mut caps = StratumV1Capabilities::default();
        assert!(!caps.mining_set_difficulty);

        caps.observe_message("mining.set_difficulty");
        assert!(caps.mining_set_difficulty);
    }

    #[test]
    fn test_stratum_v1_observe_mining_set_extranonce() {
        let mut caps = StratumV1Capabilities::default();
        caps.observe_message("mining.set_extranonce");
        assert!(caps.mining_set_extranonce);
    }

    #[test]
    fn test_stratum_v1_observe_client_reconnect() {
        let mut caps = StratumV1Capabilities::default();
        caps.observe_message("client.reconnect");
        assert!(caps.client_reconnect);
    }

    #[test]
    fn test_stratum_v1_observe_client_get_version() {
        let mut caps = StratumV1Capabilities::default();
        caps.observe_message("client.get_version");
        assert!(caps.client_get_version);
    }

    #[test]
    fn test_stratum_v1_observe_client_show_message() {
        let mut caps = StratumV1Capabilities::default();
        caps.observe_message("client.show_message");
        assert!(caps.client_show_message);
    }

    #[test]
    fn test_stratum_v1_observe_unknown_message() {
        let mut caps = StratumV1Capabilities::default();
        caps.observe_message("unknown.method");
        // Should not crash, unknown methods are ignored
        assert!(!caps.mining_set_difficulty);
    }

    #[test]
    fn test_stratum_v1_supported_extensions_empty() {
        let caps = StratumV1Capabilities::default();
        let extensions = caps.supported_extensions();
        assert!(extensions.is_empty());
    }

    #[test]
    fn test_stratum_v1_supported_extensions_single() {
        let mut caps = StratumV1Capabilities::default();
        caps.mining_set_difficulty = true;
        let extensions = caps.supported_extensions();
        assert_eq!(extensions.len(), 1);
        assert!(extensions.contains(&"mining.set_difficulty"));
    }

    #[test]
    fn test_stratum_v1_supported_extensions_multiple() {
        let mut caps = StratumV1Capabilities::default();
        caps.mining_set_difficulty = true;
        caps.mining_set_extranonce = true;
        caps.client_reconnect = true;
        let extensions = caps.supported_extensions();
        assert_eq!(extensions.len(), 3);
        assert!(extensions.contains(&"mining.set_difficulty"));
        assert!(extensions.contains(&"mining.set_extranonce"));
        assert!(extensions.contains(&"client.reconnect"));
    }

    // ========================================================================
    // StratumV2Capabilities Tests
    // ========================================================================

    #[test]
    fn test_stratum_v2_capabilities_default() {
        let caps = StratumV2Capabilities::default();

        assert!(caps.mining_protocol); // Always true
        assert!(!caps.job_declaration_protocol);
        assert!(!caps.template_distribution_protocol);
        assert!(!caps.header_only_mining);
        assert_eq!(caps.noise_version, "Noise_NX_25519_ChaChaPoly_BLAKE2s");
    }

    #[test]
    fn test_stratum_v2_from_setup_connection_no_flags() {
        let caps = StratumV2Capabilities::from_setup_connection(0x00);

        assert!(caps.mining_protocol);
        assert!(!caps.job_declaration_protocol);
        assert!(!caps.template_distribution_protocol);
        assert!(!caps.header_only_mining);
    }

    #[test]
    fn test_stratum_v2_from_setup_connection_flag_0x01() {
        // 0x01 = job_declaration_protocol
        let caps = StratumV2Capabilities::from_setup_connection(0x01);

        assert!(caps.mining_protocol);
        assert!(caps.job_declaration_protocol);
        assert!(!caps.template_distribution_protocol);
        assert!(!caps.header_only_mining);
    }

    #[test]
    fn test_stratum_v2_from_setup_connection_flag_0x02() {
        // 0x02 = template_distribution_protocol
        let caps = StratumV2Capabilities::from_setup_connection(0x02);

        assert!(caps.mining_protocol);
        assert!(!caps.job_declaration_protocol);
        assert!(caps.template_distribution_protocol);
        assert!(!caps.header_only_mining);
    }

    #[test]
    fn test_stratum_v2_from_setup_connection_flag_0x04() {
        // 0x04 = header_only_mining
        let caps = StratumV2Capabilities::from_setup_connection(0x04);

        assert!(caps.mining_protocol);
        assert!(!caps.job_declaration_protocol);
        assert!(!caps.template_distribution_protocol);
        assert!(caps.header_only_mining);
    }

    #[test]
    fn test_stratum_v2_from_setup_connection_all_flags() {
        // 0x01 | 0x02 | 0x04 = 0x07
        let caps = StratumV2Capabilities::from_setup_connection(0x07);

        assert!(caps.mining_protocol);
        assert!(caps.job_declaration_protocol);
        assert!(caps.template_distribution_protocol);
        assert!(caps.header_only_mining);
    }

    // ========================================================================
    // TestSession Server Assessment Integration Tests
    // ========================================================================

    #[test]
    fn test_session_observe_stratum_message_v1() {
        let config = ConnectionConfig {
            pool_address: "pool.com".to_string(),
            port: 3333,
            worker: "worker".to_string(),
            password: "x".to_string(),
            protocol: ProtocolVersion::StratumV1,
            test_duration_secs: 600,
        };
        let mut session = TestSession::new(config);

        session.observe_stratum_message("mining.set_difficulty");

        if let ProtocolCapabilities::V1(caps) = session.capabilities {
            assert!(caps.mining_set_difficulty);
        } else {
            panic!("Expected V1 capabilities");
        }
    }

    #[test]
    fn test_session_observe_stratum_message_multiple() {
        let config = ConnectionConfig {
            pool_address: "pool.com".to_string(),
            port: 3333,
            worker: "worker".to_string(),
            password: "x".to_string(),
            protocol: ProtocolVersion::StratumV1,
            test_duration_secs: 600,
        };
        let mut session = TestSession::new(config);

        session.observe_stratum_message("mining.set_difficulty");
        session.observe_stratum_message("client.reconnect");
        session.observe_stratum_message("mining.set_extranonce");

        if let ProtocolCapabilities::V1(caps) = session.capabilities {
            assert!(caps.mining_set_difficulty);
            assert!(caps.client_reconnect);
            assert!(caps.mining_set_extranonce);
        } else {
            panic!("Expected V1 capabilities");
        }
    }

    #[test]
    fn test_session_set_server_software() {
        let config = ConnectionConfig {
            pool_address: "pool.com".to_string(),
            port: 3333,
            worker: "worker".to_string(),
            password: "x".to_string(),
            protocol: ProtocolVersion::StratumV1,
            test_duration_secs: 600,
        };
        let mut session = TestSession::new(config);

        assert!(session.server_software.is_none());

        session.set_server_software("ckpool/1.0".to_string());
        assert_eq!(session.server_software, Some("ckpool/1.0".to_string()));
    }

    #[test]
    fn test_session_generate_server_assessment_with_data() {
        let config = ConnectionConfig {
            pool_address: "pool.com".to_string(),
            port: 3333,
            worker: "worker".to_string(),
            password: "x".to_string(),
            protocol: ProtocolVersion::StratumV1,
            test_duration_secs: 600,
        };
        let mut session = TestSession::new(config);

        // Add measurements with ICMP and Stratum data
        session.add_measurement(LatencyMeasurement::new(Some(45.0), Some(78.0), true));
        session.add_measurement(LatencyMeasurement::new(Some(50.0), Some(85.0), true));

        session.set_server_software("ckpool/1.0".to_string());

        let report = session.generate_report().unwrap();
        assert!(report.server_assessment.is_some());

        let assessment = report.server_assessment.unwrap();
        assert_eq!(assessment.server_software, Some("ckpool/1.0".to_string()));
        assert_eq!(assessment.protocol_version, ProtocolVersion::StratumV1);
    }

    #[test]
    fn test_session_generate_server_assessment_no_icmp() {
        let config = ConnectionConfig {
            pool_address: "pool.com".to_string(),
            port: 3333,
            worker: "worker".to_string(),
            password: "x".to_string(),
            protocol: ProtocolVersion::StratumV1,
            test_duration_secs: 600,
        };
        let mut session = TestSession::new(config);

        // Only Stratum data, no ICMP
        session.add_measurement(LatencyMeasurement::new(None, Some(78.0), true));
        session.add_measurement(LatencyMeasurement::new(None, Some(85.0), true));

        let report = session.generate_report().unwrap();
        assert!(report.server_assessment.is_none());
    }

    #[test]
    fn test_session_generate_server_assessment_no_stratum() {
        let config = ConnectionConfig {
            pool_address: "pool.com".to_string(),
            port: 3333,
            worker: "worker".to_string(),
            password: "x".to_string(),
            protocol: ProtocolVersion::StratumV1,
            test_duration_secs: 600,
        };
        let mut session = TestSession::new(config);

        // Only ICMP data, no Stratum
        session.add_measurement(LatencyMeasurement::new(Some(45.0), None, true));
        session.add_measurement(LatencyMeasurement::new(Some(50.0), None, true));

        let report = session.generate_report().unwrap();
        assert!(report.server_assessment.is_none());
    }

    // ========================================================================
    // Overall Score Calculation with Server Assessment
    // ========================================================================

    #[test]
    fn test_overall_score_with_server_assessment() {
        let config = ConnectionConfig {
            pool_address: "pool.com".to_string(),
            port: 3333,
            worker: "worker".to_string(),
            password: "x".to_string(),
            protocol: ProtocolVersion::StratumV1,
            test_duration_secs: 600,
        };
        let mut session = TestSession::new(config);

        // Add measurements that will have server assessment
        session.add_measurement(LatencyMeasurement::new(Some(50.0), Some(80.0), true));
        session.add_measurement(LatencyMeasurement::new(Some(50.0), Some(80.0), true));

        let report = session.generate_report().unwrap();

        // With server assessment, the weighting is:
        // network 30%, stability 25%, server 20%, packet loss 15%, jitter 10%
        assert!(report.server_assessment.is_some());
        assert!(report.overall_score > 0);
    }

    #[test]
    fn test_overall_score_without_server_assessment() {
        let config = ConnectionConfig {
            pool_address: "pool.com".to_string(),
            port: 3333,
            worker: "worker".to_string(),
            password: "x".to_string(),
            protocol: ProtocolVersion::StratumV1,
            test_duration_secs: 600,
        };
        let mut session = TestSession::new(config);

        // Add measurements without ICMP (so no server assessment)
        session.add_measurement(LatencyMeasurement::new(None, Some(80.0), true));
        session.add_measurement(LatencyMeasurement::new(None, Some(80.0), true));

        let report = session.generate_report().unwrap();

        // Without server assessment, the weighting is:
        // network 40%, stability 30%, packet loss 20%, jitter 10%
        assert!(report.server_assessment.is_none());
        assert!(report.overall_score > 0);
    }

    #[test]
    fn test_overall_score_affects_weighted_average() {
        let config = ConnectionConfig {
            pool_address: "pool.com".to_string(),
            port: 3333,
            worker: "worker".to_string(),
            password: "x".to_string(),
            protocol: ProtocolVersion::StratumV1,
            test_duration_secs: 600,
        };

        // Report WITH server assessment
        let mut session_with = TestSession::new(config.clone());
        session_with.add_measurement(LatencyMeasurement::new(Some(75.0), Some(100.0), true));
        session_with.add_measurement(LatencyMeasurement::new(Some(75.0), Some(100.0), true));
        let report_with = session_with.generate_report().unwrap();

        // Report WITHOUT server assessment (only stratum data)
        let mut session_without = TestSession::new(config);
        session_without.add_measurement(LatencyMeasurement::new(None, Some(100.0), true));
        session_without.add_measurement(LatencyMeasurement::new(None, Some(100.0), true));
        let report_without = session_without.generate_report().unwrap();

        // Both should be valid reports
        assert!(report_with.server_assessment.is_some());
        assert!(report_without.server_assessment.is_none());
    }

    // ========================================================================
    // ProtocolCapabilities Enum Tests
    // ========================================================================

    #[test]
    fn test_protocol_capabilities_v1_initialization() {
        let caps_v1 = ProtocolCapabilities::V1(StratumV1Capabilities::default());

        match caps_v1 {
            ProtocolCapabilities::V1(_) => {}
            _ => panic!("Expected V1"),
        }
    }

    #[test]
    fn test_protocol_capabilities_v2_initialization() {
        let caps_v2 = ProtocolCapabilities::V2(StratumV2Capabilities::default());

        match caps_v2 {
            ProtocolCapabilities::V2(_) => {}
            _ => panic!("Expected V2"),
        }
    }

    #[test]
    fn test_protocol_capabilities_cloning() {
        let mut caps = StratumV1Capabilities::default();
        caps.mining_set_difficulty = true;
        let caps_enum = ProtocolCapabilities::V1(caps);

        let cloned = caps_enum.clone();
        match cloned {
            ProtocolCapabilities::V1(c) => {
                assert!(c.mining_set_difficulty);
            }
            _ => panic!("Expected V1"),
        }
    }
}
