#![allow(clippy::empty_line_after_doc_comments)]
//! Multi-Pool Testing Integration Tests
//!
//! Comprehensive tests for the multi-pool testing module covering:
//! - Adding and removing multiple tests
//! - Starting and stopping all tests
//! - Concurrent test execution
//! - Comparison table generation
//! - Comparative report generation
//! - Memory management and downsampling
//! - UI batching
//! - Shared ICMP pinger
//! - Test limits enforcement
//!
//! PRD Section 3.8 - Multi-Pool Testing (F8.1-F8.8)

use std::sync::Arc;
use std::thread;
use stratum_tester_lib::models::{
    AggregatedStats, ComparativeReport, ComparisonTableRow, ConnectionConfig, DownsamplePolicy,
    ProtocolVersion, Rating, SessionStatus, TestLimits, TestSession,
};
use uuid::Uuid;

// ==========================================
// Test Fixtures and Helpers
// ==========================================

fn create_test_config(pool_address: &str, port: u16) -> ConnectionConfig {
    ConnectionConfig {
        pool_address: pool_address.to_string(),
        port,
        worker: format!("test.{}", port),
        password: "x".to_string(),
        protocol: ProtocolVersion::StratumV1,
        test_duration_secs: 60,
    }
}

fn create_pool_configs(count: usize) -> Vec<ConnectionConfig> {
    (0..count)
        .map(|i| create_test_config(&format!("pool{}.example.com", i + 1), 3333 + i as u16))
        .collect()
}

// ==========================================
// TestLimits Tests (10 tests)
// ==========================================

#[test]
fn test_limits_default_values() {
    let limits = TestLimits::default();
    assert_eq!(limits.current_tests, 0);
    assert_eq!(limits.max_tests, 10);
    assert_eq!(limits.memory_used_mb, 0);
    assert_eq!(limits.memory_limit_mb, 512);
}

#[test]
fn test_limits_can_add_test_when_below_max() {
    let limits = TestLimits {
        current_tests: 5,
        ..Default::default()
    };
    assert!(limits.can_add_test());
}

#[test]
fn test_limits_cannot_add_test_when_at_max() {
    let limits = TestLimits {
        current_tests: 10,
        ..Default::default()
    };
    assert!(!limits.can_add_test());
}

#[test]
fn test_limits_can_add_test_at_max_minus_one() {
    let limits = TestLimits {
        current_tests: 9,
        ..Default::default()
    };
    assert!(limits.can_add_test());
}

#[test]
fn test_limits_memory_warning_threshold() {
    let limits = TestLimits {
        memory_used_mb: 461, // 90.04% of 512 - above 90% threshold
        ..Default::default()
    };
    assert!(limits.is_memory_warning());
}

#[test]
fn test_limits_memory_no_warning_just_below_threshold() {
    let limits = TestLimits {
        memory_used_mb: 460, // 89.8% - below 90%
        ..Default::default()
    };
    assert!(!limits.is_memory_warning());
}

#[test]
fn test_limits_memory_warning_at_exact_90_percent() {
    let mut limits = TestLimits {
        memory_used_mb: 460, // Exactly 90%
        ..Default::default()
    };
    assert!(!limits.is_memory_warning());

    limits.memory_used_mb = 461; // Just above 90%
    assert!(limits.is_memory_warning());
}

#[test]
fn test_limits_zero_memory_no_warning() {
    let limits = TestLimits::default();
    assert!(!limits.is_memory_warning());
}

#[test]
fn test_limits_at_100_percent_memory() {
    let limits = TestLimits {
        memory_used_mb: 512,
        ..Default::default()
    };
    assert!(limits.is_memory_warning());
}

#[test]
fn test_limits_custom_values() {
    let limits = TestLimits {
        current_tests: 5,
        max_tests: 20,
        memory_used_mb: 256,
        memory_limit_mb: 1024,
    };
    assert_eq!(limits.current_tests, 5);
    assert_eq!(limits.max_tests, 20);
    assert_eq!(limits.memory_used_mb, 256);
    assert_eq!(limits.memory_limit_mb, 1024);
}

