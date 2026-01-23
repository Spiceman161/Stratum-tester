//! Multi-Pool Test Manager
//!
//! This module implements the orchestration layer for managing multiple
//! concurrent pool tests with shared resources.
//!
//! PRD Section 3.8 - Multi-Pool Testing (F8.1-F8.8)

use crate::logging;
use crate::models::{
    ComparativeReport, ComparisonTableRow, ConnectionConfig, EventType, LatencyMeasurement, Rating,
    SessionStatus, TestLimits, TestSession,
};
use crate::multi::{tcp_ping, MemoryManager, SharedIcmpPinger, UiBatcher};
use crate::stratum::{v1::StratumV1Client, StratumClient};
use dashmap::DashMap;
use std::net::IpAddr;
use std::sync::Arc;
use std::time::Duration;
use tauri::AppHandle;
use uuid::Uuid;

/// Multi-Pool Test Manager
///
/// Central orchestrator for managing up to 10 concurrent pool tests.
/// Coordinates shared services (ICMP pinger, UI batcher, memory manager).
///
/// Architecture:
/// - DashMap for thread-safe test storage
/// - Arc-wrapped shared services
/// - Tokio async runtime for concurrent execution
///
/// PRD Section 3.8 - F8.1-F8.3
#[derive(Clone)]
pub struct MultiTestManager {
    /// Active test sessions: test_id -> TestSession
    tests: Arc<DashMap<Uuid, TestSession>>,

    /// Running test tasks: test_id -> JoinHandle
    tasks: Arc<DashMap<Uuid, tokio::task::JoinHandle<()>>>,

    /// Shared ICMP pinger (single socket for all tests)
    /// None if ICMP is unavailable (no privileges or blocked)
    shared_pinger: Option<Arc<SharedIcmpPinger>>,

    /// UI update batcher (500ms batching)
    ui_batcher: Arc<UiBatcher>,

    /// Memory manager (adaptive downsampling)
    memory_manager: Arc<MemoryManager>,

    /// Tauri app handle for UI event emissions (logging)
    app_handle: AppHandle,

    /// Maximum concurrent tests (default: 10)
    max_concurrent_tests: usize,
}

impl MultiTestManager {
    /// Create a new multi-test manager
    ///
    /// # Arguments
    /// * `app_handle` - Tauri app handle for UI events
    /// * `max_concurrent_tests` - Maximum allowed concurrent tests (default: 10)
    ///
    /// # Returns
    /// MultiTestManager instance or error if initialization fails
    ///
    /// # Errors
    /// - ICMP socket creation failure (may fall back to TCP ping)
    pub async fn new(app_handle: AppHandle, max_concurrent_tests: usize) -> Result<Self, String> {
        // Create shared services
        let ui_batcher = UiBatcher::default();
        let memory_manager = MemoryManager::default();

        // Try to create ICMP pinger (may fail on Linux without privileges)
        let shared_pinger = match SharedIcmpPinger::new().await {
            Ok(pinger) => {
                tracing::info!("✅ ICMP pinger initialized successfully");
                let pinger_arc = Arc::new(pinger);

                // Start background receive loop
                let pinger_clone = Arc::clone(&pinger_arc);
                tokio::spawn(pinger_clone.receive_loop());

                Some(pinger_arc)
            }
            Err(e) => {
                tracing::warn!("⚠️ ICMP pinger unavailable, will use TCP fallback: {}", e);
                eprintln!(
                    "⚠️ ICMP ping unavailable (will use TCP connect time as fallback): {}",
                    e
                );
                None
            }
        };

        // Start UI batcher background task
        let ui_batcher_clone = Arc::new(ui_batcher.clone());
        tokio::spawn(ui_batcher_clone.flush_loop(app_handle.clone()));

        Ok(Self {
            tests: Arc::new(DashMap::new()),
            tasks: Arc::new(DashMap::new()),
            shared_pinger,
            ui_batcher: Arc::new(ui_batcher),
            memory_manager: Arc::new(memory_manager),
            app_handle,
            max_concurrent_tests,
        })
    }

    /// Create manager with default settings (10 max tests)
    pub async fn default(app_handle: AppHandle) -> Result<Self, String> {
        Self::new(app_handle, 10).await
    }

