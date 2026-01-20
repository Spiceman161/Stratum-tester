/// Test session state and management
///
/// Based on PRD Section 5.1
use super::*;

/// Test session state
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TestSession {
    /// Unique session identifier
    pub id: Uuid,

    /// Configuration for this test
    pub config: ConnectionConfig,

    /// Session start time
    pub start_time: DateTime<Utc>,

    /// Session end time (None if still running)
    pub end_time: Option<DateTime<Utc>>,

    /// Current session status
    pub status: SessionStatus,

    /// All latency measurements
    #[serde(skip)]
    pub measurements: Vec<LatencyMeasurement>,

    /// All connection events
    #[serde(skip)]
    pub events: Vec<ConnectionEvent>,

    /// Last job ID received
    pub last_job_id: Option<String>,

    /// Time of last mining.notify
    pub last_job_time: Option<DateTime<Utc>>,

    /// Number of jobs received
    pub jobs_received: u32,

    /// Detected protocol capabilities (updated during session)
    #[serde(skip)]
    pub capabilities: ProtocolCapabilities,

    /// Detected server software
    pub server_software: Option<String>,
}

impl TestSession {
    /// Create new test session
    pub fn new(config: ConnectionConfig) -> Self {
        // Initialize capabilities based on protocol version
        let capabilities = match config.protocol {
            ProtocolVersion::StratumV1 => {
                ProtocolCapabilities::V1(StratumV1Capabilities::default())
            }
            ProtocolVersion::StratumV2 => {
                ProtocolCapabilities::V2(StratumV2Capabilities::default())
            }
        };

        Self {
            id: Uuid::new_v4(),
            config,
            start_time: Utc::now(),
            end_time: None,
            status: SessionStatus::Pending,
            measurements: Vec::new(),
            events: Vec::new(),
            last_job_id: None,
            last_job_time: None,
            jobs_received: 0,
            capabilities,
            server_software: None,
        }
    }

    /// Stop the session
    pub fn stop(&mut self) {
        self.end_time = Some(Utc::now());
        self.status = SessionStatus::Stopped;
    }

    /// Mark session as completed
    #[allow(dead_code)]
    pub fn complete(&mut self) {
        self.end_time = Some(Utc::now());
        self.status = SessionStatus::Completed;
    }

    /// Mark session as failed
    #[allow(dead_code)]
    pub fn fail(&mut self, reason: String) {
        self.end_time = Some(Utc::now());
        self.status = SessionStatus::Failed(reason);
    }

    /// Add a measurement
    #[allow(dead_code)]
    pub fn add_measurement(&mut self, measurement: LatencyMeasurement) {
        self.measurements.push(measurement);
    }

    /// Add an event
    #[allow(dead_code)]
    pub fn add_event(&mut self, event: ConnectionEvent) {
        self.events.push(event);
    }

    /// Record a job received
    #[allow(dead_code)]
    pub fn record_job(&mut self, job_id: String) {
        self.last_job_id = Some(job_id);
        self.last_job_time = Some(Utc::now());
        self.jobs_received += 1;
    }

    /// Observe a Stratum message to update capabilities
    #[allow(dead_code)]
    pub fn observe_stratum_message(&mut self, method: &str) {
        if let ProtocolCapabilities::V1(ref mut caps) = self.capabilities {
            caps.observe_message(method);
        }
    }

    /// Set detected server software
    #[allow(dead_code)]
    pub fn set_server_software(&mut self, software: String) {
        self.server_software = Some(software);
    }