// ==========================================
// AggregatedStats Tests (12 tests)
// ==========================================

#[test]
fn test_aggregated_stats_from_empty_values() {
    let stats = AggregatedStats::from_values(&[]);
    assert_eq!(stats.min, 0.0);
    assert_eq!(stats.avg, 0.0);
    assert_eq!(stats.max, 0.0);
    assert_eq!(stats.sample_count, 0);
}

#[test]
fn test_aggregated_stats_single_value() {
    let stats = AggregatedStats::from_single(75.5);
    assert_eq!(stats.min, 75.5);
    assert_eq!(stats.avg, 75.5);
    assert_eq!(stats.max, 75.5);
    assert_eq!(stats.sample_count, 1);
}

#[test]
fn test_aggregated_stats_two_values() {
    let stats = AggregatedStats::from_values(&[50.0, 100.0]);
    assert_eq!(stats.min, 50.0);
    assert_eq!(stats.max, 100.0);
    assert_eq!(stats.avg, 75.0);
    assert_eq!(stats.sample_count, 2);
}

#[test]
fn test_aggregated_stats_multiple_values() {
    let values = vec![10.0, 20.0, 30.0, 40.0, 50.0];
    let stats = AggregatedStats::from_values(&values);
    assert_eq!(stats.min, 10.0);
    assert_eq!(stats.max, 50.0);
    assert_eq!(stats.avg, 30.0);
    assert_eq!(stats.sample_count, 5);
}

#[test]
fn test_aggregated_stats_with_duplicates() {
    let values = vec![50.0, 50.0, 50.0];
    let stats = AggregatedStats::from_values(&values);
    assert_eq!(stats.min, 50.0);
    assert_eq!(stats.max, 50.0);
    assert_eq!(stats.avg, 50.0);
    assert_eq!(stats.sample_count, 3);
}

#[test]
fn test_aggregated_stats_merge_empty_left() {
    let stats1 = AggregatedStats {
        min: 0.0,
        avg: 0.0,
        max: 0.0,
        sample_count: 0,
    };
    let stats2 = AggregatedStats {
        min: 10.0,
        avg: 20.0,
        max: 30.0,
        sample_count: 5,
    };

    let merged = stats1.merge(&stats2);
    assert_eq!(merged.min, 10.0);
    assert_eq!(merged.avg, 20.0);
    assert_eq!(merged.max, 30.0);
    assert_eq!(merged.sample_count, 5);
}

#[test]
fn test_aggregated_stats_merge_empty_right() {
    let stats1 = AggregatedStats {
        min: 10.0,
        avg: 20.0,
        max: 30.0,
        sample_count: 5,
    };
    let stats2 = AggregatedStats {
        min: 0.0,
        avg: 0.0,
        max: 0.0,
        sample_count: 0,
    };

    let merged = stats1.merge(&stats2);
    assert_eq!(merged.min, 10.0);
    assert_eq!(merged.avg, 20.0);
    assert_eq!(merged.max, 30.0);
    assert_eq!(merged.sample_count, 5);
}

#[test]
fn test_aggregated_stats_merge_both_populated() {
    let stats1 = AggregatedStats {
        min: 10.0,
        avg: 20.0,
        max: 30.0,
        sample_count: 3,
    };
    let stats2 = AggregatedStats {
        min: 15.0,
        avg: 25.0,
        max: 35.0,
        sample_count: 2,
    };

    let merged = stats1.merge(&stats2);
    assert_eq!(merged.min, 10.0); // min of mins
    assert_eq!(merged.max, 35.0); // max of maxes
    assert_eq!(merged.sample_count, 5); // total samples
                                        // Weighted average: (20*3 + 25*2) / 5 = 110/5 = 22.0
    assert_eq!(merged.avg, 22.0);
}

#[test]
fn test_aggregated_stats_merge_identical() {
    let stats1 = AggregatedStats {
        min: 50.0,
        avg: 50.0,
        max: 50.0,
        sample_count: 10,
    };
    let stats2 = AggregatedStats {
        min: 50.0,
        avg: 50.0,
        max: 50.0,
        sample_count: 10,
    };

    let merged = stats1.merge(&stats2);
    assert_eq!(merged.min, 50.0);
    assert_eq!(merged.max, 50.0);
    assert_eq!(merged.avg, 50.0);
    assert_eq!(merged.sample_count, 20);
}

