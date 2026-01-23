/// Integration tests for report generation and export
///
/// Tests cover PRD Section 3.5 (Report Generation & Export)
/// Testing HTML, PDF export functionality with complete report data
use chrono::{Duration, Utc};
use std::fs;
use std::path::Path;
use stratum_tester_lib::models::*;

// Helper to create a sample report for testing
fn create_sample_report() -> TestReport {
    TestReport {
        session_id: uuid::Uuid::new_v4(),
        config: ConnectionConfig {
            pool_address: "stratum.slushpool.com".to_string(),
            port: 3333,
            worker: "wallet.worker1".to_string(),
            password: "x".to_string(),
            protocol: ProtocolVersion::StratumV1,
            test_duration_secs: 3600,
        },
        start_time: Utc::now() - Duration::hours(1),
        end_time: Utc::now(),
        icmp_min_ms: 42.0,
        icmp_avg_ms: 67.0,
        icmp_max_ms: 156.0,
        stratum_min_ms: 48.0,
        stratum_avg_ms: 73.0,
        stratum_max_ms: 198.0,
        jitter_ms: 12.0,
        packet_loss_percent: 0.2,
        uptime_percent: 99.7,
        total_jobs_received: 3847,
        disconnect_stats: DisconnectStats {
            network_errors: 1,
            pool_idle_timeouts: 2,
            pool_requested: 0,
            total: 3,
        },
        disconnect_log: vec![
            DisconnectEvent::new(
                Utc::now() - Duration::minutes(50),
                DisconnectType::NetworkError {
                    error_code: Some(104),
                    error_message: "Connection reset by peer".to_string(),
                },
                3200,
                45,
            ),
            DisconnectEvent::new(
                Utc::now() - Duration::minutes(20),
                DisconnectType::PoolIdleTimeout {
                    idle_duration_sec: 612,
                },
                1800,
                612,
            ),
        ],
        server_assessment: Some(ServerAssessment {
            protocol_version: ProtocolVersion::StratumV1,
            server_software: Some("ckpool/1.0".to_string()),
            server_processing_min_ms: 20.0,
            server_processing_avg_ms: 33.0,
            server_processing_max_ms: 50.0,
            server_processing_jitter_ms: 8.0,
            server_processing_rating: Rating::Excellent,
            capabilities: ProtocolCapabilities::V1(StratumV1Capabilities::default()),
        }),
        network_rating: Rating::Good,
        stability_rating: Rating::Good,
        overall_rating: Rating::Good,
        overall_score: 78,
        jobs_per_minute: 0.0,
        latency_history: vec![],
    }
}

// ============================================================================
// HTML EXPORT TESTS
// ============================================================================

#[test]
fn test_html_export_creates_file() {
    let temp_dir = std::env::temp_dir().join("StratumTester_html_tests");
    let _ = fs::create_dir_all(&temp_dir);

    let report = create_sample_report();
    let output_path = temp_dir.join("report_basic.html");

    let result = stratum_tester_lib::report::html::export_html(
        &report,
        output_path.to_string_lossy().as_ref(),
    );

    assert!(result.is_ok());
    assert!(Path::new(&output_path).exists());

    // Cleanup
    let _ = fs::remove_file(&output_path);
    let _ = fs::remove_dir(&temp_dir);
}

#[test]
fn test_html_export_contains_title() {
    let temp_dir = std::env::temp_dir().join("StratumTester_html_tests");
    let _ = fs::create_dir_all(&temp_dir);

    let report = create_sample_report();
    let output_path = temp_dir.join("report_title.html");

    let _ = stratum_tester_lib::report::html::export_html(
        &report,
        output_path.to_string_lossy().as_ref(),
    );

    let content = fs::read_to_string(&output_path).expect("Failed to read HTML file");
    assert!(content.contains("ОТЧЕТ STRATUMTESTER"));
    assert!(content.contains("Отчет StratumTester"));

    // Cleanup
    let _ = fs::remove_file(&output_path);
    let _ = fs::remove_dir(&temp_dir);
}

#[test]
fn test_html_export_contains_pool_info() {
    let temp_dir = std::env::temp_dir().join("StratumTester_html_tests");
    let _ = fs::create_dir_all(&temp_dir);

    let report = create_sample_report();
    let output_path = temp_dir.join("report_pool.html");

    let _ = stratum_tester_lib::report::html::export_html(
        &report,
        output_path.to_string_lossy().as_ref(),
    );

    let content = fs::read_to_string(&output_path).expect("Failed to read HTML file");

    // Check for pool connection string
    assert!(content.contains("stratum+tcp://stratum.slushpool.com:3333"));
    // Check for worker
    assert!(content.contains("wallet.worker1"));
    // Check for protocol
    assert!(content.contains("Stratum V1"));

    // Cleanup
    let _ = fs::remove_file(&output_path);
    let _ = fs::remove_dir(&temp_dir);
}

