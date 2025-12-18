/// Pool server assessment and capability detection
///
/// Based on PRD Section 3.7
use super::*;

/// Pool server assessment
///
/// Evaluates pool server performance and capabilities separately from
/// network quality. This helps identify whether issues are local or server-side.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerAssessment {
    // Server processing time statistics
    /// Minimum server processing time in milliseconds
    pub server_processing_min_ms: f64,

    /// Average server processing time in milliseconds
    pub server_processing_avg_ms: f64,

    /// Maximum server processing time in milliseconds
    pub server_processing_max_ms: f64,

    /// Server processing time jitter (standard deviation)
    pub server_processing_jitter_ms: f64,

    /// Server processing time rating
    pub server_processing_rating: Rating,

    // Protocol information
    /// Protocol version used
    pub protocol_version: ProtocolVersion,

    /// Detected server software (e.g., "ckpool/1.0")
    pub server_software: Option<String>,

    /// Detected protocol capabilities
    pub capabilities: ProtocolCapabilities,
}

impl ServerAssessment {
    /// Create server assessment from measurements
    ///
    /// Calculates server processing time by subtracting network RTT (ICMP)
    /// from Stratum response time.
    ///
    /// Formula: Server Processing Time = Stratum Response Time - ICMP RTT
    pub fn from_measurements(
        protocol_version: ProtocolVersion,
        icmp_measurements: &[f64],
        stratum_measurements: &[f64],
        capabilities: ProtocolCapabilities,
        server_software: Option<String>,
    ) -> Self {
        let processing_times =
            Self::calculate_processing_times(icmp_measurements, stratum_measurements);

        let (min, avg, max, jitter) = if !processing_times.is_empty() {
            let min = processing_times
                .iter()
                .copied()
                .fold(f64::INFINITY, f64::min);
            let max = processing_times
                .iter()
                .copied()
                .fold(f64::NEG_INFINITY, f64::max);
            let avg = processing_times.iter().sum::<f64>() / processing_times.len() as f64;

            // Calculate jitter (standard deviation)
            let variance = processing_times
                .iter()
                .map(|v| (v - avg).powi(2))
                .sum::<f64>()
                / processing_times.len() as f64;
            let jitter = variance.sqrt();

            (min, avg, max, jitter)
        } else {
            (0.0, 0.0, 0.0, 0.0)
        };

        let rating = Rating::from_server_processing(avg);

        Self {
            server_processing_min_ms: min,
            server_processing_avg_ms: avg,
            server_processing_max_ms: max,
            server_processing_jitter_ms: jitter,
            server_processing_rating: rating,
            protocol_version,
            server_software,
            capabilities,
        }
    }

    /// Calculate server processing times from paired measurements
    ///
    /// For each pair of (ICMP, Stratum) measurements:
    /// - If both exist: processing_time = stratum - icmp
    /// - If ICMP missing: use TCP handshake time as baseline (approximation)
    fn calculate_processing_times(icmp: &[f64], stratum: &[f64]) -> Vec<f64> {
        let min_len = icmp.len().min(stratum.len());
        let mut processing_times = Vec::with_capacity(min_len);

        for i in 0..min_len {
            // Only calculate if both measurements exist and stratum >= icmp
            if icmp[i] > 0.0 && stratum[i] >= icmp[i] {
                processing_times.push(stratum[i] - icmp[i]);
            }
        }

        processing_times
    }
}

/// Protocol capabilities (V1 or V2)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "protocol", rename_all = "camelCase")]
pub enum ProtocolCapabilities {
    /// Stratum V1 capabilities
    V1(StratumV1Capabilities),

    /// Stratum V2 capabilities
    V2(StratumV2Capabilities),
}

impl Default for ProtocolCapabilities {
    fn default() -> Self {
        ProtocolCapabilities::V1(StratumV1Capabilities::default())
    }
}

