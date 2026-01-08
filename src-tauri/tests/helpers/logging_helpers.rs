//! Test helpers for logging module tests
//!
//! Provides utilities for creating test fixtures and validating logging behavior

use stratum_tester_lib::logging::LogEvent;
use stratum_tester_lib::models::{DisconnectType, EventType};

/// Helper to create test LogEvent with standard structure
pub fn create_test_log_event(level: &str, message: &str) -> LogEvent {
    LogEvent::new(level, message)
}

/// Helper to create an info-level log event
pub fn create_info_event(message: &str) -> LogEvent {
    create_test_log_event("info", message)
}

/// Helper to create a warning-level log event
pub fn create_warn_event(message: &str) -> LogEvent {
    create_test_log_event("warn", message)
}

/// Helper to create an error-level log event
pub fn create_error_event(message: &str) -> LogEvent {
    create_test_log_event("error", message)
}

/// Helper to create a Connected event
pub fn create_connected_event() -> EventType {
    EventType::Connected
}

/// Helper to create an AuthSuccess event
pub fn create_auth_success_event() -> EventType {
    EventType::AuthSuccess
}

/// Helper to create an AuthFailed event
pub fn create_auth_failed_event() -> EventType {
    EventType::AuthFailed
}

/// Helper to create a Reconnecting event
pub fn create_reconnecting_event() -> EventType {
    EventType::Reconnecting
}

/// Helper to create an Error event
pub fn create_error_event_type() -> EventType {
    EventType::Error
}

/// Helper to create a JobReceived event
pub fn create_job_received_event(job_id: &str) -> EventType {
    EventType::JobReceived {
        job_id: job_id.to_string(),
    }
}

/// Helper to create a PoolMessage event
pub fn create_pool_message_event(message: &str) -> EventType {
    EventType::PoolMessage {
        message: message.to_string(),
    }
}

/// Helper to create a NetworkError disconnection
pub fn create_network_error_disconnect(
    error_code: Option<i32>,
    error_message: &str,
) -> DisconnectType {
    DisconnectType::NetworkError {
        error_code,
        error_message: error_message.to_string(),
    }
}

/// Helper to create a PoolIdleTimeout disconnection
pub fn create_pool_idle_timeout_disconnect(idle_duration_sec: u64) -> DisconnectType {
    DisconnectType::PoolIdleTimeout { idle_duration_sec }
}

/// Helper to create a PoolRequested disconnection
pub fn create_pool_requested_disconnect(
    new_host: Option<&str>,
    new_port: Option<u16>,
    wait_time_sec: u32,
) -> DisconnectType {
    DisconnectType::PoolRequested {
        new_host: new_host.map(|h| h.to_string()),
        new_port,
        wait_time_sec,
    }
}

/// Helper to create an Unknown disconnection
pub fn create_unknown_disconnect() -> DisconnectType {
    DisconnectType::Unknown
}

/// Helper to create a Disconnected event with specific classification
pub fn create_disconnected_event(classification: DisconnectType) -> EventType {
    EventType::Disconnected { classification }
}

// ========== Validation Helpers ==========

/// Assert that an event message contains expected content
pub fn assert_event_contains(message: &str, expected: &str) {
    assert!(
        message.contains(expected),
        "Event message '{}' should contain '{}'",
        message,
        expected
    );
}

/// Assert that an event message contains an emoji
pub fn assert_has_emoji(message: &str) {
    let emojis = vec!["✅", "🔴", "🟡", "🔵", "❓", "🔄", "📦", "🔑", "🚫", "💬", "❌", "📊"];
    let has_emoji = emojis.iter().any(|e| message.contains(e));
    assert!(
        has_emoji,
        "Event message should contain an emoji: {}",
        message
    );
}

/// Assert that a log event has valid timestamp format (HH:MM:SS)
pub fn assert_valid_timestamp(timestamp: &str) {
    let parts: Vec<&str> = timestamp.split(':').collect();
    assert_eq!(
        parts.len(),
        3,
        "Timestamp should have HH:MM:SS format, got: {}",
        timestamp
    );

    if let Ok(hours) = parts[0].parse::<u32>() {
        assert!(hours < 24, "Hours should be 0-23, got: {}", hours);
    }

    if let Ok(minutes) = parts[1].parse::<u32>() {
        assert!(minutes < 60, "Minutes should be 0-59, got: {}", minutes);
    }

    if let Ok(seconds) = parts[2].parse::<u32>() {
        assert!(seconds < 60, "Seconds should be 0-59, got: {}", seconds);
    }
}