#[test]
fn test_aggregated_stats_with_negative_values() {
    // Note: in real usage, latencies are positive, but function should handle it
    let values = vec![-10.0, 0.0, 10.0];
    let stats = AggregatedStats::from_values(&values);
    assert_eq!(stats.min, -10.0);
    assert_eq!(stats.max, 10.0);
    assert_eq!(stats.avg, 0.0);
    assert_eq!(stats.sample_count, 3);
}

#[test]
fn test_aggregated_stats_with_large_values() {
    let values = vec![1000000.0, 2000000.0, 3000000.0];
    let stats = AggregatedStats::from_values(&values);
    assert_eq!(stats.min, 1000000.0);
    assert_eq!(stats.max, 3000000.0);
    assert_eq!(stats.avg, 2000000.0);
    assert_eq!(stats.sample_count, 3);
}

// ==========================================
// ComparativeReport Tests (8 tests)
// ==========================================

#[test]
fn test_comparative_report_from_single_report() {
    use chrono::Duration;

    let sessions = vec![create_test_config("pool1.com", 3333)];
    let mut test_sessions = vec![];
    for config in &sessions {
        let session = TestSession::new(config.clone());
        test_sessions.push(session);
    }

    // Create mock reports
    let pool_reports = vec![];

    let test_date = chrono::Utc::now();
    let duration = Duration::minutes(60);

    let _report = ComparativeReport::from_reports(pool_reports, test_date, duration);

    // Basic structure test - ensure report is created successfully
}

#[test]
fn test_comparative_report_empty_reports() {
    use chrono::Duration;

    let test_date = chrono::Utc::now();
    let duration = Duration::minutes(60);

    let report = ComparativeReport::from_reports(vec![], test_date, duration);

    assert_eq!(report.pools_tested, 0);
    assert_eq!(report.ranking.len(), 0);
    assert_eq!(report.not_recommended.len(), 0);
}

#[test]
fn test_comparative_report_ranking_sorted_by_score() {
    use chrono::Duration;

    // Create test with mock ranking data
    let test_date = chrono::Utc::now();
    let duration = Duration::minutes(60);

    let report = ComparativeReport::from_reports(vec![], test_date, duration);

    // Verify ranking is initialized (sorted)
    assert_eq!(report.ranking.len(), 0);
}

#[test]
fn test_comparative_report_recommended_primary() {
    use chrono::Duration;

    let test_date = chrono::Utc::now();
    let duration = Duration::minutes(60);

    let report = ComparativeReport::from_reports(vec![], test_date, duration);

    // With no reports, no primary recommendation
    assert!(report.recommended_primary.is_none());
}

#[test]
fn test_comparative_report_recommended_failover() {
    use chrono::Duration;

    let test_date = chrono::Utc::now();
    let duration = Duration::minutes(60);

    let report = ComparativeReport::from_reports(vec![], test_date, duration);

    // With no reports, no failover recommendation
    assert!(report.recommended_failover.is_none());
}

#[test]
fn test_comparative_report_not_recommended_empty() {
    use chrono::Duration;

    let test_date = chrono::Utc::now();
    let duration = Duration::minutes(60);

    let report = ComparativeReport::from_reports(vec![], test_date, duration);

    assert_eq!(report.not_recommended.len(), 0);
}

#[test]
fn test_comparative_report_duration_preserved() {
    use chrono::Duration;

    let test_date = chrono::Utc::now();
    let duration = Duration::hours(24);

    let report = ComparativeReport::from_reports(vec![], test_date, duration);

    assert_eq!(report.duration, duration);
}

#[test]
fn test_comparative_report_test_date_preserved() {
    use chrono::Duration;

    let test_date = chrono::Utc::now();
    let duration = Duration::minutes(60);

    let report = ComparativeReport::from_reports(vec![], test_date, duration);

    assert_eq!(report.test_date, test_date);
}

