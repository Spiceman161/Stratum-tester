//! Multi-Pool Testing Data Models
//!
//! This module contains data structures for managing and comparing
//! multiple concurrent pool tests (PRD Section 3.8).

use crate::models::{Rating, SessionStatus, TestReport};
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

// ==========================================
// Multi-Pool Testing Models (Section 3.8)
// ==========================================

/// Comparative report for multiple pools
///
/// Generated after all tests complete, contains ranking and recommendations.
/// PRD Section 3.8 - F8.5
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComparativeReport {
    /// Test start/end date
    pub test_date: DateTime<Utc>,
    /// Total test duration
    pub duration: Duration,
    /// Number of pools tested
    pub pools_tested: usize,

    /// Individual reports for each pool
    pub pool_reports: Vec<TestReport>,

    /// Ranking (sorted by overall_score descending)
    pub ranking: Vec<PoolRanking>,

    /// Recommendations
    pub recommended_primary: Option<Uuid>,
    pub recommended_failover: Option<Uuid>,
    pub not_recommended: Vec<Uuid>,
}

impl ComparativeReport {
    /// Create a new comparative report from test reports
    ///
    /// # Arguments
    /// * `pool_reports` - Individual test reports for each pool
    /// * `test_date` - Start time of the tests
    /// * `duration` - Total duration of tests
    ///
    /// # Returns
    /// ComparativeReport with ranking and recommendations
    pub fn from_reports(
        pool_reports: Vec<TestReport>,
        test_date: DateTime<Utc>,
        duration: Duration,
    ) -> Self {
        let pools_tested = pool_reports.len();

        // Create ranking from reports
        let mut ranking: Vec<PoolRanking> =
            pool_reports.iter().map(PoolRanking::from_report).collect();

        // Sort by overall_score descending (best first)
        ranking.sort_by(|a, b| b.overall_score.cmp(&a.overall_score));

        // Assign rank numbers (1 = best)
        for (index, rank_entry) in ranking.iter_mut().enumerate() {
            rank_entry.rank = (index + 1) as u8;
        }

        // Generate recommendations
        let recommended_primary = ranking.first().map(|r| r.test_id);
        let recommended_failover = ranking.get(1).map(|r| r.test_id);

        // Not recommended: score < 60 or Poor rating
        let not_recommended: Vec<Uuid> = ranking
            .iter()
            .filter(|r| r.overall_score < 60)
            .map(|r| r.test_id)
            .collect();

        Self {
            test_date,
            duration,
            pools_tested,
            pool_reports,
            ranking,
            recommended_primary,
            recommended_failover,
            not_recommended,
        }
    }
}

/// Pool ranking entry in comparative report
///
/// PRD Section 3.8 - Comparative Report
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PoolRanking {
    /// Test session ID
    pub test_id: Uuid,
    /// Pool address (e.g., "eu.braiins.com:3333")
    pub pool_address: String,
    /// Rank (1 = best)
    pub rank: u8,
    /// Overall score (0-100)
    pub overall_score: u8,
    /// Network quality score (0-100)
    pub network_score: u8,
    /// Server performance score (0-100)
    pub server_score: u8,
    /// Connection stability score (0-100)
    pub stability_score: u8,
}

impl PoolRanking {
    /// Create ranking from TestReport
    ///
    /// Extracts scores from ratings and converts to 0-100 scale
    pub fn from_report(report: &TestReport) -> Self {
        Self {
            test_id: report.session_id,
            pool_address: report.pool_connection_string(),
            rank: 0, // Will be assigned during sorting
            overall_score: report.overall_score,
            network_score: report.network_rating.to_score(),
            server_score: report
                .server_assessment
                .as_ref()
                .map(|s| s.server_processing_rating.to_score())
                .unwrap_or(0),
            stability_score: report.stability_rating.to_score(),
        }
    }
}

/// Real-time comparison data for UI table
///
/// PRD Section 3.8 - F8.4 (Сводная таблица сравнения)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComparisonTableRow {
    /// Test session ID
    pub test_id: Uuid,
    /// Pool address
    pub pool_address: String,
    /// Pool port
    pub port: u16,
    /// Current session status
    pub status: SessionStatus,

    /// Live metrics (current/latest measurement)
    pub current_ping_ms: Option<f64>,
    pub current_stratum_ms: Option<f64>,
    pub current_server_ms: Option<f64>,

    /// Aggregated metrics (averages)
    pub avg_ping_ms: f64,
    pub avg_stratum_ms: f64,
    pub avg_server_ms: f64,

    /// Ratings (color-coded)
    pub ping_rating: Rating,
    pub stratum_rating: Rating,
    pub server_rating: Rating,

    /// Connection stats
    pub uptime_percent: f64,
    pub network_errors: u32,
}

/// Test limits and resource usage
///
/// PRD Section 3.8 - get_test_limits() command
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestLimits {
    /// Number of currently active tests
    pub current_tests: usize,
    /// Maximum allowed concurrent tests
    pub max_tests: usize, // Default: 10
    /// Current memory usage (MB)
    pub memory_used_mb: usize,
    /// Memory limit (MB)
    pub memory_limit_mb: usize, // Default: 512
}

impl Default for TestLimits {
    fn default() -> Self {
        Self {
            current_tests: 0,
            max_tests: 10,
            memory_used_mb: 0,
            memory_limit_mb: 512,
        }
    }
}

impl TestLimits {
    /// Check if can add more tests
    #[allow(dead_code)]
    pub fn can_add_test(&self) -> bool {
        self.current_tests < self.max_tests
    }