    /// Add a new test to the manager (does not start it)
    ///
    /// PRD Section 3.8 - F8.1 (Добавление до 10 тестов одновременно)
    ///
    /// # Arguments
    /// * `config` - Connection configuration for the test
    ///
    /// # Returns
    /// Test session ID or error if limit reached
    ///
    /// # Errors
    /// - Maximum test limit reached (10 tests)
    /// - Invalid configuration
    pub async fn add_test(&self, config: ConnectionConfig) -> Result<Uuid, String> {
        // Check test limit
        if self.tests.len() >= self.max_concurrent_tests {
            return Err(format!(
                "Maximum test limit reached ({} tests)",
                self.max_concurrent_tests
            ));
        }

        // Validate configuration
        config.validate().map_err(|e| e.to_string())?;

        // Create new test session
        let session = TestSession::new(config);
        let test_id = session.id;

        // Add to tests map
        self.tests.insert(test_id, session);

        Ok(test_id)
    }

    /// Remove a test from the manager
    ///
    /// PRD Section 3.8 - F8.1
    ///
    /// # Arguments
    /// * `test_id` - ID of test to remove
    ///
    /// # Returns
    /// Ok(()) or error if test not found or still running
    ///
    /// # Errors
    /// - Test not found
    /// - Test still running (must stop first)
    pub async fn remove_test(&self, test_id: Uuid) -> Result<(), String> {
        // Check if test exists
        let session = self.tests.get(&test_id).ok_or("Test not found")?;

        // Check if test is running
        if session.status == SessionStatus::Running {
            return Err("Cannot remove running test. Stop it first.".to_string());
        }

        drop(session); // Release read lock

        // Remove test
        self.tests.remove(&test_id);

        // Clean up task handle (if any)
        if let Some((_, handle)) = self.tasks.remove(&test_id) {
            handle.abort();
        }

        Ok(())
    }

    /// Start all tests simultaneously
    ///
    /// PRD Section 3.8 - F8.3 (Групповой запуск всех тестов)
    ///
    /// # Returns
    /// Vec of started test IDs or error
    ///
    /// # Errors
    /// - No tests to start
    /// - Internal error starting tests
    pub async fn start_all_tests(&self) -> Result<Vec<Uuid>, String> {
        let test_ids: Vec<Uuid> = self.tests.iter().map(|entry| *entry.key()).collect();

        if test_ids.is_empty() {
            return Err("No tests to start".to_string());
        }

        // Start each test
        for test_id in &test_ids {
            if let Some(mut session) = self.tests.get_mut(test_id) {
                session.status = SessionStatus::Running;
                session.start_time = chrono::Utc::now();
            }

            // Spawn test execution task
            let test_id = *test_id;
            let tests = Arc::clone(&self.tests);
            let shared_pinger = self.shared_pinger.clone(); // Clone Option<Arc<...>>
            let ui_batcher = Arc::clone(&self.ui_batcher);
            let app_handle = self.app_handle.clone();

            let handle = tokio::spawn(async move {
                Self::run_test_loop(test_id, tests, shared_pinger, ui_batcher, app_handle).await;
            });

            self.tasks.insert(test_id, handle);
        }

        Ok(test_ids)
    }

    /// Stop all tests simultaneously
    ///
    /// PRD Section 3.8 - F8.3 (Групповой остановка всех тестов)
    ///
    /// # Returns
    /// Ok(()) or error
    pub async fn stop_all_tests(&self) -> Result<(), String> {
        for mut entry in self.tests.iter_mut() {
            let session = entry.value_mut();
            if session.status == SessionStatus::Running {
                session.status = SessionStatus::Completed;
                session.end_time = Some(chrono::Utc::now());
            }
        }

        // Cancel all running test tasks
        let task_ids: Vec<Uuid> = self.tasks.iter().map(|entry| *entry.key()).collect();
        for task_id in task_ids {
            if let Some((_, handle)) = self.tasks.remove(&task_id) {
                handle.abort();
            }
        }

        Ok(())
    }