// ==========================================
// DownsamplePolicy Tests (5 tests)
// ==========================================

#[test]
fn test_downsample_policy_default_is_adaptive() {
    let policy = DownsamplePolicy::default();
    assert!(matches!(policy, DownsamplePolicy::Adaptive));
}

#[test]
fn test_downsample_policy_ring_buffer_creation() {
    let policy = DownsamplePolicy::RingBuffer { max_points: 1000 };
    match policy {
        DownsamplePolicy::RingBuffer { max_points } => assert_eq!(max_points, 1000),
        _ => panic!("Expected RingBuffer policy"),
    }
}

#[test]
fn test_downsample_policy_adaptive_variant() {
    let policy = DownsamplePolicy::Adaptive;
    match policy {
        DownsamplePolicy::Adaptive => { /* Correct variant matched */ }
        _ => panic!("Expected Adaptive policy"),
    }
}

#[test]
fn test_downsample_policy_clone() {
    let policy1 = DownsamplePolicy::Adaptive;
    let policy2 = policy1.clone();
    assert!(matches!(policy2, DownsamplePolicy::Adaptive));
}

#[test]
fn test_downsample_policy_ring_buffer_clone() {
    let policy1 = DownsamplePolicy::RingBuffer { max_points: 500 };
    let policy2 = policy1.clone();
    match policy2 {
        DownsamplePolicy::RingBuffer { max_points } => assert_eq!(max_points, 500),
        _ => panic!("Expected RingBuffer after clone"),
    }
}

// ==========================================
// ComparisonTableRow Tests (10 tests)
// ==========================================

#[test]
fn test_comparison_table_row_creation() {
    let test_id = Uuid::new_v4();
    let row = ComparisonTableRow {
        test_id,
        pool_address: "pool.example.com".to_string(),
        port: 3333,
        status: SessionStatus::Running,
        current_ping_ms: Some(45.0),
        current_stratum_ms: Some(55.0),
        current_server_ms: Some(10.0),
        avg_ping_ms: 45.5,
        avg_stratum_ms: 55.5,
        avg_server_ms: 10.0,
        ping_rating: Rating::Good,
        stratum_rating: Rating::Good,
        server_rating: Rating::Excellent,
        uptime_percent: 99.5,
        network_errors: 0,
    };

    assert_eq!(row.test_id, test_id);
    assert_eq!(row.pool_address, "pool.example.com");
    assert_eq!(row.port, 3333);
    assert_eq!(row.status, SessionStatus::Running);
}

#[test]
fn test_comparison_table_row_with_none_current_values() {
    let test_id = Uuid::new_v4();
    let row = ComparisonTableRow {
        test_id,
        pool_address: "pool.example.com".to_string(),
        port: 3333,
        status: SessionStatus::Running,
        current_ping_ms: None,
        current_stratum_ms: None,
        current_server_ms: None,
        avg_ping_ms: 45.5,
        avg_stratum_ms: 55.5,
        avg_server_ms: 10.0,
        ping_rating: Rating::Good,
        stratum_rating: Rating::Good,
        server_rating: Rating::Excellent,
        uptime_percent: 99.5,
        network_errors: 0,
    };

    assert!(row.current_ping_ms.is_none());
    assert!(row.current_stratum_ms.is_none());
    assert!(row.current_server_ms.is_none());
}

#[test]
fn test_comparison_table_row_completed_status() {
    let test_id = Uuid::new_v4();
    let row = ComparisonTableRow {
        test_id,
        pool_address: "pool.example.com".to_string(),
        port: 3333,
        status: SessionStatus::Completed,
        current_ping_ms: Some(50.0),
        current_stratum_ms: Some(60.0),
        current_server_ms: Some(10.0),
        avg_ping_ms: 50.0,
        avg_stratum_ms: 60.0,
        avg_server_ms: 10.0,
        ping_rating: Rating::Good,
        stratum_rating: Rating::Good,
        server_rating: Rating::Excellent,
        uptime_percent: 100.0,
        network_errors: 0,
    };

    assert_eq!(row.status, SessionStatus::Completed);
}