    /// Check if approaching memory limit (> 90%)
    #[allow(dead_code)]
    pub fn is_memory_warning(&self) -> bool {
        self.memory_used_mb > (self.memory_limit_mb * 9 / 10)
    }
}

// ==========================================
// Memory Management (Section 3.8 - F8.8)
// ==========================================

/// Downsampling policy for memory management
///
/// PRD Section 3.8 - F8.8 (Memory management для длительных тестов)
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub enum DownsamplePolicy {
    /// Adaptive downsampling based on test duration:
    /// - 0-1h: 1 sec intervals
    /// - 1-6h: 10 sec intervals
    /// - 6-24h: 60 sec intervals
    #[default]
    Adaptive,

    /// Ring buffer: fixed max points, oldest dropped
    RingBuffer { max_points: usize },
}

/// Aggregated measurement (for downsampled data)
///
/// Used when measurements are aggregated from multiple samples
/// PRD Section 3.8 - Memory Manager
#[allow(dead_code)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AggregatedMeasurement {
    /// Timestamp of aggregation period start
    pub timestamp: DateTime<Utc>,
    /// Period length in seconds (1, 10, or 60)
    pub period_seconds: u32,

    /// Aggregated ICMP ping stats
    pub icmp_ping: AggregatedStats,
    /// Aggregated Stratum latency stats
    pub stratum_latency: AggregatedStats,
    /// Aggregated server processing time stats
    pub server_processing: AggregatedStats,

    /// Packet loss percentage in this period
    pub packet_loss_percent: f64,
    /// Number of disconnects in this period
    pub disconnects_in_period: u32,
}

/// Aggregated statistics (min/avg/max/samples)
///
/// PRD Section 3.8 - Memory Manager
#[allow(dead_code)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AggregatedStats {
    /// Minimum value in period
    pub min: f64,
    /// Average value in period
    pub avg: f64,
    /// Maximum value in period
    pub max: f64,
    /// Number of samples aggregated
    pub sample_count: u32,
}

impl AggregatedStats {
    /// Create stats from a single value
    #[allow(dead_code)]
    pub fn from_single(value: f64) -> Self {
        Self {
            min: value,
            avg: value,
            max: value,
            sample_count: 1,
        }
    }

    /// Create stats from multiple values
    #[allow(dead_code)]
    pub fn from_values(values: &[f64]) -> Self {
        if values.is_empty() {
            return Self {
                min: 0.0,
                avg: 0.0,
                max: 0.0,
                sample_count: 0,
            };
        }

        let min = values.iter().copied().fold(f64::INFINITY, f64::min);
        let max = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let sum: f64 = values.iter().sum();
        let avg = sum / values.len() as f64;

        Self {
            min,
            avg,
            max,
            sample_count: values.len() as u32,
        }
    }

    /// Merge two aggregated stats (for combining periods)
    #[allow(dead_code)]
    pub fn merge(&self, other: &Self) -> Self {
        if self.sample_count == 0 {
            return other.clone();
        }
        if other.sample_count == 0 {
            return self.clone();
        }

        let total_samples = self.sample_count + other.sample_count;
        let weighted_avg = (self.avg * self.sample_count as f64
            + other.avg * other.sample_count as f64)
            / total_samples as f64;

        Self {
            min: self.min.min(other.min),
            avg: weighted_avg,
            max: self.max.max(other.max),
            sample_count: total_samples,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_aggregated_stats_from_single() {
        let stats = AggregatedStats::from_single(50.0);
        assert_eq!(stats.min, 50.0);
        assert_eq!(stats.avg, 50.0);
        assert_eq!(stats.max, 50.0);
        assert_eq!(stats.sample_count, 1);
    }

    #[test]
    fn test_aggregated_stats_from_values() {
        let values = vec![10.0, 20.0, 30.0, 40.0, 50.0];
        let stats = AggregatedStats::from_values(&values);
        assert_eq!(stats.min, 10.0);
        assert_eq!(stats.avg, 30.0);
        assert_eq!(stats.max, 50.0);
        assert_eq!(stats.sample_count, 5);
    }

    #[test]
    fn test_aggregated_stats_merge() {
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
        assert_eq!(merged.min, 10.0);
        assert_eq!(merged.max, 35.0);
        assert_eq!(merged.sample_count, 5);
        // Weighted average: (20*3 + 25*2) / 5 = 110/5 = 22.0
        assert_eq!(merged.avg, 22.0);
    }

    #[test]
    fn test_test_limits_default() {
        let limits = TestLimits::default();
        assert_eq!(limits.current_tests, 0);
        assert_eq!(limits.max_tests, 10);
        assert_eq!(limits.memory_limit_mb, 512);
    }

    #[test]
    fn test_test_limits_can_add_test() {
        let mut limits = TestLimits::default();
        assert!(limits.can_add_test());

        limits.current_tests = 10;
        assert!(!limits.can_add_test());
    }

    #[test]
    fn test_test_limits_memory_warning() {
        let limits = TestLimits {
            memory_used_mb: 400, // 78% of 512
            ..Default::default()
        };
        assert!(!limits.is_memory_warning());

        let limits = TestLimits {
            memory_used_mb: 500, // 97% of 512
            ..Default::default()
        };
        assert!(limits.is_memory_warning());
    }

    #[test]
    fn test_downsample_policy_default() {
        let policy = DownsamplePolicy::default();
        matches!(policy, DownsamplePolicy::Adaptive);
    }
}
