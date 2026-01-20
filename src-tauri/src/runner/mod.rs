/// Single-pool test runner module
///
/// This module provides the background task execution for single-pool tests.
/// It spawns a tokio task that runs the measurement loop, collecting ICMP and Stratum
/// latency data every second, handling disconnections, and updating the test session.
///
/// ## Architecture
///
/// The runner module fixes the critical bug where `start_test` command created a TestSession
/// but never spawned a background task to actually collect metrics. This caused the application
/// to appear frozen ("Reconnecting" status forever).
///
/// ## Reference
///
/// Based on the working multi-pool `run_test_loop()` implementation in
/// `src-tauri/src/multi/manager.rs` lines 449-538.
mod task;
#[cfg(test)]
mod tests;

use crate::logging;
use crate::metrics::IcmpPinger;
use crate::models::{
    ConnectionConfig, ConnectionEvent, EventType, LatencyMeasurement, ProtocolCapabilities,
    SessionStatus, TestSession,
};
use crate::stratum::{v1::StratumV1Client, StratumClient};
use chrono::Utc;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use tauri::AppHandle;
use tokio::sync::{mpsc, Mutex};
use tokio::task::JoinHandle;
use tokio::time::Duration;
use uuid::Uuid;

/// Spawn a background task to listen for Stratum notifications (jobs) and server-side messages
fn spawn_jobs_listener(
    mut rx: mpsc::UnboundedReceiver<Value>,
    session_id: Uuid,
    sessions: Arc<Mutex<HashMap<Uuid, TestSession>>>,
    app_handle: AppHandle,
) {
    tokio::spawn(async move {
        while let Some(msg) = rx.recv().await {
            if let Some(method) = msg.get("method").and_then(|m| m.as_str()) {
                let mut guard = sessions.lock().await;
                if let Some(session) = guard.get_mut(&session_id) {
                    // Update capabilities (passive detection)
                    session.observe_stratum_message(method);

                    match method {
                        "mining.notify" => {
                            session.jobs_received += 1;
                            session.last_job_time = Some(Utc::now());

                            // Log job reception
                            tracing::debug!("Job #{} received from pool", session.jobs_received);

                            // Optional: trace log every 10 jobs
                            if session.jobs_received % 10 == 0 {
                                tracing::debug!("Total jobs received: {}", session.jobs_received);
                            }
                        }
                        "client.reconnect" => {
                            // Parse reconnect params: [hostname, port, wait_time]
                            if let Some(params) = msg.get("params").and_then(|p| p.as_array()) {
                                let new_host = params
                                    .first()
                                    .and_then(|v| v.as_str())
                                    .map(|s| s.to_string());
                                let new_port =
                                    params.get(1).and_then(|v| v.as_u64()).map(|p| p as u16);
                                let wait_time_sec =
                                    params.get(2).and_then(|v| v.as_u64()).unwrap_or(10) as u32;

                                // Add PoolRequestedReconnect event
                                let event = ConnectionEvent {
                                    timestamp: Utc::now(),
                                    event_type: EventType::PoolRequestedReconnect {
                                        new_host: new_host.clone(),
                                        new_port,
                                        wait_time_sec,
                                    },
                                    details: None,
                                };
                                session.add_event(event.clone());

                                tracing::info!(
                                    "Pool requested reconnect: host={:?}, port={:?}, wait={}s",
                                    new_host,
                                    new_port,
                                    wait_time_sec
                                );

                                // Log to UI
                                let msg = logging::format_event(&event.event_type);
                                logging::emit_log(&app_handle, "info", msg);
                            }
                        }
                        "client.show_message" => {
                            // Parse message: ["message text"]
                            if let Some(params) = msg.get("params").and_then(|p| p.as_array()) {
                                if let Some(message) = params.first().and_then(|m| m.as_str()) {
                                    tracing::info!("Pool message: {}", message);

                                    // Add PoolMessage event
                                    let event = ConnectionEvent {
                                        timestamp: Utc::now(),
                                        event_type: EventType::PoolMessage {
                                            message: message.to_string(),
                                        },
                                        details: None,
                                    };
                                    session.add_event(event.clone());

                                    // Log to UI
                                    let msg = logging::format_event(&event.event_type);
                                    logging::emit_log(&app_handle, "info", msg);
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
    });
}

async fn perform_capabilities_detection(
    client: &mut StratumV1Client,
    session_id: Uuid,
    sessions: &Arc<Mutex<HashMap<Uuid, TestSession>>>,
) {
    tracing::info!("Starting active capabilities detection");

    // 1. client.get_version
    if let Ok(res) = client.send_rpc("client.get_version", json!([])).await {
        let mut guard = sessions.lock().await;
        if let Some(session) = guard.get_mut(&session_id) {
            if let ProtocolCapabilities::V1(ref mut caps) = session.capabilities {
                caps.client_get_version = true;
            }
            if let Some(ver) = res.as_str() {
                session.set_server_software(ver.to_string());
                tracing::info!("Detected server software: {}", ver);
            }
        }
    }

    // 2. mining.suggest_difficulty (dummy call)
    if client
        .send_rpc("mining.suggest_difficulty", json!([1.0]))
        .await
        .is_ok()
    {
        let mut guard = sessions.lock().await;
        if let Some(session) = guard.get_mut(&session_id) {
            if let ProtocolCapabilities::V1(ref mut caps) = session.capabilities {
                caps.mining_suggest_difficulty = true;
            }
        }
    }

    // 3. mining.suggest_target (PRD Section 3.7)
    // Test with a valid target (256-bit hex string, difficulty ~1)
    let test_target = "00000000ffff0000000000000000000000000000000000000000000000000000";
    if client
        .send_rpc("mining.suggest_target", json!([test_target]))
        .await
        .is_ok()
    {
        let mut guard = sessions.lock().await;
        if let Some(session) = guard.get_mut(&session_id) {
            if let ProtocolCapabilities::V1(ref mut caps) = session.capabilities {
                caps.mining_suggest_target = true;
            }
        }
    }

    // 4. mining.extranonce.subscribe
    if client
        .send_rpc("mining.extranonce.subscribe", json!([]))
        .await
        .is_ok()
    {
        let mut guard = sessions.lock().await;
        if let Some(session) = guard.get_mut(&session_id) {
            if let ProtocolCapabilities::V1(ref mut caps) = session.capabilities {
                caps.mining_set_extranonce = true;
            }
        }
    }

    tracing::info!("Capabilities detection completed");
}

/// Run a single-pool test in a background tokio task
///
/// This function spawns an async task that:
/// 1. Initializes Stratum client and ICMP pinger
/// 2. Connects to the pool
/// 3. Runs a 1-second interval measurement loop
/// 4. Collects ICMP ping and Stratum latency
/// 5. Updates the test session with measurements
/// 6. Handles disconnections and auto-reconnect
/// 7. Stops when test duration is exceeded or session is stopped
///
/// ## Parameters
///
/// - `session_id`: UUID of the test session
/// - `config`: Connection configuration (pool address, worker, etc.)
/// - `sessions`: Shared state containing all test sessions
///
/// ## Returns
///
/// Returns a `JoinHandle` that can be used to cancel the background task
/// via `handle.abort()`.
///
/// ## Example
///
/// ```rust,no_run
/// let task_handle = runner::run_single_test(
///     session_id,
///     config,
///     state.sessions.clone(),
/// ).await;
///
/// // Store handle for later cancellation
/// session_tasks.insert(session_id, task_handle);
/// ```
pub async fn run_single_test(
    session_id: Uuid,
    config: ConnectionConfig,
    sessions: Arc<Mutex<HashMap<Uuid, TestSession>>>,
    app_handle: AppHandle,
) -> JoinHandle<()> {
    tokio::spawn(async move {
        tracing::info!(
            "Starting test for pool {} with worker {}",
            config.pool_address,
            config.worker
        );

        // Mark session as Running
        {
            let mut sessions_guard = sessions.lock().await;
            if let Some(session) = sessions_guard.get_mut(&session_id) {
                session.status = SessionStatus::Running;
            }
        }

        // Initialize Stratum client
        let mut client = StratumV1Client::new(config.clone());

        // Initialize network pinger (ICMP or TCP fallback)
        // Uses pool port for TCP fallback if ICMP requires root privileges
        let pinger = match IcmpPinger::new_with_port(config.pool_address.clone(), config.port) {
            Ok(p) => {
                tracing::info!("Network pinger initialized (type: {})", p.get_pinger_type());
                Some(p)
            }
            Err(e) => {
                tracing::warn!(
                    "Network pinger unavailable: {}. Continuing with Stratum-only measurements.",
                    e
                );
                None
            }
        };

        // Initialize consecutive failure counter for network disruption detection
        let consecutive_failures = Arc::new(AtomicU32::new(0));

        // Attempt initial connection
        match client.connect().await {
            Ok(()) => {
                tracing::info!("Successfully connected to pool");

                // Start jobs listener
                if let Some(rx) = client.get_notification_receiver().await {
                    spawn_jobs_listener(rx, session_id, sessions.clone(), app_handle.clone());
                }

                // Run active capability detection
                perform_capabilities_detection(&mut client, session_id, &sessions).await;

                // Record Connected event
                let mut sessions_guard = sessions.lock().await;
                if let Some(session) = sessions_guard.get_mut(&session_id) {
                    session.add_event(ConnectionEvent {
                        timestamp: Utc::now(),
                        event_type: EventType::Connected,
                        details: None,
                    });
                }
                drop(sessions_guard);

                // Log with Russian jargon
                let msg = logging::format_event(&EventType::Connected);
                tracing::info!("{}", msg);
                logging::emit_log(&app_handle, "info", msg);

                // Note: is_first_connection remains true for initial connection
            }
            Err(e) => {
                tracing::error!("Initial connection failed: {}", e);

                // Record Error event
                let mut sessions_guard = sessions.lock().await;
                if let Some(session) = sessions_guard.get_mut(&session_id) {
                    session.add_event(ConnectionEvent {
                        timestamp: Utc::now(),
                        event_type: EventType::Error,
                        details: Some(format!("Initial connection failed: {}", e)),
                    });
                }
                drop(sessions_guard);

                // Log error with Russian jargon
                let msg = format!("❌ Не удалось подключиться к пулу: {}", e);
                tracing::error!("{}", msg);
                logging::emit_log(&app_handle, "error", msg);

                // Will attempt auto-reconnect in main loop
            }
        }

        // Main measurement loop (1-second interval)
        let mut interval = tokio::time::interval(Duration::from_secs(1));
        let mut measurement_count: u32 = 0;
        // Track if this is the first connection (for milestone logging)
        let mut is_first_connection = true;

        loop {
            interval.tick().await;

            // Check if session is still running
            let should_continue = {
                let sessions_guard = sessions.lock().await;
                sessions_guard
                    .get(&session_id)
                    .map(|s| s.status == SessionStatus::Running)
                    .unwrap_or(false)
            };

            if !should_continue {
                tracing::info!("Session stopped by user, exiting measurement loop");
                break;
            }

            // Check if test duration has been exceeded
            let duration_exceeded = {
                let sessions_guard = sessions.lock().await;
                if let Some(session) = sessions_guard.get(&session_id) {
                    let elapsed = (Utc::now() - session.start_time).num_seconds();
                    elapsed >= config.test_duration_secs as i64
                } else {
                    false
                }
            };

            if duration_exceeded {
                tracing::info!("Test duration exceeded, completing test");

                let mut sessions_guard = sessions.lock().await;
                if let Some(session) = sessions_guard.get_mut(&session_id) {
                    session.status = SessionStatus::Completed;
                    session.end_time = Some(Utc::now());
                }
                drop(sessions_guard);

                break;
            }

            // Collect ICMP ping (if pinger available)
            let icmp_ping_ms = if let Some(ref pinger) = pinger {
                match pinger.ping().await {
                    Ok(rtt) => Some(rtt),
                    Err(e) => {
                        tracing::debug!("ICMP ping failed: {}", e);
                        None
                    }
                }
            } else {
                None
            };

            // Check if client is connected
            let was_connected = client.is_connected();

            // Collect Stratum latency (if connected)
            let stratum_latency_ms = if was_connected {
                match client.measure_latency().await {
                    Ok(latency) => Some(latency),
                    Err(e) => {
                        tracing::debug!("Stratum latency measurement failed: {}", e);
                        None
                    }
                }
            } else {
                None
            };

            // Determine real connection state based on metrics
            // Connection is active only if TCP is connected AND at least one metric succeeds
            let has_icmp_success = icmp_ping_ms.is_some();
            let has_stratum_success = stratum_latency_ms.is_some();
            let tcp_connected = client.is_connected();
            let connection_active = tcp_connected && (has_icmp_success || has_stratum_success);

            // Create measurement
            let measurement = LatencyMeasurement {
                timestamp: Utc::now(),
                icmp_ping_ms,
                stratum_latency_ms,
                connection_active,
            };

            // Update session with measurement
            let mut sessions_guard = sessions.lock().await;
            if let Some(session) = sessions_guard.get_mut(&session_id) {
                session.add_measurement(measurement);
                measurement_count += 1;

                // Log milestones (60s, 5min, 10min, 15min, 30min, 1h)
                // Skip milestones after reconnection to avoid confusing "Minute of work" messages
                if is_first_connection {
                    if let Some(milestone_msg) = logging::format_milestone(measurement_count) {
                        tracing::info!("{}", milestone_msg);
                        logging::emit_log(&app_handle, "info", milestone_msg);
                    }
                }
            }
            drop(sessions_guard);

            // Detect network disruption based on consecutive metric failures
            // Track consecutive failures where BOTH metrics fail
            if !has_icmp_success && !has_stratum_success {
                let failures = consecutive_failures.fetch_add(1, Ordering::Relaxed) + 1;

                // If 3+ consecutive failures of both metrics, force disconnect
                if failures >= 3 && was_connected && client.is_connected() {
                    tracing::warn!(
                        "Network disruption detected: {} consecutive measurement failures. Forcing disconnect.",
                        failures
                    );

                    // Force disconnect to trigger reconnection logic
                    let _ = client.disconnect().await;
                }
            } else {
                // Reset counter when at least one metric succeeds
                consecutive_failures.store(0, Ordering::Relaxed);
            }

            // Handle disconnection
            if was_connected && !client.is_connected() {
                tracing::warn!("Connection lost, classifying disconnect");

                // Classify disconnect type (PRD Section 3.6)
                let disconnect_type = task::classify_disconnect(&sessions, session_id).await;

                // Record Disconnected event
                let mut sessions_guard = sessions.lock().await;
                if let Some(session) = sessions_guard.get_mut(&session_id) {
                    session.add_event(ConnectionEvent {
                        timestamp: Utc::now(),
                        event_type: EventType::Disconnected {
                            classification: disconnect_type.clone(),
                        },
                        details: None,
                    });
                }
                drop(sessions_guard);

                tracing::info!("Disconnect classified as: {:?}", disconnect_type);

                // Log disconnect with Russian jargon
                let disconnect_event = EventType::Disconnected {
                    classification: disconnect_type.clone(),
                };
                let msg = logging::format_event(&disconnect_event);
                tracing::warn!("{}", msg);
                logging::emit_log(&app_handle, "warn", msg);

                // Record Reconnecting event
                let mut sessions_guard = sessions.lock().await;
                if let Some(session) = sessions_guard.get_mut(&session_id) {
                    session.add_event(ConnectionEvent {
                        timestamp: Utc::now(),
                        event_type: EventType::Reconnecting,
                        details: None,
                    });
                }
                drop(sessions_guard);

                // Log reconnecting with Russian jargon
                let msg = logging::format_event(&EventType::Reconnecting);
                tracing::info!("{}", msg);
                logging::emit_log(&app_handle, "info", msg);

                // Attempt auto-reconnect (with exponential backoff)
                match client.auto_reconnect().await {
                    Ok(()) => {
                        tracing::info!("Reconnection successful");

                        // Start jobs listener
                        if let Some(rx) = client.get_notification_receiver().await {
                            spawn_jobs_listener(
                                rx,
                                session_id,
                                sessions.clone(),
                                app_handle.clone(),
                            );
                        }

                        // Record Connected event
                        let mut sessions_guard = sessions.lock().await;
                        if let Some(session) = sessions_guard.get_mut(&session_id) {
                            session.add_event(ConnectionEvent {
                                timestamp: Utc::now(),
                                event_type: EventType::Connected,
                                details: None,
                            });
                        }
                        drop(sessions_guard);

                        // Log successful reconnection with different message
                        let msg = if is_first_connection {
                            logging::format_event(&EventType::Connected)
                        } else {
                            "🔄 Переподключились к пулу, продолжаем тест".to_string()
                        };
                        tracing::info!("{}", msg);
                        logging::emit_log(&app_handle, "info", msg);

                        // Mark as no longer first connection
                        is_first_connection = false;
                    }
                    Err(e) => {
                        tracing::error!("Auto-reconnect failed: {}", e);
                        // Will retry on next loop iteration
                    }
                }
            }

            // Attempt to reconnect if not connected
            if !client.is_connected() {
                tracing::debug!("Not connected, attempting reconnect");

                // Record Reconnecting event (if not already recent)
                let mut sessions_guard = sessions.lock().await;
                if let Some(session) = sessions_guard.get_mut(&session_id) {
                    // Check if last event was Reconnecting (avoid spam)
                    let should_log = session
                        .events
                        .last()
                        .map(|e| !matches!(e.event_type, EventType::Reconnecting))
                        .unwrap_or(true);

                    if should_log {
                        session.add_event(ConnectionEvent {
                            timestamp: Utc::now(),
                            event_type: EventType::Reconnecting,
                            details: None,
                        });
                    }
                }
                drop(sessions_guard);

                // Attempt connection (non-blocking, single attempt)
                match client.connect().await {
                    Ok(()) => {
                        tracing::info!("Reconnection successful");

                        // Start jobs listener
                        if let Some(rx) = client.get_notification_receiver().await {
                            spawn_jobs_listener(
                                rx,
                                session_id,
                                sessions.clone(),
                                app_handle.clone(),
                            );
                        }

                        // Record Connected event
                        let mut sessions_guard = sessions.lock().await;
                        if let Some(session) = sessions_guard.get_mut(&session_id) {
                            session.add_event(ConnectionEvent {
                                timestamp: Utc::now(),
                                event_type: EventType::Connected,
                                details: None,
                            });
                        }
                        drop(sessions_guard);

                        // Log successful reconnection with different message
                        let msg = if is_first_connection {
                            logging::format_event(&EventType::Connected)
                        } else {
                            "🔄 Переподключились к пулу, продолжаем тест".to_string()
                        };
                        tracing::info!("{}", msg);
                        logging::emit_log(&app_handle, "info", msg);

                        // Mark as no longer first connection
                        is_first_connection = false;
                    }
                    Err(e) => {
                        tracing::debug!("Reconnection attempt failed: {}", e);
                        // Will retry on next loop iteration
                    }
                }
            }
        }

        // Cleanup: disconnect client
        if client.is_connected() {
            tracing::info!("Disconnecting from pool");
            let _ = client.disconnect().await;
        }

        tracing::info!(
            "Test completed for session {}, collected {} measurements",
            session_id,
            measurement_count
        );
    })
}
