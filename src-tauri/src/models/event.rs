/// Connection events and disconnection classification
///
/// Based on PRD Section 3.6 and 5.1
use super::*;

/// Connection event
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConnectionEvent {
    /// Event timestamp
    pub timestamp: DateTime<Utc>,

    /// Event type
    pub event_type: EventType,

    /// Optional details
    pub details: Option<String>,
}

impl ConnectionEvent {
    /// Create a new event
    #[allow(dead_code)]
    pub fn new(event_type: EventType, details: Option<String>) -> Self {
        Self {
            timestamp: Utc::now(),
            event_type,
            details,
        }
    }
}

/// Type of connection event
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum EventType {
    /// Successfully connected to pool
    Connected,

    /// Disconnected from pool
    Disconnected {
        /// Classification of disconnection
        classification: DisconnectType,
    },

    /// Attempting to reconnect
    Reconnecting,

    /// Mining job received from pool
    JobReceived {
        /// Job ID
        job_id: String,
    },

    /// Authorization successful
    AuthSuccess,

    /// Authorization failed
    AuthFailed,

    /// Message from pool
    PoolMessage {
        /// Message content
        message: String,
    },

    /// Pool requested reconnection (from client.reconnect message)
    /// This is added as a separate event before Disconnected event
    PoolRequestedReconnect {
        /// New hostname to connect to (if specified)
        new_host: Option<String>,
        /// New port to connect to (if specified)
        new_port: Option<u16>,
        /// Wait time before reconnecting
        wait_time_sec: u32,
    },

    /// Error occurred
    Error,
}

/// Disconnection type classification
///
/// Based on PRD Section 3.6
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum DisconnectType {
    /// Network error (affects rating)
    NetworkError {
        /// TCP error code if available
        error_code: Option<i32>,
        /// Error message
        error_message: String,
    },

    /// Pool idle timeout (expected behavior, does NOT affect rating)
    /// Occurs when pool disconnects after ~10 minutes of no share submissions
    PoolIdleTimeout {
        /// How long connection was idle
        idle_duration_sec: u64,
    },

    /// Pool requested reconnection (planned, does NOT affect rating)
    PoolRequested {
        /// New hostname to connect to
        new_host: Option<String>,
        /// New port to connect to
        new_port: Option<u16>,
        /// Wait time before reconnecting
        wait_time_sec: u32,
    },

    /// Unknown reason (treated as network error)
    Unknown,
}

impl DisconnectType {
    /// Classify a disconnection based on context
    ///
    /// Algorithm from PRD Section 3.6:
    /// 1. Check if `client.reconnect` was received → PoolRequested
    /// 2. Check if time since last mining.notify >= 8 minutes → PoolIdleTimeout
    /// 3. Check if TCP error present → NetworkError
    /// 4. Default → NetworkError (Unknown)
    #[allow(dead_code)]
    pub fn classify(
        received_reconnect: bool,
        reconnect_params: Option<(Option<String>, Option<u16>, u32)>,
        time_since_last_job: Option<Duration>,
        tcp_error: Option<(i32, String)>,
    ) -> Self {
        // 1. Pool requested reconnection
        if received_reconnect {
            let (host, port, wait) = reconnect_params.unwrap_or((None, None, 10));
            return DisconnectType::PoolRequested {
                new_host: host,
                new_port: port,
                wait_time_sec: wait,
            };
        }

        // 2. Pool idle timeout (8-12 minutes)
        if let Some(idle_time) = time_since_last_job {
            let idle_secs = idle_time.num_seconds() as u64;
            // 8 minutes = 480 seconds
            if idle_secs >= 480 {
                return DisconnectType::PoolIdleTimeout {
                    idle_duration_sec: idle_secs,
                };
            }
        }

        // 3. TCP error
        if let Some((code, message)) = tcp_error {
            return DisconnectType::NetworkError {
                error_code: Some(code),
                error_message: message,
            };
        }

        // 4. Unknown (default to network error)
        DisconnectType::Unknown
    }

    /// Get display color for UI
    #[allow(dead_code)]
    pub fn color(&self) -> &'static str {
        match self {
            DisconnectType::NetworkError { .. } => "red",
            DisconnectType::PoolIdleTimeout { .. } => "yellow",
            DisconnectType::PoolRequested { .. } => "blue",
            DisconnectType::Unknown => "red",
        }
    }

    /// Get emoji for display
    #[allow(dead_code)]
    pub fn emoji(&self) -> &'static str {
        match self {
            DisconnectType::NetworkError { .. } => "🔴",
            DisconnectType::PoolIdleTimeout { .. } => "🟡",
            DisconnectType::PoolRequested { .. } => "🔵",
            DisconnectType::Unknown => "🔴",
        }
    }

    /// Check if this type affects network quality rating
    #[allow(dead_code)]
    pub fn affects_rating(&self) -> bool {
        matches!(
            self,
            DisconnectType::NetworkError { .. } | DisconnectType::Unknown
        )
    }
}

/// Disconnection statistics
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DisconnectStats {
    /// Number of network errors (affects rating)
    pub network_errors: u32,

    /// Number of pool idle timeouts (expected, doesn't affect rating)
    pub pool_idle_timeouts: u32,

    /// Number of pool-requested reconnects (planned, doesn't affect rating)
    pub pool_requested: u32,

    /// Total disconnections
    pub total: u32,
}

impl DisconnectStats {
    /// Get only disconnects that affect quality rating
    #[allow(dead_code)]
    pub fn rating_affecting_count(&self) -> u32 {
        self.network_errors
    }
}

/// Disconnection event for report log (PRD Section 3.5 - F5.5)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DisconnectEvent {
    /// Event timestamp
    pub timestamp: DateTime<Utc>,

    /// Disconnection type
    pub disconnect_type: DisconnectType,

    /// Duration offline in milliseconds
    pub duration_offline_ms: u64,

    /// Time since last job in seconds
    pub time_since_last_job_sec: u64,
}

impl DisconnectEvent {
    /// Create a new disconnection event
    pub fn new(
        timestamp: DateTime<Utc>,
        disconnect_type: DisconnectType,
        duration_offline_ms: u64,
        time_since_last_job_sec: u64,
    ) -> Self {
        Self {
            timestamp,
            disconnect_type,
            duration_offline_ms,
            time_since_last_job_sec,
        }
    }
}