    /// Get current metrics for dashboard display
    pub fn get_current_metrics(&self) -> CurrentMetrics {
        let latest_measurement = self.measurements.last();

        let (icmp_current, stratum_current, connection_active) = latest_measurement
            .map(|m| (m.icmp_ping_ms, m.stratum_latency_ms, m.connection_active))
            .unwrap_or((None, None, false));

        let elapsed = Utc::now() - self.start_time;
        let remaining = if let SessionStatus::Running = self.status {
            let total = Duration::seconds(self.config.test_duration_secs as i64);
            Some((total - elapsed).num_seconds().max(0) as u64)
        } else {
            None
        };

        // Calculate real-time uptime and jitter (PRD Section 3.4 - F4.6)
        // Only calculate if we have enough measurements to make it meaningful
        let uptime_percent = if self.measurements.len() >= 2 {
            Some(self.calculate_uptime())
        } else {
            None
        };

        let jitter_ms = if self.measurements.len() >= 2 {
            Some(self.calculate_jitter())
        } else {
            None
        };

        // Get last disconnect type from events (PRD Section 3.6)
        let last_disconnect_type = self.events.iter().rev().find_map(|e| {
            if let EventType::Disconnected { classification } = &e.event_type {
                Some(classification.clone())
            } else {
                None
            }
        });

        CurrentMetrics {
            session_id: self.id.to_string(),
            status: self.status.clone(),
            elapsed_secs: elapsed.num_seconds() as u64,
            remaining_secs: remaining,
            icmp_current_ms: icmp_current,
            stratum_current_ms: stratum_current,
            connection_active,
            jobs_received: self.jobs_received,
            total_disconnects: self.count_disconnects(),
            uptime_percent,
            jitter_ms,
            // Reconnection status - will be populated by test runner when implemented
            reconnecting: !connection_active && self.status == SessionStatus::Running,
            reconnect_attempt: None,        // Will be updated by test runner
            reconnect_countdown_secs: None, // Will be updated by test runner
            last_disconnect_type,
        }
    }

    /// Count total disconnections
    fn count_disconnects(&self) -> u32 {
        self.events
            .iter()
            .filter(|e| matches!(e.event_type, EventType::Disconnected { .. }))
            .count() as u32
    }

    /// Generate full test report
    pub fn generate_report(&self) -> ModelResult<TestReport> {
        if self.measurements.is_empty() {
            return Err(ModelError::InsufficientData);
        }

        // Calculate latency statistics
        let icmp_stats = self.calculate_icmp_stats();
        let stratum_stats = self.calculate_stratum_stats();
        let jitter = self.calculate_jitter();
        let packet_loss = self.calculate_packet_loss();
        let uptime = self.calculate_uptime();

        let duration_mins =
            (self.end_time.unwrap_or_else(Utc::now) - self.start_time).num_seconds() as f64 / 60.0;
        let jobs_per_minute = if duration_mins > 0.0 {
            self.jobs_received as f64 / duration_mins
        } else {
            0.0
        };

        // Analyze disconnections
        let disconnect_stats = self.analyze_disconnects();

        // Build disconnection log (PRD Section 3.5 - F5.5)
        let disconnect_log = self.build_disconnect_log();

        // Generate server assessment (PRD Section 3.7)
        let server_assessment = self.generate_server_assessment();

        // Calculate ratings
        let network_rating = Rating::from_latency(icmp_stats.avg);
        let stability_rating = Rating::from_uptime(uptime);

        // Overall score (weighted average, including server rating if available)
        let overall_score = self.calculate_overall_score(
            &network_rating,
            &stability_rating,
            packet_loss,
            jitter,
            server_assessment.as_ref(),
        );

        // Generate graph data
        let latency_history: Vec<GraphDataPoint> = self
            .measurements
            .iter()
            .map(|m| {
                let duration = m.timestamp - self.start_time;
                let offset = duration.num_seconds().max(0) as u64;
                GraphDataPoint {
                    time_offset_sec: offset,
                    icmp_ms: m.icmp_ping_ms,
                    stratum_ms: m.stratum_latency_ms,
                }
            })
            .collect();

        Ok(TestReport {
            session_id: self.id,
            config: self.config.clone(),
            start_time: self.start_time,
            end_time: self.end_time.unwrap_or_else(Utc::now),
            icmp_min_ms: icmp_stats.min,
            icmp_avg_ms: icmp_stats.avg,
            icmp_max_ms: icmp_stats.max,
            stratum_min_ms: stratum_stats.min,
            stratum_avg_ms: stratum_stats.avg,
            stratum_max_ms: stratum_stats.max,
            jitter_ms: jitter,
            packet_loss_percent: packet_loss,
            uptime_percent: uptime,
            total_jobs_received: self.jobs_received,
            jobs_per_minute,
            disconnect_stats,
            disconnect_log,
            server_assessment,
            network_rating,
            stability_rating,
            overall_rating: Rating::from_score(overall_score),
            overall_score,
            latency_history,
        })
    }