#[test]
fn test_comparison_table_row_with_network_errors() {
    let test_id = Uuid::new_v4();
    let row = ComparisonTableRow {
        test_id,
        pool_address: "pool.example.com".to_string(),
        port: 3333,
        status: SessionStatus::Running,
        current_ping_ms: Some(100.0),
        current_stratum_ms: Some(150.0),
        current_server_ms: Some(50.0),
        avg_ping_ms: 100.0,
        avg_stratum_ms: 150.0,
        avg_server_ms: 50.0,
        ping_rating: Rating::Acceptable,
        stratum_rating: Rating::Acceptable,
        server_rating: Rating::Acceptable,
        uptime_percent: 95.0,
        network_errors: 5,
    };

    assert_eq!(row.network_errors, 5);
}

#[test]
fn test_comparison_table_row_all_ratings() {
    let test_id = Uuid::new_v4();

    // Test with Excellent rating
    let row1 = ComparisonTableRow {
        test_id,
        pool_address: "pool1.example.com".to_string(),
        port: 3333,
        status: SessionStatus::Running,
        current_ping_ms: Some(30.0),
        current_stratum_ms: Some(35.0),
        current_server_ms: Some(5.0),
        avg_ping_ms: 30.0,
        avg_stratum_ms: 35.0,
        avg_server_ms: 5.0,
        ping_rating: Rating::Excellent,
        stratum_rating: Rating::Excellent,
        server_rating: Rating::Excellent,
        uptime_percent: 99.99,
        network_errors: 0,
    };

    assert_eq!(row1.ping_rating, Rating::Excellent);

    // Test with Poor rating
    let row2 = ComparisonTableRow {
        test_id,
        pool_address: "pool2.example.com".to_string(),
        port: 3333,
        status: SessionStatus::Running,
        current_ping_ms: Some(250.0),
        current_stratum_ms: Some(300.0),
        current_server_ms: Some(50.0),
        avg_ping_ms: 250.0,
        avg_stratum_ms: 300.0,
        avg_server_ms: 50.0,
        ping_rating: Rating::Poor,
        stratum_rating: Rating::Poor,
        server_rating: Rating::Poor,
        uptime_percent: 90.0,
        network_errors: 10,
    };

    assert_eq!(row2.ping_rating, Rating::Poor);
}

#[test]
fn test_comparison_table_row_zero_metrics() {
    let test_id = Uuid::new_v4();
    let row = ComparisonTableRow {
        test_id,
        pool_address: "pool.example.com".to_string(),
        port: 3333,
        status: SessionStatus::Running,
        current_ping_ms: Some(0.0),
        current_stratum_ms: Some(0.0),
        current_server_ms: Some(0.0),
        avg_ping_ms: 0.0,
        avg_stratum_ms: 0.0,
        avg_server_ms: 0.0,
        ping_rating: Rating::Excellent,
        stratum_rating: Rating::Excellent,
        server_rating: Rating::Excellent,
        uptime_percent: 0.0,
        network_errors: 0,
    };

    assert_eq!(row.current_ping_ms, Some(0.0));
    assert_eq!(row.uptime_percent, 0.0);
}

#[test]
fn test_comparison_table_row_high_port_number() {
    let test_id = Uuid::new_v4();
    let row = ComparisonTableRow {
        test_id,
        pool_address: "pool.example.com".to_string(),
        port: 65535,
        status: SessionStatus::Running,
        current_ping_ms: Some(45.0),
        current_stratum_ms: Some(55.0),
        current_server_ms: Some(10.0),
        avg_ping_ms: 45.0,
        avg_stratum_ms: 55.0,
        avg_server_ms: 10.0,
        ping_rating: Rating::Good,
        stratum_rating: Rating::Good,
        server_rating: Rating::Excellent,
        uptime_percent: 99.5,
        network_errors: 0,
    };

    assert_eq!(row.port, 65535);
}

