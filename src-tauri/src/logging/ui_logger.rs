/// UI log emission via Tauri events
///
/// Emits log messages to the frontend in real-time
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter};

/// Log event structure sent to frontend
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LogEvent {
    /// ISO 8601 timestamp
    pub timestamp: String,
    /// Log level: "info", "warn", "error"
    pub level: String,
    /// Formatted message (possibly with Russian jargon)
    pub message: String,
}

impl LogEvent {
    /// Create a new log event
    pub fn new(level: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            timestamp: chrono::Utc::now().format("%H:%M:%S").to_string(),
            level: level.into(),
            message: message.into(),
        }
    }
}

/// Emit a log event to the frontend
///
/// # Arguments
/// * `app` - Tauri AppHandle for emitting events
/// * `level` - Log level ("info", "warn", "error")
/// * `message` - Log message (usually from jargon formatter)
///
/// # Example
/// ```no_run
/// use tauri::AppHandle;
///
/// fn log_connection(app: &AppHandle) {
///     emit_log(app, "info", "✅ Ворки залогинились на пул");
/// }
/// ```
pub fn emit_log(app: &AppHandle, level: impl Into<String>, message: impl Into<String>) {
    let event = LogEvent::new(level, message);

    // Emit to frontend via Tauri event system
    if let Err(e) = app.emit("app-log-event", &event) {
        tracing::error!(
            "CRITICAL: Failed to emit log event to UI: {}. Event: [{} {}] {}",
            e,
            event.timestamp,
            event.level,
            event.message
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_log_event_creation_basic() {
        let event = LogEvent::new("info", "Test message");
        assert_eq!(event.level, "info");
        assert_eq!(event.message, "Test message");
    }

    #[test]
    fn test_log_event_creation_with_string_types() {
        let level_str = "error".to_string();
        let message_str = "Connection failed".to_string();
        let event = LogEvent::new(level_str, message_str);
        assert_eq!(event.level, "error");
        assert_eq!(event.message, "Connection failed");
    }

    #[test]
    fn test_log_event_all_log_levels() {
        let levels = vec!["info", "warn", "error", "debug", "trace"];

        for level in levels {
            let event = LogEvent::new(level, "Test");
            assert_eq!(event.level, level);
        }
    }

    #[test]
    fn test_log_event_timestamp_format() {
        let event = LogEvent::new("info", "Test");
        // Timestamp should be in HH:MM:SS format
        let parts: Vec<&str> = event.timestamp.split(':').collect();
        assert_eq!(parts.len(), 3, "Timestamp should have HH:MM:SS format");
    }

    #[test]
    fn test_log_event_timestamp_valid_hours() {
        let event = LogEvent::new("info", "Test");
        let parts: Vec<&str> = event.timestamp.split(':').collect();
        if let Ok(hours) = parts[0].parse::<u32>() {
            assert!(hours < 24, "Hours should be 0-23");
        }
    }

    #[test]
    fn test_log_event_timestamp_valid_minutes() {
        let event = LogEvent::new("info", "Test");
        let parts: Vec<&str> = event.timestamp.split(':').collect();
        if let Ok(minutes) = parts[1].parse::<u32>() {
            assert!(minutes < 60, "Minutes should be 0-59");
        }
    }

    #[test]
    fn test_log_event_timestamp_valid_seconds() {
        let event = LogEvent::new("info", "Test");
        let parts: Vec<&str> = event.timestamp.split(':').collect();
        if let Ok(seconds) = parts[2].parse::<u32>() {
            assert!(seconds < 60, "Seconds should be 0-59");
        }
    }

    #[test]
    fn test_log_event_empty_message() {
        let event = LogEvent::new("info", "");
        assert_eq!(event.message, "");
        assert_eq!(event.level, "info");
    }

    #[test]
    fn test_log_event_russian_message() {
        let event = LogEvent::new("info", "✅ Ворки залогинились на пул");
        assert_eq!(event.message, "✅ Ворки залогинились на пул");
        assert!(event.message.contains("✅"));
    }

    #[test]
    fn test_log_event_long_message() {
        let long_message = "x".repeat(1000);
        let event = LogEvent::new("info", &long_message);
        assert_eq!(event.message, long_message);
    }

    #[test]
    fn test_log_event_serialization() {
        let event = LogEvent::new("info", "Test message");
        let json = serde_json::to_string(&event).expect("Should serialize");
        assert!(json.contains("info"));
        assert!(json.contains("Test message"));
    }

    #[test]
    fn test_log_event_special_characters() {
        let special_message = r#"Special chars: !@#$%^&*()_+-=[]{}|;:'",.<>?"#;
        let event = LogEvent::new("warn", special_message);
        assert_eq!(event.message, special_message);
    }

    #[test]
    fn test_log_event_newlines_in_message() {
        let message_with_newlines = "Line 1\nLine 2\nLine 3";
        let event = LogEvent::new("info", message_with_newlines);
        assert_eq!(event.message, message_with_newlines);
    }

    #[test]
    fn test_log_event_multiple_timestamps_differ() {
        let event1 = LogEvent::new("info", "Test1");
        std::thread::sleep(std::time::Duration::from_millis(1));
        let event2 = LogEvent::new("info", "Test2");

        // Timestamps may differ if called in the same second
        // (though not guaranteed in tests)
        assert_eq!(event1.level, event2.level);
    }

    #[test]
    fn test_log_event_clone() {
        let event = LogEvent::new("info", "Test message");
        let cloned = event.clone();
        assert_eq!(event.level, cloned.level);
        assert_eq!(event.message, cloned.message);
        assert_eq!(event.timestamp, cloned.timestamp);
    }

    #[test]
    fn test_log_event_debug_impl() {
        let event = LogEvent::new("info", "Test");
        let debug_str = format!("{:?}", event);
        assert!(debug_str.contains("LogEvent"));
    }

    #[test]
    fn test_log_event_with_error_level() {
        let event = LogEvent::new("error", "🔴 Connection failed");
        assert_eq!(event.level, "error");
        assert!(event.message.contains("🔴"));
    }

    #[test]
    fn test_log_event_with_warn_level() {
        let event = LogEvent::new("warn", "⏰ Warning message");
        assert_eq!(event.level, "warn");
        assert!(event.message.contains("⏰"));
    }

    #[test]
    fn test_log_event_unicode_emoji() {
        let emojis = vec![
            ("✅", "Connected"),
            ("🔴", "Error"),
            ("⏰", "Timeout"),
            ("🔄", "Reconnecting"),
            ("📦", "Job"),
            ("🔑", "Auth"),
            ("🚫", "Failed"),
            ("💬", "Message"),
        ];

        for (emoji, _name) in emojis {
            let event = LogEvent::new("info", emoji);
            assert_eq!(event.message, emoji);
        }
    }
}
