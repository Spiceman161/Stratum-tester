/// Metrics collector for gathering ICMP and Stratum measurements
///
/// Based on PRD Section 3.2
use crate::metrics::{IcmpPinger, LatencyTracker};
use crate::models::{ConnectionConfig, LatencyMeasurement};
use crate::stratum::{StratumClient, v1::StratumV1Client};
use chrono::Utc;
use tokio::time::{interval, Duration};

/// Metrics collector that gathers measurements every second
pub struct MetricsCollector {
    icmp_pinger: Option<IcmpPinger>,
    stratum_client: Option<StratumV1Client>,
    icmp_tracker: LatencyTracker,
    stratum_tracker: LatencyTracker,
}

impl MetricsCollector {
    /// Create new metrics collector
    pub fn new() -> Self {
        Self {
            icmp_pinger: None,
            stratum_client: None,
            icmp_tracker: LatencyTracker::new(),
            stratum_tracker: LatencyTracker::new(),
        }
    }

    /// Initialize with connection config
    ///
    /// Sets up ICMP pinger and Stratum client
    pub fn init(&mut self, config: &ConnectionConfig) -> Result<(), String> {
        // Extract pool address without port
        let pool_address = config.pool_address.clone();

        // Create ICMP pinger
        match IcmpPinger::new(pool_address) {
            Ok(pinger) => self.icmp_pinger = Some(pinger),
            Err(e) => {
                tracing::warn!("ICMP pinger unavailable: {}", e);
                // Continue without ICMP - we can still measure Stratum latency
            }
        }

        // Create Stratum client
        self.stratum_client = Some(StratumV1Client::new(config.clone()));

        Ok(())
    }

    /// Collect a single measurement
    ///
    /// Measures both ICMP ping and Stratum latency
    pub async fn collect_measurement(&mut self) -> LatencyMeasurement {
        // Measure ICMP ping
        let icmp_ping_ms = if let Some(ref pinger) = self.icmp_pinger {
            match pinger.ping().await {
                Ok(rtt) => {
                    self.icmp_tracker.add_measurement(rtt);
                    Some(rtt)
                }
                Err(e) => {
                    tracing::warn!("ICMP ping failed: {}", e);
                    None
                }
            }
        } else {
            None
        };

        // Measure Stratum latency
        let stratum_latency_ms = if let Some(ref mut client) = self.stratum_client {
            match client.measure_latency().await {
                Ok(latency) => {
                    self.stratum_tracker.add_measurement(latency);
                    Some(latency)
                }
                Err(e) => {
                    tracing::warn!("Stratum latency measurement failed: {}", e);
                    None
                }
            }
        } else {
            None
        };

        // Check if connection is active
        let connection_active = self
            .stratum_client
            .as_ref()
            .map(|c| c.is_connected())
            .unwrap_or(false);

        LatencyMeasurement {
            timestamp: Utc::now(),
            icmp_ping_ms,
            stratum_latency_ms,
            connection_active,
        }
    }

    /// Get aggregated ICMP statistics
    pub fn icmp_stats(&self) -> (Option<f64>, Option<f64>, Option<f64>, Option<f64>) {
        (
            self.icmp_tracker.min(),
            self.icmp_tracker.avg(),
            self.icmp_tracker.max(),
            self.icmp_tracker.jitter(),
        )
    }

    /// Get aggregated Stratum statistics
    pub fn stratum_stats(&self) -> (Option<f64>, Option<f64>, Option<f64>, Option<f64>) {
        (
            self.stratum_tracker.min(),
            self.stratum_tracker.avg(),
            self.stratum_tracker.max(),
            self.stratum_tracker.jitter(),
        )
    }

    /// Start collecting measurements at 1-second intervals
    ///
    /// Returns a vector of measurements taken during the duration
    pub async fn collect_for_duration(&mut self, duration_secs: u64) -> Vec<LatencyMeasurement> {
        let mut measurements = Vec::new();
        let mut tick = interval(Duration::from_secs(1));

        for _ in 0..duration_secs {
            tick.tick().await;
            let measurement = self.collect_measurement().await;
            measurements.push(measurement);
        }

        measurements
    }
}

impl Default for MetricsCollector {
    fn default() -> Self {
        Self::new()
    }
}