    /// Build disconnection log for report (PRD Section 3.5 - F5.5, Iteration 5)
    fn build_disconnect_log(&self) -> Vec<DisconnectEvent> {
        let mut disconnect_log = Vec::new();

        for (index, event) in self.events.iter().enumerate() {
            if let EventType::Disconnected { classification } = &event.event_type {
                // Calculate time since last job
                let time_since_last_job_sec = if let Some(last_job_time) = self.last_job_time {
                    (event.timestamp - last_job_time).num_seconds() as u64
                } else {
                    0
                };

                // Calculate duration offline by finding next Connected event (NOT Reconnecting)
                // Reconnecting is added immediately after disconnect, we need actual Connected
                let duration_offline_ms = self
                    .events
                    .iter()
                    .skip(index + 1)
                    .find(|e| matches!(e.event_type, EventType::Connected))
                    .map(|reconnect_event| {
                        (reconnect_event.timestamp - event.timestamp).num_milliseconds() as u64
                    })
                    .unwrap_or(0); // If no reconnect found, use 0 (still disconnected)

                disconnect_log.push(DisconnectEvent::new(
                    event.timestamp,
                    classification.clone(),
                    duration_offline_ms,
                    time_since_last_job_sec,
                ));
            }
        }

        disconnect_log
    }

    fn calculate_icmp_stats(&self) -> LatencyStats {
        let values: Vec<f64> = self
            .measurements
            .iter()
            .filter_map(|m| m.icmp_ping_ms)
            .collect();

        calculate_stats(&values)
    }

    fn calculate_stratum_stats(&self) -> LatencyStats {
        let values: Vec<f64> = self
            .measurements
            .iter()
            .filter_map(|m| m.stratum_latency_ms)
            .collect();

        calculate_stats(&values)
    }

    fn calculate_jitter(&self) -> f64 {
        let values: Vec<f64> = self
            .measurements
            .iter()
            .filter_map(|m| m.icmp_ping_ms)
            .collect();

        if values.len() < 2 {
            return 0.0;
        }

        let mean = values.iter().sum::<f64>() / values.len() as f64;
        let variance = values.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / values.len() as f64;
        variance.sqrt()
    }

    fn calculate_packet_loss(&self) -> f64 {
        let total = self.measurements.len();
        if total == 0 {
            return 0.0;
        }

        let lost = self
            .measurements
            .iter()
            .filter(|m| m.icmp_ping_ms.is_none())
            .count();

        (lost as f64 / total as f64) * 100.0
    }

    /// Calculate uptime percentage based on connection events
    ///
    /// Uses disconnect/connect events to accurately measure downtime,
    /// rather than counting measurements which can be misleading.
    ///
    /// # Returns
    /// Percentage of time the connection was active (0.0-100.0)
    fn calculate_uptime(&self) -> f64 {
        let total_duration =
            (self.end_time.unwrap_or_else(Utc::now) - self.start_time).num_seconds() as f64;

        if total_duration == 0.0 {
            return 100.0;
        }

        // If no events recorded, fall back to measurement-based calculation
        if self.events.is_empty() {
            let connected_measurements = self
                .measurements
                .iter()
                .filter(|m| m.connection_active)
                .count() as f64;

            let total_measurements = self.measurements.len() as f64;

            if total_measurements == 0.0 {
                return 0.0;
            }

            return (connected_measurements / total_measurements) * 100.0;
        }

        // Calculate downtime from disconnect events
        let mut total_downtime = 0.0;
        let mut disconnect_time: Option<DateTime<Utc>> = None;

        for event in &self.events {
            match &event.event_type {
                EventType::Disconnected { .. } => {
                    // Mark start of downtime
                    disconnect_time = Some(event.timestamp);
                }
                EventType::Connected if disconnect_time.is_some() => {
                    // End of downtime - calculate duration
                    if let Some(disc_time) = disconnect_time {
                        let downtime = (event.timestamp - disc_time).num_seconds() as f64;
                        total_downtime += downtime;
                        disconnect_time = None;
                    }
                }
                _ => {}
            }
        }

        // If still disconnected at end of test, count remaining time as downtime
        if let Some(disc_time) = disconnect_time {
            let end_time = self.end_time.unwrap_or_else(Utc::now);
            let downtime = (end_time - disc_time).num_seconds() as f64;
            total_downtime += downtime;
        }

        // Validate that downtime doesn't exceed total duration
        if total_downtime > total_duration {
            tracing::warn!(
                "Downtime ({:.1}s) exceeds total duration ({:.1}s), capping to 0% uptime",
                total_downtime,
                total_duration
            );
            return 0.0;
        }

        let uptime_duration = total_duration - total_downtime;
        let uptime_percent = (uptime_duration / total_duration) * 100.0;

        // Clamp to [0, 100] range
        uptime_percent.clamp(0.0, 100.0)
    }