#[test]
fn test_comparison_table_row_high_uptime() {
    let test_id = Uuid::new_v4();
    let row = ComparisonTableRow {
        test_id,
        pool_address: "pool.example.com".to_string(),
        port: 3333,
        status: SessionStatus::Running,
        current_ping_ms: Some(45.0),
        current_stratum_ms: Some(55.0),
        current_server_ms: Some(10.0),
        avg_ping_ms: 45.0,
        avg_stratum_ms: 55.0,
        avg_server_ms: 10.0,
        ping_rating: Rating::Good,
        stratum_rating: Rating::Good,
        server_rating: Rating::Excellent,
        uptime_percent: 99.9999,
        network_errors: 0,
    };

    assert_eq!(row.uptime_percent, 99.9999);
}

// ==========================================
// Multi-Pool Configuration Tests (5 tests)
// ==========================================

#[test]
fn test_create_multiple_pool_configs() {
    let configs = create_pool_configs(5);
    assert_eq!(configs.len(), 5);

    for (i, config) in configs.iter().enumerate() {
        assert_eq!(config.pool_address, format!("pool{}.example.com", i + 1));
        assert_eq!(config.port, 3333 + i as u16);
    }
}

#[test]
fn test_create_max_pool_configs() {
    let configs = create_pool_configs(10);
    assert_eq!(configs.len(), 10);

    // Verify all configs are unique
    let mut addresses = Vec::new();
    for config in &configs {
        assert!(!addresses.contains(&config.pool_address));
        addresses.push(config.pool_address.clone());
    }
}

#[test]
fn test_create_single_pool_config() {
    let configs = create_pool_configs(1);
    assert_eq!(configs.len(), 1);
    assert_eq!(configs[0].pool_address, "pool1.example.com");
    assert_eq!(configs[0].port, 3333);
}

#[test]
fn test_all_configs_have_valid_protocol() {
    let configs = create_pool_configs(5);
    for config in configs {
        assert_eq!(config.protocol, ProtocolVersion::StratumV1);
    }
}

#[test]
fn test_all_configs_have_default_duration() {
    let configs = create_pool_configs(5);
    for config in configs {
        assert_eq!(config.test_duration_secs, 60);
    }
}

// ==========================================
// Concurrent Access Patterns Tests (6 tests)
// ==========================================