#[test]
fn test_html_export_contains_metrics() {
    let temp_dir = std::env::temp_dir().join("StratumTester_html_tests");
    let _ = fs::create_dir_all(&temp_dir);

    let report = create_sample_report();
    let output_path = temp_dir.join("report_metrics.html");

    let _ = stratum_tester_lib::report::html::export_html(
        &report,
        output_path.to_string_lossy().as_ref(),
    );

    let content = fs::read_to_string(&output_path).expect("Failed to read HTML file");

    // Check for metric values
    assert!(content.contains("67")); // ICMP avg
    assert!(content.contains("73")); // Stratum avg
    assert!(content.contains("99.7")); // Uptime
    assert!(content.contains("3847")); // Jobs received

    // Cleanup
    let _ = fs::remove_file(&output_path);
    let _ = fs::remove_dir(&temp_dir);
}

#[test]
fn test_html_export_contains_disconnect_log() {
    let temp_dir = std::env::temp_dir().join("StratumTester_html_tests");
    let _ = fs::create_dir_all(&temp_dir);

    let report = create_sample_report();
    let output_path = temp_dir.join("report_log.html");

    let _ = stratum_tester_lib::report::html::export_html(
        &report,
        output_path.to_string_lossy().as_ref(),
    );

    let content = fs::read_to_string(&output_path).expect("Failed to read HTML file");

    // Check for disconnect log section (Russian text)
    assert!(content.contains("Сетевая ошибка") || content.contains("Отключени"));
    assert!(content.contains("Таймаут") || content.contains("пула"));

    // Cleanup
    let _ = fs::remove_file(&output_path);
    let _ = fs::remove_dir(&temp_dir);
}

#[test]
fn test_html_export_contains_server_assessment() {
    let temp_dir = std::env::temp_dir().join("StratumTester_html_tests");
    let _ = fs::create_dir_all(&temp_dir);

    let report = create_sample_report();
    let output_path = temp_dir.join("report_server.html");

    let _ = stratum_tester_lib::report::html::export_html(
        &report,
        output_path.to_string_lossy().as_ref(),
    );

    let content = fs::read_to_string(&output_path).expect("Failed to read HTML file");

    // Check for server assessment section (Russian text)
    assert!(content.contains("ОЦЕНКА СЕРВЕРА ПУЛА") || content.contains("Анализ отклика"));
    assert!(content.contains("Время обработки") || content.contains("обработк"));
    assert!(content.contains("ckpool/1.0"));

    // Cleanup
    let _ = fs::remove_file(&output_path);
    let _ = fs::remove_dir(&temp_dir);
}

#[test]
fn test_html_export_contains_valid_html_structure() {
    let temp_dir = std::env::temp_dir().join("StratumTester_html_tests");
    let _ = fs::create_dir_all(&temp_dir);

    let report = create_sample_report();
    let output_path = temp_dir.join("report_struct.html");

    let _ = stratum_tester_lib::report::html::export_html(
        &report,
        output_path.to_string_lossy().as_ref(),
    );

    let content = fs::read_to_string(&output_path).expect("Failed to read HTML file");

    // Check for HTML structure
    assert!(content.contains("<!DOCTYPE html>"));
    assert!(content.contains("<html lang=\"ru\">"));
    assert!(content.contains("</html>"));
    assert!(content.contains("<head>"));
    assert!(content.contains("</head>"));
    assert!(content.contains("<body>"));
    assert!(content.contains("</body>"));

    // Cleanup
    let _ = fs::remove_file(&output_path);
    let _ = fs::remove_dir(&temp_dir);
}

#[test]
fn test_html_export_contains_rating_colors() {
    let temp_dir = std::env::temp_dir().join("StratumTester_html_tests");
    let _ = fs::create_dir_all(&temp_dir);

    let report = create_sample_report();
    let output_path = temp_dir.join("report_colors.html");

    let _ = stratum_tester_lib::report::html::export_html(
        &report,
        output_path.to_string_lossy().as_ref(),
    );

    let content = fs::read_to_string(&output_path).expect("Failed to read HTML file");

    // Check for rating CSS classes
    assert!(content.contains("rating-"));

    // Cleanup
    let _ = fs::remove_file(&output_path);
    let _ = fs::remove_dir(&temp_dir);
}