    fn analyze_disconnects(&self) -> DisconnectStats {
        let mut stats = DisconnectStats::default();

        for event in &self.events {
            if let EventType::Disconnected { classification } = &event.event_type {
                stats.total += 1;
                match classification {
                    DisconnectType::NetworkError { .. } => stats.network_errors += 1,
                    DisconnectType::PoolIdleTimeout { .. } => stats.pool_idle_timeouts += 1,
                    DisconnectType::PoolRequested { .. } => stats.pool_requested += 1,
                    DisconnectType::Unknown => stats.network_errors += 1,
                }
            }
        }

        stats
    }

    /// Generate server assessment from measurements
    ///
    /// Based on PRD Section 3.7
    fn generate_server_assessment(&self) -> Option<ServerAssessment> {
        // Extract ICMP and Stratum measurements
        let icmp_values: Vec<f64> = self
            .measurements
            .iter()
            .filter_map(|m| m.icmp_ping_ms)
            .collect();

        let stratum_values: Vec<f64> = self
            .measurements
            .iter()
            .filter_map(|m| m.stratum_latency_ms)
            .collect();

        // Need both ICMP and Stratum data
        if icmp_values.is_empty() || stratum_values.is_empty() {
            return None;
        }

        Some(ServerAssessment::from_measurements(
            self.config.protocol,
            &icmp_values,
            &stratum_values,
            self.capabilities.clone(),
            self.server_software.clone(),
        ))
    }

    fn calculate_overall_score(
        &self,
        network_rating: &Rating,
        stability_rating: &Rating,
        packet_loss: f64,
        jitter: f64,
        server_assessment: Option<&ServerAssessment>,
    ) -> u8 {
        let network_score = network_rating.to_score();
        let stability_score = stability_rating.to_score();
        let packet_loss_score = Rating::from_packet_loss(packet_loss).to_score();
        let jitter_score = Rating::from_jitter(jitter).to_score();

        // If server assessment available, include it in overall score
        if let Some(assessment) = server_assessment {
            let server_score = assessment.server_processing_rating.to_score();

            // Weighted average with server: network 30%, stability 25%, server 20%, packet loss 15%, jitter 10%
            let weighted = (network_score as f64 * 0.30)
                + (stability_score as f64 * 0.25)
                + (server_score as f64 * 0.20)
                + (packet_loss_score as f64 * 0.15)
                + (jitter_score as f64 * 0.10);

            weighted.round() as u8
        } else {
            // Weighted average without server: network 40%, stability 30%, packet loss 20%, jitter 10%
            let weighted = (network_score as f64 * 0.40)
                + (stability_score as f64 * 0.30)
                + (packet_loss_score as f64 * 0.20)
                + (jitter_score as f64 * 0.10);

            weighted.round() as u8
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct LatencyStats {
    min: f64,
    avg: f64,
    max: f64,
}

fn calculate_stats(values: &[f64]) -> LatencyStats {
    if values.is_empty() {
        return LatencyStats {
            min: 0.0,
            avg: 0.0,
            max: 0.0,
        };
    }

    let min = values.iter().copied().fold(f64::INFINITY, f64::min);
    let max = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let avg = values.iter().sum::<f64>() / values.len() as f64;

    LatencyStats { min, avg, max }
}

/// Current session status
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum SessionStatus {
    /// Test is waiting to be started
    Pending,
    /// Test is currently running
    Running,
    /// Test completed successfully
    Completed,
    /// Test was stopped by user
    Stopped,
    /// Test failed with error
    Failed(String),
}

/// Current metrics for real-time dashboard display
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CurrentMetrics {
    pub session_id: String,
    pub status: SessionStatus,
    pub elapsed_secs: u64,
    pub remaining_secs: Option<u64>,
    pub icmp_current_ms: Option<f64>,
    pub stratum_current_ms: Option<f64>,
    pub connection_active: bool,
    pub jobs_received: u32,
    pub total_disconnects: u32,
    // PRD Section 3.4 (F4.6) - Real-time uptime and jitter display
    pub uptime_percent: Option<f64>,
    pub jitter_ms: Option<f64>,
    // PRD Section 3.6 - Auto-reconnect status (Iteration 5)
    pub reconnecting: bool,
    pub reconnect_attempt: Option<u32>,
    pub reconnect_countdown_secs: Option<u32>,
    pub last_disconnect_type: Option<DisconnectType>,
}