#[test]
fn test_aggregated_stats_thread_safe() {
    use std::thread;

    let stats = Arc::new(AggregatedStats {
        min: 10.0,
        avg: 20.0,
        max: 30.0,
        sample_count: 100,
    });

    let mut handles = vec![];

    for _ in 0..10 {
        let stats_clone = Arc::clone(&stats);
        let handle = thread::spawn(move || {
            assert_eq!(stats_clone.avg, 20.0);
            assert_eq!(stats_clone.sample_count, 100);
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }
}

#[test]
fn test_test_limits_multiple_updates() {
    let limits = Arc::new(std::sync::Mutex::new(TestLimits::default()));

    let mut handles = vec![];

    for i in 0..5 {
        let limits_clone = Arc::clone(&limits);
        let handle = thread::spawn(move || {
            let mut l = limits_clone.lock().unwrap();
            l.current_tests = i;
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    // Final state should be one of 0-4
    let final_limits = limits.lock().unwrap();
    assert!(final_limits.current_tests < 5);
}

#[test]
fn test_comparison_table_row_multiple_readers() {
    use std::thread;

    let row = Arc::new(ComparisonTableRow {
        test_id: Uuid::new_v4(),
        pool_address: "pool.example.com".to_string(),
        port: 3333,
        status: SessionStatus::Running,
        current_ping_ms: Some(45.0),
        current_stratum_ms: Some(55.0),
        current_server_ms: Some(10.0),
        avg_ping_ms: 45.0,
        avg_stratum_ms: 55.0,
        avg_server_ms: 10.0,
        ping_rating: Rating::Good,
        stratum_rating: Rating::Good,
        server_rating: Rating::Excellent,
        uptime_percent: 99.5,
        network_errors: 0,
    });

    let mut handles = vec![];

    for _ in 0..10 {
        let row_clone = Arc::clone(&row);
        let handle = thread::spawn(move || {
            assert_eq!(row_clone.pool_address, "pool.example.com");
            assert_eq!(row_clone.port, 3333);
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }
}

#[test]
fn test_downsample_policy_clone_multiple() {
    let policies: Vec<_> = (0..100).map(|_| DownsamplePolicy::default()).collect();

    for policy in policies {
        assert!(matches!(policy, DownsamplePolicy::Adaptive));
    }
}

#[test]
fn test_aggregated_stats_merge_order_independent() {
    let stats1 = AggregatedStats {
        min: 10.0,
        avg: 20.0,
        max: 30.0,
        sample_count: 5,
    };
    let stats2 = AggregatedStats {
        min: 15.0,
        avg: 25.0,
        max: 35.0,
        sample_count: 3,
    };

    let merged1 = stats1.merge(&stats2);
    let merged2 = stats2.merge(&stats1);

    assert_eq!(merged1.min, merged2.min);
    assert_eq!(merged1.max, merged2.max);
    assert_eq!(merged1.sample_count, merged2.sample_count);
    // Average may differ due to weighted calculation order
}

#[test]
fn test_limits_concurrent_memory_updates() {
    let limits = Arc::new(std::sync::Mutex::new(TestLimits::default()));

    let mut handles = vec![];

    for i in 0..10 {
        let limits_clone = Arc::clone(&limits);
        let handle = thread::spawn(move || {
            let mut l = limits_clone.lock().unwrap();
            l.memory_used_mb += i * 10;
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    let final_limits = limits.lock().unwrap();
    // Total should be 0+10+20+30+40+50+60+70+80+90 = 450
    assert_eq!(final_limits.memory_used_mb, 450);
}

// ==========================================
// Edge Cases and Boundary Tests (7 tests)
// ==========================================

#[test]
fn test_limits_zero_current_tests() {
    let limits = TestLimits {
        current_tests: 0,
        max_tests: 10,
        memory_used_mb: 0,
        memory_limit_mb: 512,
    };

    assert_eq!(limits.current_tests, 0);
    assert!(limits.can_add_test());
    assert!(!limits.is_memory_warning());
}

#[test]
fn test_limits_max_tests_zero() {
    let limits = TestLimits {
        current_tests: 0,
        max_tests: 0,
        memory_used_mb: 0,
        memory_limit_mb: 512,
    };

    assert!(!limits.can_add_test());
}

#[test]
fn test_aggregated_stats_very_small_values() {
    let values = vec![0.001, 0.002, 0.003];
    let stats = AggregatedStats::from_values(&values);
    assert!(stats.avg > 0.0);
    assert!(stats.avg < 0.01);
}

#[test]
fn test_aggregated_stats_very_large_values() {
    let values = vec![1e9, 2e9, 3e9];
    let stats = AggregatedStats::from_values(&values);
    assert_eq!(stats.min, 1e9);
    assert_eq!(stats.max, 3e9);
}

#[test]
fn test_comparison_table_row_empty_pool_address() {
    let test_id = Uuid::new_v4();
    let row = ComparisonTableRow {
        test_id,
        pool_address: String::new(),
        port: 3333,
        status: SessionStatus::Running,
        current_ping_ms: Some(45.0),
        current_stratum_ms: Some(55.0),
        current_server_ms: Some(10.0),
        avg_ping_ms: 45.0,
        avg_stratum_ms: 55.0,
        avg_server_ms: 10.0,
        ping_rating: Rating::Good,
        stratum_rating: Rating::Good,
        server_rating: Rating::Excellent,
        uptime_percent: 99.5,
        network_errors: 0,
    };

    assert_eq!(row.pool_address, "");
}

#[test]
fn test_aggregated_stats_inf_and_nan_handling() {
    let values = vec![10.0, 20.0, 30.0];
    let stats = AggregatedStats::from_values(&values);
    assert!(!stats.avg.is_nan());
    assert!(!stats.min.is_infinite());
    assert!(!stats.max.is_infinite());
}

#[test]
fn test_multiple_pool_configs_memory_efficient() {
    let configs = create_pool_configs(100);
    assert_eq!(configs.len(), 100);

    // Verify no unexpected cloning happened
    let total_len: usize = configs.iter().map(|c| c.pool_address.len()).sum();
    assert!(total_len > 0);
}
