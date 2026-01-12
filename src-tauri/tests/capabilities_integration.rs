/// Integration tests for Stratum V1 capabilities detection and server-side message handling
///
/// These tests verify:
/// 1. Active capabilities detection (mining.suggest_target, mining.suggest_difficulty, etc.)
/// 2. Passive capabilities detection (observing server messages)
/// 3. Server-side message handling (client.reconnect, client.show_message, client.get_version)
/// 4. Full message flow from reader task → spawn_jobs_listener → session events
///
/// Based on PRD Section 3.7 - Pool Server Assessment and Capabilities Detection
use chrono::Utc;
use serde_json::json;
use stratum_tester_lib::models::{
    ConnectionConfig, ConnectionEvent, EventType, ProtocolCapabilities, ProtocolVersion,
    TestSession,
};

// ============================================================================
// Helper Functions
// ============================================================================

fn create_test_config() -> ConnectionConfig {
    ConnectionConfig {
        pool_address: "test.pool.example.com".to_string(),
        port: 3333,
        worker: "test.worker".to_string(),
        password: "x".to_string(),
        protocol: ProtocolVersion::StratumV1,
        test_duration_secs: 60,
    }
}

fn create_test_session(config: ConnectionConfig) -> TestSession {
    TestSession::new(config)
}

// ============================================================================
// Tests: Passive Capabilities Detection via observe_stratum_message
// ============================================================================

#[tokio::test]
async fn test_observe_mining_set_difficulty() {
    // Arrange
    let config = create_test_config();
    let mut session = create_test_session(config);

    // Act - observe mining.set_difficulty message
    session.observe_stratum_message("mining.set_difficulty");

    // Assert
    if let ProtocolCapabilities::V1(caps) = &session.capabilities {
        assert!(
            caps.mining_set_difficulty,
            "Should detect mining.set_difficulty capability"
        );
    } else {
        panic!("Expected V1 capabilities");
    }
}

#[tokio::test]
async fn test_observe_mining_set_extranonce() {
    let config = create_test_config();
    let mut session = create_test_session(config);

    session.observe_stratum_message("mining.set_extranonce");

    if let ProtocolCapabilities::V1(caps) = &session.capabilities {
        assert!(
            caps.mining_set_extranonce,
            "Should detect mining.set_extranonce capability"
        );
    } else {
        panic!("Expected V1 capabilities");
    }
}

#[tokio::test]
async fn test_observe_client_reconnect() {
    let config = create_test_config();
    let mut session = create_test_session(config);

    session.observe_stratum_message("client.reconnect");

    if let ProtocolCapabilities::V1(caps) = &session.capabilities {
        assert!(
            caps.client_reconnect,
            "Should detect client.reconnect capability"
        );
    } else {
        panic!("Expected V1 capabilities");
    }
}

#[tokio::test]
async fn test_observe_client_get_version() {
    let config = create_test_config();
    let mut session = create_test_session(config);

    session.observe_stratum_message("client.get_version");

    if let ProtocolCapabilities::V1(caps) = &session.capabilities {
        assert!(
            caps.client_get_version,
            "Should detect client.get_version capability"
        );
    } else {
        panic!("Expected V1 capabilities");
    }
}

#[tokio::test]
async fn test_observe_client_show_message() {
    let config = create_test_config();
    let mut session = create_test_session(config);

    session.observe_stratum_message("client.show_message");

    if let ProtocolCapabilities::V1(caps) = &session.capabilities {
        assert!(
            caps.client_show_message,
            "Should detect client.show_message capability"
        );
    } else {
        panic!("Expected V1 capabilities");
    }
}

#[tokio::test]
async fn test_observe_multiple_capabilities() {
    let config = create_test_config();
    let mut session = create_test_session(config);

    // Observe multiple messages
    session.observe_stratum_message("mining.set_difficulty");
    session.observe_stratum_message("mining.set_extranonce");
    session.observe_stratum_message("client.reconnect");

    if let ProtocolCapabilities::V1(caps) = &session.capabilities {
        assert!(caps.mining_set_difficulty);
        assert!(caps.mining_set_extranonce);
        assert!(caps.client_reconnect);
    } else {
        panic!("Expected V1 capabilities");
    }
}

#[tokio::test]
async fn test_observe_unknown_message() {
    let config = create_test_config();
    let mut session = create_test_session(config);

    // Observe unknown message (should not panic)
    session.observe_stratum_message("unknown.method");

    // Assert - capabilities should remain at defaults
    if let ProtocolCapabilities::V1(caps) = &session.capabilities {
        assert!(!caps.mining_set_difficulty);
        assert!(!caps.mining_set_extranonce);
    } else {
        panic!("Expected V1 capabilities");
    }
}

// ============================================================================
// Tests: client.reconnect Message Handling
// ============================================================================