#[test]
fn test_html_export_no_server_assessment() {
    let temp_dir = std::env::temp_dir().join("StratumTester_html_tests");
    let _ = fs::create_dir_all(&temp_dir);

    let mut report = create_sample_report();
    report.server_assessment = None; // No server assessment

    let output_path = temp_dir.join("report_no_server.html");

    let _ = stratum_tester_lib::report::html::export_html(
        &report,
        output_path.to_string_lossy().as_ref(),
    );

    let content = fs::read_to_string(&output_path).expect("Failed to read HTML file");

    // Should still have valid HTML structure even without server assessment (Russian text)
    assert!(content.contains("<!DOCTYPE html>"));
    assert!(content.contains("КАЧЕСТВО СЕТИ"));
    assert!(content.contains("СТАБИЛЬНОСТЬ ПОДКЛЮЧЕНИЯ"));

    // Cleanup
    let _ = fs::remove_file(&output_path);
    let _ = fs::remove_dir(&temp_dir);
}

// ============================================================================
// PDF EXPORT TESTS
// ============================================================================

#[test]
fn test_pdf_export_creates_file() {
    let temp_dir = std::env::temp_dir().join("StratumTester_pdf_tests");
    let _ = fs::create_dir_all(&temp_dir);

    let report = create_sample_report();
    let output_path = temp_dir.join("report_basic.pdf");

    let result = stratum_tester_lib::report::pdf::export_pdf(
        &report,
        output_path.to_string_lossy().as_ref(),
    );

    assert!(result.is_ok());
    assert!(Path::new(&output_path).exists());

    // Verify it's a PDF file (check magic bytes)
    let content = fs::read(&output_path).expect("Failed to read PDF file");
    assert!(content.starts_with(b"%PDF")); // PDF magic bytes

    // Cleanup
    let _ = fs::remove_file(&output_path);
    let _ = fs::remove_dir(&temp_dir);
}

#[test]
fn test_pdf_export_file_size_reasonable() {
    use std::time::{SystemTime, UNIX_EPOCH};

    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let temp_dir = std::env::temp_dir().join(format!("StratumTester_pdf_{}", timestamp));
    fs::create_dir_all(&temp_dir).expect("Failed to create temp dir");

    let report = create_sample_report();
    let output_path = temp_dir.join("report_size.pdf");

    stratum_tester_lib::report::pdf::export_pdf(
        &report,
        output_path.to_string_lossy().as_ref(),
    )
    .expect("Failed to export PDF");

    let metadata = fs::metadata(&output_path).expect("Failed to get file metadata");
    let file_size = metadata.len();

    // PDF should be at least 500 bytes and less than 1MB
    assert!(file_size > 500);
    assert!(file_size < 1_000_000);

    // Cleanup
    let _ = fs::remove_file(&output_path);
    let _ = fs::remove_dir(&temp_dir);
}

#[test]
fn test_pdf_export_contains_pool_info() {
    let temp_dir = std::env::temp_dir().join("StratumTester_pdf_tests");
    let _ = fs::create_dir_all(&temp_dir);

    let report = create_sample_report();
    let output_path = temp_dir.join("report_content.pdf");

    let _ = stratum_tester_lib::report::pdf::export_pdf(
        &report,
        output_path.to_string_lossy().as_ref(),
    );

    let content = fs::read(&output_path).expect("Failed to read PDF file");
    let content_str = String::from_utf8_lossy(&content);

    // Check for some text content in PDF
    assert!(content_str.contains("StratumTester REPORT") || content_str.contains("StratumTester")); // At least one variant
    assert!(content_str.contains("stratum+tcp") || content_str.contains("3333"));

    // Cleanup
    let _ = fs::remove_file(&output_path);
    let _ = fs::remove_dir(&temp_dir);
}

#[test]
fn test_pdf_export_with_server_assessment() {
    let temp_dir = std::env::temp_dir().join("StratumTester_pdf_tests");
    let _ = fs::create_dir_all(&temp_dir);

    let report = create_sample_report();
    let output_path = temp_dir.join("report_with_server.pdf");

    let result = stratum_tester_lib::report::pdf::export_pdf(
        &report,
        output_path.to_string_lossy().as_ref(),
    );

    assert!(result.is_ok());
    assert!(Path::new(&output_path).exists());

    // Cleanup
    let _ = fs::remove_file(&output_path);
    let _ = fs::remove_dir(&temp_dir);
}

#[test]
fn test_pdf_export_invalid_path() {
    #[cfg(target_os = "windows")]
    let invalid_path = "Z:\\nonexistent\\path\\report.pdf";
    #[cfg(not(target_os = "windows"))]
    let invalid_path = "/nonexistent/path/that/does/not/exist/report.pdf";

    let report = create_sample_report();
    let result = stratum_tester_lib::report::pdf::export_pdf(&report, invalid_path);

    // Should fail due to invalid path
    assert!(result.is_err());
}

// ============================================================================
// EXPORT THROUGH COMMON INTERFACE TESTS
// ============================================================================

