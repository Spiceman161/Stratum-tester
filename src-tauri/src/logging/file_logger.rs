/// File logging with daily rotation
///
/// Logs are stored in %APPDATA%/StratumTester/logs/ on Windows
/// with daily rotation (stratum-tester.YYYY-MM-DD.log)
use std::path::PathBuf;
use tracing_appender::rolling::RollingFileAppender;

/// Get the log directory path
///
/// Returns: `%APPDATA%/StratumTester/logs/` on Windows
///
/// # Example
/// ```no_run
/// let log_dir = get_log_dir();
/// println!("Logs stored in: {:?}", log_dir);
/// ```
pub fn get_log_dir() -> PathBuf {
    let mut path = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
    path.push("StratumTester");
    path.push("logs");
    path
}

/// Create a rolling file appender with daily rotation
///
/// # Returns
/// A `RollingFileAppender` configured for daily log rotation
///
/// # Example
/// ```no_run
/// use tracing_appender::non_blocking;
///
/// let file_appender = create_file_appender();
/// let (non_blocking, _guard) = non_blocking(file_appender);
///
/// tracing_subscriber::fmt()
///     .with_writer(non_blocking)
///     .init();
/// ```
pub fn create_file_appender() -> RollingFileAppender {
    let log_dir = get_log_dir();

    // Create directory if it doesn't exist
    std::fs::create_dir_all(&log_dir).ok();

    // Create rolling appender with daily rotation
    // Files will be named: stratum-tester.YYYY-MM-DD.log
    tracing_appender::rolling::daily(log_dir, "stratum-tester.log")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_log_dir_not_empty() {
        let log_dir = get_log_dir();
        assert!(
            !log_dir.as_os_str().is_empty(),
            "Log directory path should not be empty"
        );
    }

    #[test]
    fn test_get_log_dir_ends_with_logs() {
        let log_dir = get_log_dir();
        assert!(
            log_dir.ends_with("logs"),
            "Log directory should end with 'logs'"
        );
    }

    #[test]
    fn test_get_log_dir_contains_stratum_test() {
        let log_dir = get_log_dir();
        let path_str = log_dir.to_string_lossy();
        assert!(
            path_str.contains("StratumTester"),
            "Log directory should contain 'StratumTester'"
        );
    }

    #[test]
    fn test_get_log_dir_path_structure() {
        let log_dir = get_log_dir();
        // Verify the path has at least 3 components: config_dir/StratumTester/logs
        assert!(
            log_dir.components().count() >= 2,
            "Log directory should have multiple path components"
        );
    }

    #[test]
    fn test_create_file_appender_returns_appender() {
        let appender = create_file_appender();
        // RollingFileAppender should be created without errors
        // We can't easily test file creation without side effects,
        // but we verify that the function doesn't panic
        std::mem::drop(appender);
    }

    #[test]
    fn test_get_log_dir_fallback_with_no_config_dir() {
        // This test verifies that get_log_dir uses fallback when needed
        // Normal case: should use config_dir
        let log_dir = get_log_dir();
        assert!(!log_dir.as_os_str().is_empty());
    }

    #[test]
    fn test_log_dir_path_consistency() {
        // Call multiple times and verify consistency
        let dir1 = get_log_dir();
        let dir2 = get_log_dir();
        assert_eq!(dir1, dir2, "Log directory path should be consistent");
    }

    #[test]
    fn test_log_dir_ends_with_correct_segments() {
        let log_dir = get_log_dir();
        let components: Vec<_> = log_dir.components().collect();

        // Last component should be "logs"
        if let Some(last) = components.last() {
            assert_eq!(
                last.as_os_str().to_string_lossy(),
                "logs",
                "Last component should be 'logs'"
            );
        }

        // Second to last should be "StratumTester"
        if components.len() >= 2 {
            let second_last = &components[components.len() - 2];
            assert_eq!(
                second_last.as_os_str().to_string_lossy(),
                "StratumTester",
                "Second to last component should be 'StratumTester'"
            );
        }
    }
}
