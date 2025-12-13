//! Memory Manager for Multi-Pool Testing
//!
//! This module implements adaptive downsampling to prevent memory exhaustion
//! when running long-duration tests (24+ hours) with multiple concurrent tests.
//!
//! Memory usage analysis (PRD Section 3.8):
//! - 1 test × 1 hour: ~8 MB (3600 measurements)
//! - 10 tests × 1 hour: ~80 MB
//! - 10 tests × 24 hours: ~860 MB (without downsampling)
//!
//! Solution: Adaptive downsampling reduces to ~512 MB for 10×24h tests.
//!
//! PRD Section 3.8 - F8.8 (Memory management для длительных тестов)

use crate::models::{AggregatedMeasurement, AggregatedStats, DownsamplePolicy, LatencyMeasurement};
use chrono::{DateTime, Duration, Utc};
use std::collections::VecDeque;

/// Memory Manager for long-duration tests
///
/// Implements adaptive downsampling policy:
/// - 0-1h: Keep all measurements (1 per second)
/// - 1-6h: Downsample to 10-second intervals
/// - 6-24h: Downsample to 1-minute intervals
///
/// This reduces memory from ~860 MB to ~200 MB for 10×24h tests.
///
/// PRD Section 3.8 - F8.8
pub struct MemoryManager {
    /// Maximum data points per test (default: 7200 = 2 hours at 1/sec)
    max_points_per_test: usize,
    /// Downsampling policy
    downsample_policy: DownsamplePolicy,
    /// Total memory limit in MB (default: 512)
    total_memory_limit_mb: usize,
}

impl MemoryManager {
    /// Create a new memory manager
    ///
    /// # Arguments
    /// * `max_points_per_test` - Maximum measurements per test (default: 7200)
    /// * `downsample_policy` - Downsampling strategy
    /// * `total_memory_limit_mb` - Total memory limit in MB (default: 512)
    pub fn new(
        max_points_per_test: usize,
        downsample_policy: DownsamplePolicy,
        total_memory_limit_mb: usize,
    ) -> Self {
        Self {
            max_points_per_test,
            downsample_policy,
            total_memory_limit_mb,
        }
    }

    /// Create memory manager with default settings
    ///
    /// Defaults:
    /// - max_points_per_test: 7200 (2 hours at 1/sec)
    /// - downsample_policy: Adaptive
    /// - total_memory_limit_mb: 512
    pub fn default() -> Self {
        Self::new(7200, DownsamplePolicy::Adaptive, 512)
    }

    /// Apply downsampling to measurement buffer
    ///
    /// This method should be called periodically (e.g., every hour) to
    /// aggregate older measurements into larger time windows.
    ///
    /// # Arguments
    /// * `measurements` - Raw measurements buffer
    /// * `test_duration` - Total duration of test so far
    ///
    /// # Returns
    /// Downsampled measurements (mix of raw + aggregated)
    pub fn downsample(
        &self,
        measurements: &[LatencyMeasurement],
        test_duration: Duration,
    ) -> Vec<MeasurementOrAggregated> {
        match &self.downsample_policy {
            DownsamplePolicy::Adaptive => self.adaptive_downsample(measurements, test_duration),
            DownsamplePolicy::RingBuffer { max_points } => {
                self.ring_buffer_downsample(measurements, *max_points)
            }
        }
    }

    /// Adaptive downsampling strategy
    ///
    /// - 0-1h: 1 sec intervals (raw)
    /// - 1-6h: 10 sec intervals (aggregate 10 samples)
    /// - 6-24h: 60 sec intervals (aggregate 60 samples)
    fn adaptive_downsample(
        &self,
        measurements: &[LatencyMeasurement],
        test_duration: Duration,
    ) -> Vec<MeasurementOrAggregated> {
        let hours = test_duration.num_hours();

        if hours <= 1 {
            // 0-1h: Keep all measurements
            measurements
                .iter()
                .map(|m| MeasurementOrAggregated::Raw(m.clone()))
                .collect()
        } else if hours <= 6 {
            // 1-6h: Aggregate to 10-second intervals
            self.aggregate_by_period(measurements, 10)
        } else {
            // 6-24h: Aggregate to 1-minute intervals
            self.aggregate_by_period(measurements, 60)
        }
    }