#[test]
fn test_export_html_through_interface() {
    let temp_dir = std::env::temp_dir().join("StratumTester_export_tests_html");
    let _ = fs::create_dir_all(&temp_dir);

    let report = create_sample_report();
    let output_path = temp_dir.join("report_interface.html");

    let result = stratum_tester_lib::report::export(
        report,
        ExportFormat::Html,
        output_path.to_string_lossy().as_ref(),
    );

    assert!(result.is_ok());
    assert!(Path::new(&output_path).exists());

    // Cleanup
    let _ = fs::remove_file(&output_path);
    let _ = fs::remove_dir(&temp_dir);
}

#[test]
fn test_export_pdf_through_interface() {
    let temp_dir = std::env::temp_dir().join("StratumTester_export_tests_pdf");
    let _ = fs::create_dir_all(&temp_dir);

    let report = create_sample_report();
    let output_path = temp_dir.join("report_interface.pdf");

    let result = stratum_tester_lib::report::export(
        report,
        ExportFormat::Pdf,
        output_path.to_string_lossy().as_ref(),
    );

    assert!(result.is_ok());
    assert!(Path::new(&output_path).exists());

    // Cleanup
    let _ = fs::remove_file(&output_path);
    let _ = fs::remove_dir(&temp_dir);
}

#[test]
fn test_export_png_returns_error() {
    let report = create_sample_report();

    let result =
        stratum_tester_lib::report::export(report, ExportFormat::Png, "/some/path/report.png");

    // PNG export should return error (requires frontend html2canvas)
    assert!(result.is_err());
}

// ============================================================================
// NETWORK ERRORS COLOR CODING TESTS
// ============================================================================

#[test]
fn test_html_network_errors_zero_shows_excellent() {
    let temp_dir = std::env::temp_dir().join("StratumTester_html_tests");
    let _ = fs::create_dir_all(&temp_dir);

    let mut report = create_sample_report();
    report.disconnect_stats.network_errors = 0;
    let output_path = temp_dir.join("report_no_errors.html");

    let _ = stratum_tester_lib::report::html::export_html(
        &report,
        output_path.to_string_lossy().as_ref(),
    );

    let content = fs::read_to_string(&output_path).expect("Failed to read HTML file");

    // When network_errors = 0, should use rating-excellent (green) color
    assert!(content.contains("rating-excellent\">0</span>")); // Check for excellent rating with value 0

    // Cleanup
    let _ = fs::remove_file(&output_path);
    let _ = fs::remove_dir(&temp_dir);
}

#[test]
fn test_html_network_errors_one_shows_good() {
    let temp_dir = std::env::temp_dir().join("StratumTester_html_tests");
    let _ = fs::create_dir_all(&temp_dir);

    let mut report = create_sample_report();
    report.disconnect_stats.network_errors = 1;
    let output_path = temp_dir.join("report_one_error.html");

    let _ = stratum_tester_lib::report::html::export_html(
        &report,
        output_path.to_string_lossy().as_ref(),
    );

    let content = fs::read_to_string(&output_path).expect("Failed to read HTML file");

    // When network_errors = 1, should use rating-good color
    assert!(content.contains("rating-good\">1</span>")); // Check for good rating with value 1

    // Cleanup
    let _ = fs::remove_file(&output_path);
    let _ = fs::remove_dir(&temp_dir);
}

#[test]
fn test_html_network_errors_multiple_shows_acceptable() {
    let temp_dir = std::env::temp_dir().join("StratumTester_html_tests");
    let _ = fs::create_dir_all(&temp_dir);

    let mut report = create_sample_report();
    report.disconnect_stats.network_errors = 7;
    let output_path = temp_dir.join("report_multiple_errors.html");

    let _ = stratum_tester_lib::report::html::export_html(
        &report,
        output_path.to_string_lossy().as_ref(),
    );

    let content = fs::read_to_string(&output_path).expect("Failed to read HTML file");

    // When network_errors = 7, should use rating-acceptable color
    assert!(content.contains("rating-acceptable\">7</span>")); // Check for acceptable rating with value 7

    // Cleanup
    let _ = fs::remove_file(&output_path);
    let _ = fs::remove_dir(&temp_dir);
}

#[test]
fn test_html_network_errors_many_shows_poor() {
    let temp_dir = std::env::temp_dir().join("StratumTester_html_tests");
    let _ = fs::create_dir_all(&temp_dir);

    let mut report = create_sample_report();
    report.disconnect_stats.network_errors = 25;
    let output_path = temp_dir.join("report_many_errors.html");

    let _ = stratum_tester_lib::report::html::export_html(
        &report,
        output_path.to_string_lossy().as_ref(),
    );

    let content = fs::read_to_string(&output_path).expect("Failed to read HTML file");

    // When network_errors = 25, should use rating-poor color
    assert!(content.contains("rating-poor\">25</span>")); // Check for poor rating with value 25

    // Cleanup
    let _ = fs::remove_file(&output_path);
    let _ = fs::remove_dir(&temp_dir);
}