/// Assert that a log event has valid structure
pub fn assert_valid_log_event(event: &LogEvent) {
    assert!(!event.level.is_empty(), "Log level should not be empty");
    assert!(!event.message.is_empty(), "Log message should not be empty");
    assert_valid_timestamp(&event.timestamp);
}

/// Create a fixture of common event types for testing
pub fn fixture_common_events() -> Vec<EventType> {
    vec![
        create_connected_event(),
        create_auth_success_event(),
        create_auth_failed_event(),
        create_reconnecting_event(),
        create_error_event_type(),
        create_job_received_event("test_job_1"),
        create_pool_message_event("Test message"),
        create_disconnected_event(create_pool_idle_timeout_disconnect(600)),
        create_disconnected_event(create_network_error_disconnect(
            Some(104),
            "Connection reset",
        )),
        create_disconnected_event(create_pool_requested_disconnect(None, None, 30)),
        create_disconnected_event(create_unknown_disconnect()),
    ]
}

/// Create a fixture of log events at various levels
pub fn fixture_log_events() -> Vec<LogEvent> {
    vec![
        create_info_event("Test info message"),
        create_warn_event("Test warning message"),
        create_error_event("Test error message"),
        create_info_event("✅ Ворки залогинились"),
        create_warn_event("⏰ Проблема с подключением"),
        create_error_event("🔴 Критическая ошибка"),
    ]
}

/// Create a fixture of milestone counts
pub fn fixture_milestone_counts() -> Vec<u32> {
    vec![60, 300, 600, 900, 1800, 3600]
}

/// Create a fixture of non-milestone counts
pub fn fixture_non_milestone_counts() -> Vec<u32> {
    vec![1, 50, 100, 200, 400, 500, 700, 1000, 2000, 5000]
}

/// Verify that a formatted message contains Russian text
pub fn assert_has_russian_text(message: &str) {
    // Simple check for Cyrillic characters
    let has_cyrillic = message.chars().any(|c| {
        let code = c as u32;
        (code >= 0x0400 && code <= 0x04FF) // Cyrillic block
    });

    assert!(
        has_cyrillic,
        "Message should contain Cyrillic text (Russian): {}",
        message
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use stratum_tester_lib::logging::{format_event, format_milestone};

    #[test]
    fn test_helper_create_log_events() {
        let info = create_info_event("info test");
        assert_eq!(info.level, "info");

        let warn = create_warn_event("warn test");
        assert_eq!(warn.level, "warn");

        let error = create_error_event("error test");
        assert_eq!(error.level, "error");
    }

    #[test]
    fn test_helper_create_event_types() {
        let connected = create_connected_event();
        assert!(matches!(connected, EventType::Connected));

        let job = create_job_received_event("test");
        assert!(matches!(job, EventType::JobReceived { .. }));
    }

    #[test]
    fn test_helper_create_disconnects() {
        let network_err = create_network_error_disconnect(Some(104), "test");
        assert!(matches!(network_err, DisconnectType::NetworkError { .. }));

        let idle = create_pool_idle_timeout_disconnect(600);
        assert!(matches!(idle, DisconnectType::PoolIdleTimeout { .. }));

        let requested = create_pool_requested_disconnect(None, None, 30);
        assert!(matches!(requested, DisconnectType::PoolRequested { .. }));

        let unknown = create_unknown_disconnect();
        assert!(matches!(unknown, DisconnectType::Unknown));
    }

    #[test]
    fn test_helper_fixtures() {
        let events = fixture_common_events();
        assert!(events.len() > 0);

        let log_events = fixture_log_events();
        assert!(log_events.len() > 0);

        let milestones = fixture_milestone_counts();
        assert_eq!(milestones.len(), 6);

        let non_milestones = fixture_non_milestone_counts();
        assert!(non_milestones.len() > 0);
    }

    #[test]
    fn test_validator_functions() {
        let msg = "Test message with ✅";
        assert_event_contains(msg, "Test");
        assert_event_contains(msg, "✅");
        assert_has_emoji(msg);
    }

    #[test]
    fn test_timestamp_validation() {
        let event = create_info_event("test");
        assert_valid_timestamp(&event.timestamp);
        assert_valid_log_event(&event);
    }
}