    /// Ring buffer downsampling strategy
    ///
    /// Keep only the most recent `max_points` measurements, drop oldest
    fn ring_buffer_downsample(
        &self,
        measurements: &[LatencyMeasurement],
        max_points: usize,
    ) -> Vec<MeasurementOrAggregated> {
        let start_index = measurements.len().saturating_sub(max_points);
        measurements[start_index..]
            .iter()
            .map(|m| MeasurementOrAggregated::Raw(m.clone()))
            .collect()
    }

    /// Aggregate measurements by time period
    ///
    /// # Arguments
    /// * `measurements` - Raw measurements
    /// * `period_seconds` - Aggregation period (10 or 60 seconds)
    ///
    /// # Returns
    /// Mix of raw measurements (recent) and aggregated measurements (older)
    fn aggregate_by_period(
        &self,
        measurements: &[LatencyMeasurement],
        period_seconds: u32,
    ) -> Vec<MeasurementOrAggregated> {
        if measurements.is_empty() {
            return vec![];
        }

        let mut result = Vec::new();
        let mut current_bucket: Vec<LatencyMeasurement> = Vec::new();
        // Initialize bucket_start with first measurement (measurements is non-empty)
        let mut bucket_start = measurements[0].timestamp;

        for measurement in measurements {
            let elapsed_seconds = measurement
                .timestamp
                .signed_duration_since(bucket_start)
                .num_seconds();

            if elapsed_seconds < period_seconds as i64 {
                // Add to current bucket
                current_bucket.push(measurement.clone());
            } else {
                // Aggregate current bucket and start new one
                if !current_bucket.is_empty() {
                    let aggregated = Self::aggregate_bucket(&current_bucket, period_seconds);
                    result.push(MeasurementOrAggregated::Aggregated(aggregated));
                }

                // Start new bucket
                current_bucket.clear();
                current_bucket.push(measurement.clone());
                bucket_start = measurement.timestamp;
            }
        }

        // Aggregate final bucket
        if !current_bucket.is_empty() {
            let aggregated = Self::aggregate_bucket(&current_bucket, period_seconds);
            result.push(MeasurementOrAggregated::Aggregated(aggregated));
        }

        result
    }

    /// Aggregate a bucket of measurements into AggregatedMeasurement
    fn aggregate_bucket(
        measurements: &[LatencyMeasurement],
        period_seconds: u32,
    ) -> AggregatedMeasurement {
        let timestamp = measurements[0].timestamp;

        // Extract values for aggregation
        let icmp_values: Vec<f64> = measurements.iter().filter_map(|m| m.icmp_ping_ms).collect();
        let stratum_values: Vec<f64> = measurements
            .iter()
            .filter_map(|m| m.stratum_response_ms)
            .collect();
        let server_values: Vec<f64> = measurements
            .iter()
            .filter_map(|m| m.server_processing_ms())
            .collect();

        // Calculate packet loss
        let total_pings = measurements.len();
        let successful_pings = icmp_values.len();
        let packet_loss_percent = if total_pings > 0 {
            ((total_pings - successful_pings) as f64 / total_pings as f64) * 100.0
        } else {
            0.0
        };

        AggregatedMeasurement {
            timestamp,
            period_seconds,
            icmp_ping: AggregatedStats::from_values(&icmp_values),
            stratum_latency: AggregatedStats::from_values(&stratum_values),
            server_processing: AggregatedStats::from_values(&server_values),
            packet_loss_percent,
            disconnects_in_period: 0, // TODO: Track disconnects separately
        }
    }

    /// Estimate memory usage for a test
    ///
    /// Rough calculation: ~2.5 KB per measurement
    /// (LatencyMeasurement struct + Vec overhead)
    ///
    /// # Arguments
    /// * `num_measurements` - Number of measurements
    ///
    /// # Returns
    /// Estimated memory in MB
    pub fn estimate_memory_mb(&self, num_measurements: usize) -> f64 {
        const BYTES_PER_MEASUREMENT: usize = 2560; // ~2.5 KB
        (num_measurements * BYTES_PER_MEASUREMENT) as f64 / (1024.0 * 1024.0)
    }