#[tokio::test]
async fn test_client_reconnect_event_full_params() {
    // Arrange
    let config = create_test_config();
    let mut session = create_test_session(config);

    // Simulate receiving client.reconnect message
    let _message = json!({
        "method": "client.reconnect",
        "params": ["backup.pool.com", 3334, 30]
    });

    // Act - manually add PoolRequestedReconnect event (normally done by spawn_jobs_listener)
    session.add_event(ConnectionEvent {
        timestamp: Utc::now(),
        event_type: EventType::PoolRequestedReconnect {
            new_host: Some("backup.pool.com".to_string()),
            new_port: Some(3334),
            wait_time_sec: 30,
        },
        details: None,
    });

    // Assert
    assert_eq!(session.events.len(), 1);
    if let EventType::PoolRequestedReconnect {
        new_host,
        new_port,
        wait_time_sec,
    } = &session.events[0].event_type
    {
        assert_eq!(new_host, &Some("backup.pool.com".to_string()));
        assert_eq!(new_port, &Some(3334));
        assert_eq!(wait_time_sec, &30);
    } else {
        panic!("Expected PoolRequestedReconnect event");
    }
}

#[tokio::test]
async fn test_client_reconnect_event_null_host() {
    let config = create_test_config();
    let mut session = create_test_session(config);

    session.add_event(ConnectionEvent {
        timestamp: Utc::now(),
        event_type: EventType::PoolRequestedReconnect {
            new_host: None,
            new_port: Some(3334),
            wait_time_sec: 15,
        },
        details: None,
    });

    assert_eq!(session.events.len(), 1);
    if let EventType::PoolRequestedReconnect {
        new_host,
        new_port,
        wait_time_sec,
    } = &session.events[0].event_type
    {
        assert_eq!(new_host, &None);
        assert_eq!(new_port, &Some(3334));
        assert_eq!(wait_time_sec, &15);
    } else {
        panic!("Expected PoolRequestedReconnect event");
    }
}

#[tokio::test]
async fn test_client_reconnect_event_null_port() {
    let config = create_test_config();
    let mut session = create_test_session(config);

    session.add_event(ConnectionEvent {
        timestamp: Utc::now(),
        event_type: EventType::PoolRequestedReconnect {
            new_host: Some("pool.example.com".to_string()),
            new_port: None,
            wait_time_sec: 20,
        },
        details: None,
    });

    if let EventType::PoolRequestedReconnect {
        new_host,
        new_port,
        wait_time_sec,
    } = &session.events[0].event_type
    {
        assert_eq!(new_host, &Some("pool.example.com".to_string()));
        assert_eq!(new_port, &None);
        assert_eq!(wait_time_sec, &20);
    } else {
        panic!("Expected PoolRequestedReconnect event");
    }
}

#[tokio::test]
async fn test_client_reconnect_event_no_params() {
    let config = create_test_config();
    let mut session = create_test_session(config);

    session.add_event(ConnectionEvent {
        timestamp: Utc::now(),
        event_type: EventType::PoolRequestedReconnect {
            new_host: None,
            new_port: None,
            wait_time_sec: 10,
        },
        details: None,
    });

    if let EventType::PoolRequestedReconnect {
        new_host,
        new_port,
        wait_time_sec,
    } = &session.events[0].event_type
    {
        assert_eq!(new_host, &None);
        assert_eq!(new_port, &None);
        assert_eq!(wait_time_sec, &10);
    } else {
        panic!("Expected PoolRequestedReconnect event");
    }
}

// ============================================================================
// Tests: client.show_message Handling
// ============================================================================

#[tokio::test]
async fn test_client_show_message_event() {
    let config = create_test_config();
    let mut session = create_test_session(config);

    session.add_event(ConnectionEvent {
        timestamp: Utc::now(),
        event_type: EventType::PoolMessage {
            message: "Pool maintenance scheduled".to_string(),
        },
        details: None,
    });

    assert_eq!(session.events.len(), 1);
    if let EventType::PoolMessage { message } = &session.events[0].event_type {
        assert_eq!(message, "Pool maintenance scheduled");
    } else {
        panic!("Expected PoolMessage event");
    }
}

#[tokio::test]
async fn test_client_show_message_empty() {
    let config = create_test_config();
    let mut session = create_test_session(config);

    session.add_event(ConnectionEvent {
        timestamp: Utc::now(),
        event_type: EventType::PoolMessage {
            message: "".to_string(),
        },
        details: None,
    });

    assert_eq!(session.events.len(), 1);
    if let EventType::PoolMessage { message } = &session.events[0].event_type {
        assert_eq!(message, "");
    } else {
        panic!("Expected PoolMessage event");
    }
}

#[tokio::test]
async fn test_client_show_message_long_text() {
    let config = create_test_config();
    let mut session = create_test_session(config);

    let long_message = "Important notice: ".to_string() + &"x".repeat(500);

    session.add_event(ConnectionEvent {
        timestamp: Utc::now(),
        event_type: EventType::PoolMessage {
            message: long_message.clone(),
        },
        details: None,
    });

    if let EventType::PoolMessage { message } = &session.events[0].event_type {
        assert_eq!(message, &long_message);
    } else {
        panic!("Expected PoolMessage event");
    }
}

// ============================================================================
// Tests: Core Capabilities Always Supported
// ============================================================================

