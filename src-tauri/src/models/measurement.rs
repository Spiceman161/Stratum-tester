/// Latency measurements taken every second
///
/// Based on PRD Section 3.2 and 5.1
use super::*;

/// Individual latency measurement (taken every 1 second)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LatencyMeasurement {
    /// Timestamp of measurement
    pub timestamp: DateTime<Utc>,

    /// ICMP ping round-trip time in milliseconds
    /// None if ICMP is blocked or ping failed
    pub icmp_ping_ms: Option<f64>,

    /// Stratum protocol response time in milliseconds
    /// None if no response or not connected
    pub stratum_latency_ms: Option<f64>,

    /// Whether connection is currently active
    pub connection_active: bool,
}

impl LatencyMeasurement {
    /// Create a new measurement
    #[allow(dead_code)]
    pub fn new(
        icmp_ping_ms: Option<f64>,
        stratum_latency_ms: Option<f64>,
        connection_active: bool,
    ) -> Self {
        Self {
            timestamp: Utc::now(),
            icmp_ping_ms,
            stratum_latency_ms,
            connection_active,
        }
    }

    /// Calculate server processing time (Stratum RTT - Network RTT)
    /// Returns None if either measurement is unavailable
    #[allow(dead_code)]
    pub fn server_processing_time(&self) -> Option<f64> {
        match (self.stratum_latency_ms, self.icmp_ping_ms) {
            (Some(stratum), Some(icmp)) => Some((stratum - icmp).max(0.0)),
            _ => None,
        }
    }
}