    /// Get comparison table data (for UI)
    ///
    /// PRD Section 3.8 - F8.4 (Сводная таблица сравнения в реальном времени)
    ///
    /// # Returns
    /// Vec of comparison table rows for all tests
    pub async fn get_comparison_table(&self) -> Result<Vec<ComparisonTableRow>, String> {
        let mut rows = Vec::new();

        for entry in self.tests.iter() {
            let session = entry.value();
            let row = self.build_comparison_row(session);
            rows.push(row);
        }

        // Sort by rank (best first)
        // Use unwrap_or(Ordering::Equal) to handle potential NaN values safely
        rows.sort_by(|a, b| {
            b.avg_ping_ms
                .partial_cmp(&a.avg_ping_ms)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        Ok(rows)
    }

    /// Build comparison table row from test session
    fn build_comparison_row(&self, session: &TestSession) -> ComparisonTableRow {
        // Calculate aggregated metrics
        let ping_measurements: Vec<f64> = session
            .measurements
            .iter()
            .filter_map(|m| m.icmp_ping_ms)
            .collect();

        let stratum_measurements: Vec<f64> = session
            .measurements
            .iter()
            .filter_map(|m| m.stratum_latency_ms)
            .collect();

        let avg_ping_ms = if !ping_measurements.is_empty() {
            ping_measurements.iter().sum::<f64>() / ping_measurements.len() as f64
        } else {
            0.0
        };

        let avg_stratum_ms = if !stratum_measurements.is_empty() {
            stratum_measurements.iter().sum::<f64>() / stratum_measurements.len() as f64
        } else {
            0.0
        };

        let avg_server_ms = if avg_stratum_ms > avg_ping_ms {
            avg_stratum_ms - avg_ping_ms
        } else {
            0.0
        };

        // Get current (latest) measurements
        let latest = session.measurements.last();
        let current_ping_ms = latest.and_then(|m| m.icmp_ping_ms);
        let current_stratum_ms = latest.and_then(|m| m.stratum_latency_ms);
        let current_server_ms = latest.and_then(|m| m.server_processing_time());

        // Calculate ratings (use Unknown if no data available)
        let ping_rating = if ping_measurements.is_empty() {
            Rating::Unknown
        } else {
            Rating::from_latency(avg_ping_ms)
        };

        let stratum_rating = if stratum_measurements.is_empty() {
            Rating::Unknown
        } else {
            Rating::from_latency(avg_stratum_ms)
        };

        let server_rating = if ping_measurements.is_empty() || stratum_measurements.is_empty() {
            Rating::Unknown
        } else {
            Rating::from_server_processing(avg_server_ms)
        };

        // Calculate uptime from actual measurements
        let uptime_percent = Self::calculate_uptime(session);

        // Count network errors (only Disconnected events with classifications that affect rating)
        let network_errors = session
            .events
            .iter()
            .filter(|e| {
                if let crate::models::EventType::Disconnected { classification } = &e.event_type {
                    classification.affects_rating()
                } else {
                    false
                }
            })
            .count() as u32;

        ComparisonTableRow {
            test_id: session.id,
            pool_address: session.config.pool_address.clone(),
            port: session.config.port,
            status: session.status.clone(),
            current_ping_ms,
            current_stratum_ms,
            current_server_ms,
            avg_ping_ms,
            avg_stratum_ms,
            avg_server_ms,
            ping_rating,
            stratum_rating,
            server_rating,
            uptime_percent,
            network_errors,
        }
    }

    /// Get comparative report (after tests complete)
    ///
    /// PRD Section 3.8 - F8.5 (Comparative Report с рейтингом пулов)
    ///
    /// # Returns
    /// Comparative report with ranking and recommendations
    ///
    /// # Errors
    /// - No completed tests
    /// - Tests still running
    pub async fn get_comparative_report(&self) -> Result<ComparativeReport, String> {
        // Collect all test reports
        let mut pool_reports = Vec::new();

        for entry in self.tests.iter() {
            let session = entry.value();

            // Skip running tests
            if session.status == SessionStatus::Running {
                continue;
            }

            // Generate report for this test
            let report = session
                .generate_report()
                .map_err(|e| format!("Failed to generate report: {}", e))?;

            pool_reports.push(report);
        }

        if pool_reports.is_empty() {
            return Err("No completed tests to compare".to_string());
        }

        // Get test date range
        let test_date = pool_reports
            .first()
            .map(|r| r.start_time)
            .unwrap_or_else(chrono::Utc::now);

        let duration = pool_reports
            .first()
            .map(|r| r.end_time - r.start_time)
            .unwrap_or_else(chrono::Duration::zero);

        // Create comparative report
        let report = ComparativeReport::from_reports(pool_reports, test_date, duration);

        Ok(report)
    }

    /// Get test limits and resource usage
    ///
    /// PRD Section 3.8 - get_test_limits() command
    ///
    /// # Returns
    /// TestLimits with current resource usage
    pub async fn get_test_limits(&self) -> Result<TestLimits, String> {
        let current_tests = self.tests.len();

        // Calculate memory usage
        let avg_measurements = if current_tests > 0 {
            let total_measurements: usize = self
                .tests
                .iter()
                .map(|entry| entry.value().measurements.len())
                .sum();
            total_measurements / current_tests
        } else {
            0
        };

        let memory_used_mb =
            self.memory_manager
                .estimate_memory_mb(current_tests * avg_measurements) as usize;

        Ok(TestLimits {
            current_tests,
            max_tests: self.max_concurrent_tests,
            memory_used_mb,
            memory_limit_mb: 512,
        })
    }

    /// Get number of active tests
    pub fn test_count(&self) -> usize {
        self.tests.len()
    }

    /// Check if can add more tests
    pub fn can_add_test(&self) -> bool {
        self.tests.len() < self.max_concurrent_tests
    }

    /// Test execution loop (runs in background task)
    ///
    /// This is spawned for each test and runs until:
    /// - Test duration expires
    /// - Test is stopped manually
    /// - Task is cancelled
    ///
    /// # Architecture
    /// - Runs every 1 second
    /// - Performs ICMP ping via shared pinger
    /// - Records measurements
    /// - Submits UI updates via batcher
    ///
    /// # Arguments
    /// * `test_id` - ID of test to run
    /// * `tests` - Shared test storage
    /// * `shared_pinger` - Shared ICMP pinger (None if unavailable, will use TCP fallback)
    /// * `ui_batcher` - UI update batcher
    /// * `app_handle` - Tauri app handle for UI event emissions (logging)
    async fn run_test_loop(
        test_id: Uuid,
        tests: Arc<DashMap<Uuid, TestSession>>,
        shared_pinger: Option<Arc<SharedIcmpPinger>>,
        ui_batcher: Arc<UiBatcher>,
        app_handle: AppHandle,
    ) {
        let mut interval = tokio::time::interval(Duration::from_secs(1));

        // Get config and create Stratum client
        let config = {
            let session = match tests.get(&test_id) {
                Some(s) => s,
                None => {
                    tracing::error!("Multi-pool test {} session not found, aborting", test_id);
                    return; // Session removed
                }
            };
            session.config.clone()
        };

        tracing::info!(
            "Multi-pool test {} starting for {}:{} (protocol: {:?})",
            test_id,
            config.pool_address,
            config.port,
            config.protocol
        );

        // Create Stratum V1 client
        let mut stratum_client = StratumV1Client::new(config.clone());

        // Try to connect to Stratum pool and measure connection latency
        let mut connection_active = false;
        let mut last_stratum_latency: Option<f64> = None;

        let connect_start = tokio::time::Instant::now();
        match stratum_client.connect().await {
            Ok(()) => {
                let connect_duration = connect_start.elapsed().as_secs_f64() * 1000.0;
                connection_active = true;
                last_stratum_latency = Some(connect_duration);

                // Log to file
                tracing::info!(
                    "✅ Multi-pool test {} connected to {} (latency: {:.1}ms)",
                    test_id,
                    config.pool_address,
                    connect_duration
                );

                // Emit to UI with Russian jargon
                let msg = logging::format_event(&EventType::Connected);
                logging::emit_log(&app_handle, "info", msg);
            }
            Err(e) => {
                // Log to file
                tracing::warn!(
                    "❌ Multi-pool test {} failed to connect to {}: {}",
                    test_id,
                    config.pool_address,
                    e
                );

                // Emit to UI
                let msg = format!(
                    "❌ Не удалось подключиться к пулу {}: {}",
                    config.pool_address, e
                );
                logging::emit_log(&app_handle, "error", msg);
            }
        }

        loop {
            interval.tick().await;

            // Get session config and start time
            let start_time = {
                let session = match tests.get(&test_id) {
                    Some(s) => s,
                    None => break, // Session removed
                };

                if session.status != SessionStatus::Running {
                    break; // Test stopped
                }

                session.start_time
            };

            // Check test duration
            let duration_secs = (chrono::Utc::now() - start_time).num_seconds();
            if duration_secs >= config.test_duration_secs as i64 {
                // Stop test
                if let Some(mut session) = tests.get_mut(&test_id) {
                    session.status = SessionStatus::Completed;
                    session.end_time = Some(chrono::Utc::now());
                }
                break;
            }

            // Parse pool address to IP (for ICMP ping)
            // Supports both direct IP addresses and hostnames (async DNS resolution)
            let target: IpAddr = match config.pool_address.parse() {
                Ok(ip) => ip,
                Err(_) => {
                    // Not a direct IP - try DNS resolution
                    match tokio::net::lookup_host(format!(
                        "{}:{}",
                        config.pool_address, config.port
                    ))
                    .await
                    {
                        Ok(mut addrs) => {
                            match addrs.next() {
                                Some(addr) => addr.ip(),
                                None => continue, // DNS resolution returned no addresses
                            }
                        }
                        Err(_) => continue, // DNS resolution failed
                    }
                }
            };

            // Perform ping (ICMP if available, TCP fallback otherwise)
            let icmp_ping_ms = match &shared_pinger {
                Some(pinger) => {
                    // ICMP ping available
                    match pinger.ping(target).await {
                        Ok(rtt) => Some(rtt.as_secs_f64() * 1000.0),
                        Err(_) => None,
                    }
                }
                None => {
                    // ICMP not available - use TCP fallback
                    match tcp_ping(target, config.port).await {
                        Ok(rtt) => Some(rtt.as_secs_f64() * 1000.0),
                        Err(_) => None,
                    }
                }
            };

            // Use stored Stratum latency (measured during connect)
            // Check if connection is still active by verifying is_connected()
            let stratum_latency_ms = if connection_active {
                if stratum_client.is_connected() {
                    // Connection still active, use stored latency
                    last_stratum_latency
                } else {
                    // Connection lost, try to reconnect
                    tracing::warn!("❌ Multi-pool test {} lost connection", test_id);
                    connection_active = false;

                    // Emit disconnection event to UI
                    let msg = format!("🔴 Облом с подключением к пулу {}", config.pool_address);
                    logging::emit_log(&app_handle, "warn", msg);

                    // Try to reconnect
                    tracing::info!("Multi-pool test {} attempting reconnect...", test_id);

                    // Emit reconnecting event to UI
                    let msg = logging::format_event(&EventType::Reconnecting);
                    logging::emit_log(&app_handle, "info", msg);

                    let reconnect_start = tokio::time::Instant::now();
                    match stratum_client.connect().await {
                        Ok(()) => {
                            let reconnect_duration =
                                reconnect_start.elapsed().as_secs_f64() * 1000.0;
                            connection_active = true;
                            last_stratum_latency = Some(reconnect_duration);

                            // Log to file
                            tracing::info!(
                                "✅ Multi-pool test {} reconnected to {} (latency: {:.1}ms)",
                                test_id,
                                config.pool_address,
                                reconnect_duration
                            );

                            // Emit to UI
                            let msg = logging::format_event(&EventType::Connected);
                            logging::emit_log(&app_handle, "info", msg);

                            last_stratum_latency
                        }
                        Err(reconnect_err) => {
                            // Log to file
                            tracing::warn!(
                                "❌ Multi-pool test {} reconnect failed: {}",
                                test_id,
                                reconnect_err
                            );

                            // Emit to UI
                            let msg = format!("❌ Переподключение не удалось: {}", reconnect_err);
                            logging::emit_log(&app_handle, "error", msg);

                            None
                        }
                    }
                }
            } else {
                // Try to reconnect if not connected
                let reconnect_start = tokio::time::Instant::now();
                match stratum_client.connect().await {
                    Ok(()) => {
                        let reconnect_duration = reconnect_start.elapsed().as_secs_f64() * 1000.0;
                        connection_active = true;
                        last_stratum_latency = Some(reconnect_duration);

                        // Log to file
                        tracing::info!(
                            "✅ Multi-pool test {} reconnected to {} (latency: {:.1}ms)",
                            test_id,
                            config.pool_address,
                            reconnect_duration
                        );

                        // Emit to UI
                        let msg = logging::format_event(&EventType::Connected);
                        logging::emit_log(&app_handle, "info", msg);

                        last_stratum_latency
                    }
                    Err(e) => {
                        // Log to file
                        tracing::warn!("❌ Multi-pool test {} reconnect failed: {}", test_id, e);

                        // Emit to UI (only once every few attempts to avoid spam)
                        // Note: This could be enhanced with throttling in the future

                        None
                    }
                }
            };

            // Create measurement
            let measurement = LatencyMeasurement {
                timestamp: chrono::Utc::now(),
                icmp_ping_ms,
                stratum_latency_ms,
                connection_active,
            };

            // Update session measurements
            if let Some(mut session) = tests.get_mut(&test_id) {
                session.measurements.push(measurement);
            }

            // Build comparison row and submit to UI batcher
            if let Some(session) = tests.get(&test_id) {
                let row = Self::build_comparison_row_static(&session);
                ui_batcher.submit_update(test_id, row);
            }
        }

        // Disconnect on exit
        let _ = stratum_client.disconnect().await;
    }

    /// Calculate actual uptime percentage from measurements
    ///
    /// Uptime = (successful measurements / total measurements) * 100
    /// A measurement is "successful" if it has ICMP ping data
    fn calculate_uptime(session: &TestSession) -> f64 {
        if session.measurements.is_empty() {
            return 100.0; // No data yet - assume healthy
        }

        let total = session.measurements.len();
        let successful = session
            .measurements
            .iter()
            .filter(|m| m.icmp_ping_ms.is_some())
            .count();

        (successful as f64 / total as f64) * 100.0
    }

    /// Build comparison row (static helper for run_test_loop)
    fn build_comparison_row_static(session: &TestSession) -> ComparisonTableRow {
        // Calculate aggregated metrics
        let ping_measurements: Vec<f64> = session
            .measurements
            .iter()
            .filter_map(|m| m.icmp_ping_ms)
            .collect();

        let stratum_measurements: Vec<f64> = session
            .measurements
            .iter()
            .filter_map(|m| m.stratum_latency_ms)
            .collect();

        let avg_ping_ms = if !ping_measurements.is_empty() {
            ping_measurements.iter().sum::<f64>() / ping_measurements.len() as f64
        } else {
            0.0
        };

        let avg_stratum_ms = if !stratum_measurements.is_empty() {
            stratum_measurements.iter().sum::<f64>() / stratum_measurements.len() as f64
        } else {
            0.0
        };

        let avg_server_ms = if avg_stratum_ms > avg_ping_ms {
            avg_stratum_ms - avg_ping_ms
        } else {
            0.0
        };

        // Get current (latest) measurements
        let latest = session.measurements.last();
        let current_ping_ms = latest.and_then(|m| m.icmp_ping_ms);
        let current_stratum_ms = latest.and_then(|m| m.stratum_latency_ms);
        let current_server_ms = latest.and_then(|m| m.server_processing_time());

        // Calculate ratings (use Unknown if no data available)
        let ping_rating = if ping_measurements.is_empty() {
            Rating::Unknown
        } else {
            Rating::from_latency(avg_ping_ms)
        };

        let stratum_rating = if stratum_measurements.is_empty() {
            Rating::Unknown
        } else {
            Rating::from_latency(avg_stratum_ms)
        };

        let server_rating = if ping_measurements.is_empty() || stratum_measurements.is_empty() {
            Rating::Unknown
        } else {
            Rating::from_server_processing(avg_server_ms)
        };

        // Calculate uptime from actual measurements
        let uptime_percent = Self::calculate_uptime(session);

        // Count network errors (only Disconnected events with classifications that affect rating)
        let network_errors = session
            .events
            .iter()
            .filter(|e| {
                if let crate::models::EventType::Disconnected { classification } = &e.event_type {
                    classification.affects_rating()
                } else {
                    false
                }
            })
            .count() as u32;

        ComparisonTableRow {
            test_id: session.id,
            pool_address: session.config.pool_address.clone(),
            port: session.config.port,
            status: session.status.clone(),
            current_ping_ms,
            current_stratum_ms,
            current_server_ms,
            avg_ping_ms,
            avg_stratum_ms,
            avg_server_ms,
            ping_rating,
            stratum_rating,
            server_rating,
            uptime_percent,
            network_errors,
        }
    }
}

/* Tests are disabled - they require Tauri's mock infrastructure which needs special setup
   TODO: Re-enable with proper Tauri test setup

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::ProtocolVersion;

    // Tests removed - require tauri::test::mock_builder which is not available in CI
    // To re-enable: add feature "test" to Cargo.toml and uncomment
}
*/
