/// Connection configuration for pool testing
///
/// Based on PRD Section 3.3 and 5.1
use super::*;

/// Connection configuration provided by user
#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConnectionConfig {
    /// Pool address (hostname or IP)
    pub pool_address: String,

    /// Pool port (1-65535)
    pub port: u16,

    /// Worker name (format: wallet_address.worker_name or just worker_name)
    pub worker: String,

    /// Worker password (optional, default: "x")
    #[serde(default = "default_password")]
    pub password: String,

    /// Protocol version to use
    pub protocol: ProtocolVersion,

    /// Test duration in seconds
    pub test_duration_secs: u64,
}

fn default_password() -> String {
    "x".to_string()
}

impl ConnectionConfig {
    /// Validate configuration according to PRD Section 3.3
    pub fn validate(&self) -> ModelResult<()> {
        // Validate pool address (max 253 chars, basic format check)
        if self.pool_address.is_empty() || self.pool_address.len() > 253 {
            return Err(ModelError::InvalidPoolAddress(
                "Address must be 1-253 characters".to_string(),
            ));
        }

        // Validate port
        if self.port == 0 {
            return Err(ModelError::InvalidPort(self.port));
        }

        // Validate worker (max 128 chars)
        if self.worker.is_empty() || self.worker.len() > 128 {
            return Err(ModelError::InvalidWorker(
                "Worker name must be 1-128 characters".to_string(),
            ));
        }

        // Validate password (max 64 chars)
        if self.password.len() > 64 {
            return Err(ModelError::InvalidPassword(
                "Password must be max 64 characters".to_string(),
            ));
        }

        // Validate duration (1 min to 24 hours)
        if self.test_duration_secs < 60 || self.test_duration_secs > 86400 {
            return Err(ModelError::InvalidDuration(
                "Duration must be between 1 minute and 24 hours".to_string(),
            ));
        }

        Ok(())
    }

    /// Get default port for protocol version
    #[allow(dead_code)]
    pub fn default_port_for_protocol(protocol: ProtocolVersion) -> u16 {
        match protocol {
            ProtocolVersion::StratumV1 => 3333,
            ProtocolVersion::StratumV2 => 3336,
        }
    }
}

/// Stratum protocol version
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProtocolVersion {
    /// Stratum V1 (JSON-RPC)
    StratumV1,
    /// Stratum V2 (Binary + Noise encryption)
    StratumV2,
}

impl std::fmt::Display for ProtocolVersion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ProtocolVersion::StratumV1 => write!(f, "Stratum V1"),
            ProtocolVersion::StratumV2 => write!(f, "Stratum V2"),
        }
    }
}

/// Custom Debug implementation to prevent password leakage in logs
impl std::fmt::Debug for ConnectionConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ConnectionConfig")
            .field("pool_address", &self.pool_address)
            .field("port", &self.port)
            .field("worker", &self.worker)
            .field("password", &"[REDACTED]") // Hide password from logs
            .field("protocol", &self.protocol)
            .field("test_duration_secs", &self.test_duration_secs)
            .finish()
    }
}
