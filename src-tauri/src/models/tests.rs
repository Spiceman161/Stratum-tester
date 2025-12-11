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