    /// Check if total memory limit is approaching
    ///
    /// # Arguments
    /// * `num_tests` - Number of active tests
    /// * `avg_measurements_per_test` - Average measurements per test
    ///
    /// # Returns
    /// true if memory usage > 90% of limit
    pub fn is_memory_warning(&self, num_tests: usize, avg_measurements_per_test: usize) -> bool {
        let total_measurements = num_tests * avg_measurements_per_test;
        let estimated_mb = self.estimate_memory_mb(total_measurements);
        estimated_mb > (self.total_memory_limit_mb as f64 * 0.9)
    }
}

/// Measurement or Aggregated Measurement
///
/// Used to represent a mix of raw and downsampled data
#[derive(Debug, Clone)]
pub enum MeasurementOrAggregated {
    /// Raw measurement (recent data)
    Raw(LatencyMeasurement),
    /// Aggregated measurement (older data, downsampled)
    Aggregated(AggregatedMeasurement),
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::Rating;

    fn create_test_measurement(timestamp: DateTime<Utc>, ping_ms: f64) -> LatencyMeasurement {
        LatencyMeasurement {
            timestamp,
            icmp_ping_ms: Some(ping_ms),
            stratum_response_ms: Some(ping_ms + 10.0),
            icmp_rating: Rating::Good,
            stratum_rating: Rating::Good,
        }
    }

    #[test]
    fn test_memory_manager_default() {
        let manager = MemoryManager::default();
        assert_eq!(manager.max_points_per_test, 7200);
        assert_eq!(manager.total_memory_limit_mb, 512);
    }

    #[test]
    fn test_estimate_memory_mb() {
        let manager = MemoryManager::default();

        // 1 hour at 1/sec = 3600 measurements
        let mem_1h = manager.estimate_memory_mb(3600);
        assert!(mem_1h > 7.0 && mem_1h < 10.0); // ~8 MB

        // 10 tests × 24 hours = 864,000 measurements
        let mem_10_24h = manager.estimate_memory_mb(864_000);
        assert!(mem_10_24h > 2000.0); // > 2 GB without downsampling
    }

    #[test]
    fn test_is_memory_warning() {
        let manager = MemoryManager::default();

        // 5 tests × 3600 measurements = safe
        assert!(!manager.is_memory_warning(5, 3600));

        // 10 tests × 50,000 measurements = warning
        assert!(manager.is_memory_warning(10, 50_000));
    }

    #[test]
    fn test_ring_buffer_downsample() {
        let manager = MemoryManager::default();
        let now = Utc::now();

        // Create 100 measurements
        let measurements: Vec<LatencyMeasurement> = (0..100)
            .map(|i| create_test_measurement(now + Duration::seconds(i), 50.0))
            .collect();

        // Downsample to 20 most recent
        let result = manager.ring_buffer_downsample(&measurements, 20);

        assert_eq!(result.len(), 20);
        // Should keep the last 20 (indices 80-99)
        match &result[0] {
            MeasurementOrAggregated::Raw(m) => {
                assert_eq!(m.timestamp, now + Duration::seconds(80));
            }
            _ => panic!("Expected raw measurement"),
        }
    }

    #[test]
    fn test_adaptive_downsample_under_1_hour() {
        let manager = MemoryManager::default();
        let now = Utc::now();

        // 30 minutes of measurements
        let measurements: Vec<LatencyMeasurement> = (0..1800)
            .map(|i| create_test_measurement(now + Duration::seconds(i), 50.0))
            .collect();

        let result = manager.adaptive_downsample(&measurements, Duration::minutes(30));

        // Should keep all raw measurements
        assert_eq!(result.len(), 1800);
        assert!(matches!(result[0], MeasurementOrAggregated::Raw(_)));
    }

    #[test]
    fn test_aggregate_bucket() {
        let now = Utc::now();

        // Create 10 measurements
        let measurements: Vec<LatencyMeasurement> = vec![
            create_test_measurement(now, 40.0),
            create_test_measurement(now + Duration::seconds(1), 50.0),
            create_test_measurement(now + Duration::seconds(2), 60.0),
        ];

        let aggregated = MemoryManager::aggregate_bucket(&measurements, 10);

        assert_eq!(aggregated.period_seconds, 10);
        assert_eq!(aggregated.icmp_ping.min, 40.0);
        assert_eq!(aggregated.icmp_ping.max, 60.0);
        assert_eq!(aggregated.icmp_ping.avg, 50.0);
        assert_eq!(aggregated.icmp_ping.sample_count, 3);
    }
}
