/// Test report generation and export
///
/// Based on PRD Section 3.5 and 5.1
use super::*;

/// Graph data point for visualization
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GraphDataPoint {
    pub time_offset_sec: u64,
    pub icmp_ms: Option<f64>,
    pub stratum_ms: Option<f64>,
}

/// Complete test report
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TestReport {
    /// Session identifier
    pub session_id: Uuid,

    /// Test configuration
    pub config: ConnectionConfig,

    /// Test start time
    pub start_time: DateTime<Utc>,

    /// Test end time
    pub end_time: DateTime<Utc>,

    // ICMP latency statistics
    pub icmp_min_ms: f64,
    pub icmp_avg_ms: f64,
    pub icmp_max_ms: f64,

    // Stratum latency statistics
    pub stratum_min_ms: f64,
    pub stratum_avg_ms: f64,
    pub stratum_max_ms: f64,

    // Additional metrics
    pub jitter_ms: f64,
    pub packet_loss_percent: f64,
    pub uptime_percent: f64,
    pub total_jobs_received: u32,
    pub jobs_per_minute: f64,

    // Disconnection analysis (PRD Section 3.6)
    pub disconnect_stats: DisconnectStats,

    // Disconnection log with timestamps (PRD Section 3.5 - F5.5)
    pub disconnect_log: Vec<DisconnectEvent>,

    // Server assessment (PRD Section 3.7)
    pub server_assessment: Option<ServerAssessment>,

    // Ratings
    pub network_rating: Rating,
    pub stability_rating: Rating,
    pub overall_rating: Rating,
    pub overall_score: u8,

    // Latency history for graph functionality (PRD F5.4)
    pub latency_history: Vec<GraphDataPoint>,
}

impl TestReport {
    /// Format duration nicely
    pub fn formatted_duration(&self) -> String {
        let duration = self.end_time - self.start_time;
        let hours = duration.num_hours();
        let minutes = duration.num_minutes() % 60;
        let seconds = duration.num_seconds() % 60;

        if hours > 0 {
            format!("{}h {}m {}s", hours, minutes, seconds)
        } else if minutes > 0 {
            format!("{}m {}s", minutes, seconds)
        } else {
            format!("{}s", seconds)
        }
    }

    /// Get pool connection string
    pub fn pool_connection_string(&self) -> String {
        format!(
            "stratum+tcp://{}:{}",
            self.config.pool_address, self.config.port
        )
    }
}

/// Export format for reports
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum ExportFormat {
    /// PNG image export
    Png,
    /// PDF document export
    Pdf,
    /// HTML document export
    Html,
}
