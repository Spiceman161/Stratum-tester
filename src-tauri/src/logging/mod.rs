/// Logging system with file rotation and UI emission
///
/// This module provides comprehensive logging for StratumTester with:
/// - Daily rotating file logs to %APPDATA%/StratumTester/logs/
/// - Real-time log emission to UI via Tauri events
/// - Russian mining jargon formatting for user-friendly messages
pub mod file_logger;
pub mod jargon;
pub mod ui_logger;

// Re-export commonly used functions
pub use file_logger::{create_file_appender, get_log_dir};
pub use jargon::{format_event, format_milestone};
pub use ui_logger::emit_log;