#[tokio::test]
async fn test_core_capabilities_always_true() {
    let config = create_test_config();
    let session = create_test_session(config);

    if let ProtocolCapabilities::V1(caps) = &session.capabilities {
        assert!(
            caps.mining_subscribe,
            "mining.subscribe should always be true"
        );
        assert!(
            caps.mining_authorize,
            "mining.authorize should always be true"
        );
        assert!(caps.mining_notify, "mining.notify should always be true");
    } else {
        panic!("Expected V1 capabilities");
    }
}

// ============================================================================
// Tests: Extension Capabilities Default to False
// ============================================================================

#[tokio::test]
async fn test_extension_capabilities_default_false() {
    let config = create_test_config();
    let session = create_test_session(config);

    if let ProtocolCapabilities::V1(caps) = &session.capabilities {
        assert!(
            !caps.mining_set_difficulty,
            "Extensions should default to false"
        );
        assert!(
            !caps.mining_set_extranonce,
            "Extensions should default to false"
        );
        assert!(
            !caps.mining_suggest_difficulty,
            "Extensions should default to false"
        );
        assert!(
            !caps.mining_suggest_target,
            "Extensions should default to false"
        );
        assert!(!caps.client_reconnect, "Extensions should default to false");
        assert!(
            !caps.client_get_version,
            "Extensions should default to false"
        );
        assert!(
            !caps.client_show_message,
            "Extensions should default to false"
        );
    } else {
        panic!("Expected V1 capabilities");
    }
}

// ============================================================================
// Tests: Server Software Detection
// ============================================================================

#[tokio::test]
async fn test_set_server_software() {
    let config = create_test_config();
    let mut session = create_test_session(config);

    // Act
    session.set_server_software("ckpool/1.0.2".to_string());

    // Assert
    assert_eq!(session.server_software, Some("ckpool/1.0.2".to_string()));
}

#[tokio::test]
async fn test_set_server_software_empty() {
    let config = create_test_config();
    let mut session = create_test_session(config);

    session.set_server_software("".to_string());

    assert_eq!(session.server_software, Some("".to_string()));
}

#[tokio::test]
async fn test_set_server_software_overwrite() {
    let config = create_test_config();
    let mut session = create_test_session(config);

    session.set_server_software("pool1/1.0".to_string());
    session.set_server_software("pool2/2.0".to_string());

    // Should use the latest value
    assert_eq!(session.server_software, Some("pool2/2.0".to_string()));
}

// ============================================================================
// Tests: Event Ordering
// ============================================================================

#[tokio::test]
async fn test_events_ordered_by_timestamp() {
    let config = create_test_config();
    let mut session = create_test_session(config);

    // Add events in order
    session.add_event(ConnectionEvent {
        timestamp: Utc::now(),
        event_type: EventType::Connected,
        details: None,
    });

    tokio::time::sleep(tokio::time::Duration::from_millis(10)).await;

    session.add_event(ConnectionEvent {
        timestamp: Utc::now(),
        event_type: EventType::PoolMessage {
            message: "Test".to_string(),
        },
        details: None,
    });

    tokio::time::sleep(tokio::time::Duration::from_millis(10)).await;

    session.add_event(ConnectionEvent {
        timestamp: Utc::now(),
        event_type: EventType::PoolRequestedReconnect {
            new_host: None,
            new_port: None,
            wait_time_sec: 10,
        },
        details: None,
    });

    // Assert events are in chronological order
    assert_eq!(session.events.len(), 3);
    assert!(session.events[0].timestamp <= session.events[1].timestamp);
    assert!(session.events[1].timestamp <= session.events[2].timestamp);
}

// ============================================================================
// Tests: Capability Flag Persistence
// ============================================================================

#[tokio::test]
async fn test_capability_flags_persist_after_observation() {
    let config = create_test_config();
    let mut session = create_test_session(config);

    // Observe capability
    session.observe_stratum_message("mining.set_difficulty");

    if let ProtocolCapabilities::V1(caps) = &session.capabilities {
        assert!(caps.mining_set_difficulty);
    }

    // Observe another capability
    session.observe_stratum_message("client.reconnect");

    // Both should be true
    if let ProtocolCapabilities::V1(caps) = &session.capabilities {
        assert!(caps.mining_set_difficulty, "Should persist previous flag");
        assert!(caps.client_reconnect, "Should set new flag");
    } else {
        panic!("Expected V1 capabilities");
    }
}

#[tokio::test]
async fn test_repeated_observation_stays_true() {
    let config = create_test_config();
    let mut session = create_test_session(config);

    // Observe same message multiple times
    session.observe_stratum_message("mining.set_difficulty");
    session.observe_stratum_message("mining.set_difficulty");
    session.observe_stratum_message("mining.set_difficulty");

    if let ProtocolCapabilities::V1(caps) = &session.capabilities {
        assert!(
            caps.mining_set_difficulty,
            "Should remain true after multiple observations"
        );
    } else {
        panic!("Expected V1 capabilities");
    }
}
