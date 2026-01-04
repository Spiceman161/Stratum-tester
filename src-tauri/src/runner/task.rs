/// Helper functions for test runner
///
/// This module provides utility functions used by the test runner,
/// primarily for disconnect classification according to PRD Section 3.6.
use crate::models::{DisconnectType, TestSession};
use chrono::Utc;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;
use uuid::Uuid;

/// Classify a disconnect event based on session state
///
/// According to PRD Section 3.6, disconnections are classified as:
///
/// 1. **PoolIdleTimeout** - Pool disconnected due to idle time (no shares submitted)
///    - Detected when time since last `mining.notify` >= 8 minutes (480 seconds)
///    - This is EXPECTED behavior for StratumTester (we don't submit shares)
///    - Should NOT negatively affect rating
///
/// 2. **PoolRequested** - Pool requested reconnection via `client.reconnect` message
///    - Detected from Stratum protocol message (handled in StratumV1Client)
///    - This is PLANNED behavior, not an error
///    - Should NOT negatively affect rating
///
/// 3. **NetworkError** - Unexpected connection loss (TCP error, timeout, etc.)
///    - All other disconnection cases
///    - This DOES negatively affect stability rating
///
/// 4. **Unknown** - Fallback for unclassified disconnections
///
/// ## Algorithm
///
/// ```text
/// if client.reconnect received:
///     → PoolRequested
/// else if time_since_last_job >= 480 seconds (8 minutes):
///     → PoolIdleTimeout
/// else if TCP error:
///     → NetworkError
/// else:
///     → Unknown (treat as NetworkError)
/// ```
///
/// ## Parameters
///
/// - `sessions`: Shared state containing all test sessions
/// - `session_id`: UUID of the session that experienced disconnect
///
/// ## Returns
///
/// Returns a `DisconnectType` enum variant describing the disconnect cause.
///
/// ## Example
///
/// ```rust,no_run
/// let disconnect_type = classify_disconnect(&sessions, session_id).await;
/// session.add_event(ConnectionEvent {
///     event_type: EventType::Disconnected {
///         classification: disconnect_type
///     },
///     ...
/// });
/// ```
pub async fn classify_disconnect(
    sessions: &Arc<Mutex<HashMap<Uuid, TestSession>>>,
    session_id: Uuid,
) -> DisconnectType {
    let sessions_guard = sessions.lock().await;

    let session = match sessions_guard.get(&session_id) {
        Some(s) => s,
        None => {
            // Session not found - should not happen
            tracing::error!(
                "classify_disconnect called for non-existent session {}",
                session_id
            );
            return DisconnectType::Unknown;
        }
    };

    // Check if pool sent client.reconnect message
    // (This would be recorded in the session's events, but for MVP we check last_job_time)
    // TODO: In future, add client.reconnect detection in StratumV1Client

    // Check time since last mining.notify (job)
    if let Some(last_job_time) = session.last_job_time {
        let idle_duration_sec = (Utc::now() - last_job_time).num_seconds() as u64;

        // PRD Section 3.6: If idle >= 8 minutes (480 seconds), classify as PoolIdleTimeout
        if idle_duration_sec >= 480 {
            tracing::info!(
                "Disconnect classified as PoolIdleTimeout (idle {} seconds)",
                idle_duration_sec
            );

            return DisconnectType::PoolIdleTimeout { idle_duration_sec };
        }
    }

    // Default: NetworkError (unknown reason)
    // In a real implementation, we would check TCP error codes here
    tracing::warn!("Disconnect classified as NetworkError (default)");

    DisconnectType::NetworkError {
        error_code: None,
        error_message: "Connection lost (unknown reason)".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{ConnectionConfig, ProtocolVersion, TestSession};
    use chrono::{Duration, Utc};

    #[tokio::test]
    async fn test_classify_idle_timeout() {
        // Create test session with last_job_time 10 minutes ago
        let config = ConnectionConfig {
            pool_address: "test.pool".to_string(),
            port: 3333,
            worker: "test".to_string(),
            password: "x".to_string(),
            protocol: ProtocolVersion::StratumV1,
            test_duration_secs: 60,
        };

        let mut session = TestSession::new(config);
        session.last_job_time = Some(Utc::now() - Duration::minutes(10));

        let session_id = session.id;
        let mut sessions = HashMap::new();
        sessions.insert(session_id, session);
        let sessions_arc = Arc::new(Mutex::new(sessions));

        // Classify disconnect
        let result = classify_disconnect(&sessions_arc, session_id).await;

        // Should be PoolIdleTimeout
        match result {
            DisconnectType::PoolIdleTimeout { idle_duration_sec } => {
                assert!(idle_duration_sec >= 600); // At least 10 minutes
            }
            _ => panic!("Expected PoolIdleTimeout, got {:?}", result),
        }
    }

    #[tokio::test]
    async fn test_classify_network_error() {
        // Create test session with recent last_job_time (1 minute ago)
        let config = ConnectionConfig {
            pool_address: "test.pool".to_string(),
            port: 3333,
            worker: "test".to_string(),
            password: "x".to_string(),
            protocol: ProtocolVersion::StratumV1,
            test_duration_secs: 60,
        };

        let mut session = TestSession::new(config);
        session.last_job_time = Some(Utc::now() - Duration::minutes(1));

        let session_id = session.id;
        let mut sessions = HashMap::new();
        sessions.insert(session_id, session);
        let sessions_arc = Arc::new(Mutex::new(sessions));

        // Classify disconnect
        let result = classify_disconnect(&sessions_arc, session_id).await;

        // Should be NetworkError (idle < 8 minutes)
        match result {
            DisconnectType::NetworkError { error_message, .. } => {
                assert!(error_message.contains("Connection lost"));
            }
            _ => panic!("Expected NetworkError, got {:?}", result),
        }
    }

    #[tokio::test]
    async fn test_classify_no_jobs_received() {
        // Create test session with no last_job_time (never received a job)
        let config = ConnectionConfig {
            pool_address: "test.pool".to_string(),
            port: 3333,
            worker: "test".to_string(),
            password: "x".to_string(),
            protocol: ProtocolVersion::StratumV1,
            test_duration_secs: 60,
        };

        let session = TestSession::new(config);
        let session_id = session.id;
        let mut sessions = HashMap::new();
        sessions.insert(session_id, session);
        let sessions_arc = Arc::new(Mutex::new(sessions));

        // Classify disconnect
        let result = classify_disconnect(&sessions_arc, session_id).await;

        // Should be NetworkError (no job time → can't be idle timeout)
        match result {
            DisconnectType::NetworkError { .. } => {
                // Expected
            }
            _ => panic!("Expected NetworkError, got {:?}", result),
        }
    }

    #[tokio::test]
    async fn test_classify_nonexistent_session() {
        let sessions_arc = Arc::new(Mutex::new(HashMap::new()));
        let fake_session_id = Uuid::new_v4();

        // Classify disconnect for non-existent session
        let result = classify_disconnect(&sessions_arc, fake_session_id).await;

        // Should return Unknown
        match result {
            DisconnectType::Unknown => {
                // Expected
            }
            _ => panic!("Expected Unknown, got {:?}", result),
        }
    }
}