/// Stratum V1 protocol capabilities
///
/// Based on PRD Section 3.7 - detects supported extensions
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StratumV1Capabilities {
    // Core methods (always supported)
    /// mining.subscribe support (always true)
    pub mining_subscribe: bool,

    /// mining.authorize support (always true)
    pub mining_authorize: bool,

    /// mining.notify support (always true, server->client)
    pub mining_notify: bool,

    // Extensions (detected by testing or observation)
    /// mining.set_difficulty - Variable difficulty support
    pub mining_set_difficulty: bool,

    /// mining.set_extranonce - Extranonce change without reconnect
    pub mining_set_extranonce: bool,

    /// mining.suggest_difficulty - Client can suggest difficulty
    pub mining_suggest_difficulty: bool,

    /// mining.suggest_target - Client can suggest target
    pub mining_suggest_target: bool,

    /// client.reconnect - Graceful reconnection
    pub client_reconnect: bool,

    /// client.get_version - Version request
    pub client_get_version: bool,

    /// client.show_message - Pool messages
    pub client_show_message: bool,
}

impl Default for StratumV1Capabilities {
    fn default() -> Self {
        Self {
            // Core methods always supported
            mining_subscribe: true,
            mining_authorize: true,
            mining_notify: true,

            // Extensions default to false (detected during session)
            mining_set_difficulty: false,
            mining_set_extranonce: false,
            mining_suggest_difficulty: false,
            mining_suggest_target: false,
            client_reconnect: false,
            client_get_version: false,
            client_show_message: false,
        }
    }
}

impl StratumV1Capabilities {
    /// Update capability based on observed server message
    pub fn observe_message(&mut self, method: &str) {
        match method {
            "mining.set_difficulty" => self.mining_set_difficulty = true,
            "mining.set_extranonce" => self.mining_set_extranonce = true,
            "client.reconnect" => self.client_reconnect = true,
            "client.get_version" => self.client_get_version = true,
            "client.show_message" => self.client_show_message = true,
            _ => {}
        }
    }

    /// Get list of supported extension names
    #[allow(dead_code)]
    pub fn supported_extensions(&self) -> Vec<&'static str> {
        let mut extensions = Vec::new();

        if self.mining_set_difficulty {
            extensions.push("mining.set_difficulty");
        }
        if self.mining_set_extranonce {
            extensions.push("mining.set_extranonce");
        }
        if self.mining_suggest_difficulty {
            extensions.push("mining.suggest_difficulty");
        }
        if self.mining_suggest_target {
            extensions.push("mining.suggest_target");
        }
        if self.client_reconnect {
            extensions.push("client.reconnect");
        }
        if self.client_get_version {
            extensions.push("client.get_version");
        }
        if self.client_show_message {
            extensions.push("client.show_message");
        }

        extensions
    }
}

/// Stratum V2 protocol capabilities
///
/// Based on PRD Section 3.7
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StratumV2Capabilities {
    // Sub-protocols
    /// Basic mining protocol support
    pub mining_protocol: bool,

    /// Job declaration protocol (custom block templates)
    pub job_declaration_protocol: bool,

    /// Template distribution protocol (direct template access)
    pub template_distribution_protocol: bool,

    // Features
    /// Noise protocol version used for encryption
    pub noise_version: String,

    /// Header-only mining support (reduced bandwidth)
    pub header_only_mining: bool,
}

impl Default for StratumV2Capabilities {
    fn default() -> Self {
        Self {
            mining_protocol: true, // Always supported for basic connection
            job_declaration_protocol: false,
            template_distribution_protocol: false,
            noise_version: String::from("Noise_NX_25519_ChaChaPoly_BLAKE2s"),
            header_only_mining: false,
        }
    }
}

impl StratumV2Capabilities {
    /// Parse capabilities from SetupConnection.Success message
    #[allow(dead_code)]
    pub fn from_setup_connection(flags: u32) -> Self {
        Self {
            mining_protocol: true,
            job_declaration_protocol: (flags & 0x01) != 0,
            template_distribution_protocol: (flags & 0x02) != 0,
            header_only_mining: (flags & 0x04) != 0,
            noise_version: String::from("Noise_NX_25519_ChaChaPoly_BLAKE2s"),
        }
    }
}
