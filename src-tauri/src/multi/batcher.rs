//! UI Update Batcher for Multi-Pool Testing
//!
//! This module implements UI update batching to prevent performance
//! degradation when 10 tests emit updates every second (10 events/sec).
//!
//! Instead, all updates are collected and emitted in batches every 500ms.
//!
//! PRD Section 3.8 - F8.7 (UI throttling для производительности)

use parking_lot::Mutex;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;
use tauri::{AppHandle, Emitter};
use uuid::Uuid;

use crate::models::ComparisonTableRow;

/// UI Update Batcher
///
/// Collects metric updates from multiple test tasks and emits them
/// in batches to avoid overwhelming the WebView with individual events.
///
/// Architecture:
/// - Test tasks call submit_update() (non-blocking)
/// - Background flush_loop() runs every 500ms
/// - Emits single "batch-metrics-update" event with all pending updates
///
/// PRD Section 3.8 - F8.7
#[derive(Debug)]
pub struct UiBatcher {
    /// Pending updates: test_id -> latest metrics
    /// Uses parking_lot::Mutex for better performance than std::Mutex
    pending_updates: Arc<Mutex<HashMap<Uuid, ComparisonTableRow>>>,
    /// Batch interval (default: 500ms)
    update_interval: Duration,
}

impl UiBatcher {
    /// Create a new UI batcher
    ///
    /// # Arguments
    /// * `update_interval_ms` - Batch interval in milliseconds (default: 500)
    ///
    /// # Returns
    /// New UiBatcher instance
    pub fn new(update_interval_ms: u64) -> Self {
        Self {
            pending_updates: Arc::new(Mutex::new(HashMap::new())),
            update_interval: Duration::from_millis(update_interval_ms),
        }
    }

    /// Submit a metric update (called by test tasks)
    ///
    /// This method is non-blocking and thread-safe. Multiple test tasks
    /// can call it concurrently without coordination.
    ///
    /// # Arguments
    /// * `test_id` - Unique ID of the test session
    /// * `metrics` - Latest comparison table row metrics
    ///
    /// **Performance:** O(1) insertion, uses fast parking_lot Mutex
    pub fn submit_update(&self, test_id: Uuid, metrics: ComparisonTableRow) {
        let mut pending = self.pending_updates.lock();
        pending.insert(test_id, metrics);
    }

    /// Background task: flush loop
    ///
    /// Runs continuously, emitting batched updates to the UI every 500ms.
    ///
    /// Must be spawned as a background task:
    /// ```rust,no_run
    /// let batcher = UiBatcher::default();
    /// tokio::spawn(batcher.clone().flush_loop(app_handle));
    /// ```
    ///
    /// # Arguments
    /// * `app_handle` - Tauri app handle for emitting events
    ///
    /// **Important:** This loop never terminates, so it should be
    /// spawned in a separate task that can be cancelled when shutting down.
    pub async fn flush_loop(self: Arc<Self>, app_handle: AppHandle) {
        let mut interval = tokio::time::interval(self.update_interval);

        loop {
            interval.tick().await;

            // Drain all pending updates
            let updates: Vec<ComparisonTableRow> = {
                let mut pending = self.pending_updates.lock();
                pending.drain().map(|(_, metrics)| metrics).collect()
            };

            // Emit batch event if there are updates
            if !updates.is_empty() {
                if let Err(e) = app_handle.emit("batch-metrics-update", &updates) {
                    eprintln!("Failed to emit batch-metrics-update: {}", e);
                }
            }
        }
    }

    /// Get number of pending updates
    ///
    /// Useful for monitoring and debugging
    #[allow(dead_code)]
    pub fn pending_count(&self) -> usize {
        self.pending_updates.lock().len()
    }

    /// Clear all pending updates
    ///
    /// Used for cleanup when tests are stopped
    #[allow(dead_code)]
    pub fn clear(&self) {
        self.pending_updates.lock().clear();
    }
}

impl Clone for UiBatcher {
    fn clone(&self) -> Self {
        Self {
            pending_updates: Arc::clone(&self.pending_updates),
            update_interval: self.update_interval,
        }
    }
}

impl Default for UiBatcher {
    fn default() -> Self {
        Self::new(500)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{Rating, SessionStatus};

    fn create_test_row(test_id: Uuid) -> ComparisonTableRow {
        ComparisonTableRow {
            test_id,
            pool_address: "test.pool.com".to_string(),
            port: 3333,
            status: SessionStatus::Running,
            current_ping_ms: Some(50.0),
            current_stratum_ms: Some(60.0),
            current_server_ms: Some(10.0),
            avg_ping_ms: 50.0,
            avg_stratum_ms: 60.0,
            avg_server_ms: 10.0,
            ping_rating: Rating::Good,
            stratum_rating: Rating::Good,
            server_rating: Rating::Excellent,
            uptime_percent: 99.5,
            network_errors: 0,
        }
    }

    #[test]
    fn test_ui_batcher_creation() {
        let batcher = UiBatcher::new(500);
        assert_eq!(batcher.update_interval, Duration::from_millis(500));
        assert_eq!(batcher.pending_count(), 0);
    }

    #[test]
    fn test_ui_batcher_default() {
        let batcher = UiBatcher::default();
        assert_eq!(batcher.update_interval, Duration::from_millis(500));
    }

    #[test]
    fn test_submit_update() {
        let batcher = UiBatcher::default();
        let test_id = Uuid::new_v4();
        let row = create_test_row(test_id);

        batcher.submit_update(test_id, row);
        assert_eq!(batcher.pending_count(), 1);
    }

    #[test]
    fn test_submit_multiple_updates() {
        let batcher = UiBatcher::default();
        let id1 = Uuid::new_v4();
        let id2 = Uuid::new_v4();
        let id3 = Uuid::new_v4();

        batcher.submit_update(id1, create_test_row(id1));
        batcher.submit_update(id2, create_test_row(id2));
        batcher.submit_update(id3, create_test_row(id3));

        assert_eq!(batcher.pending_count(), 3);
    }

    #[test]
    fn test_submit_update_replaces_existing() {
        let batcher = UiBatcher::default();
        let test_id = Uuid::new_v4();

        // Submit twice with same ID
        batcher.submit_update(test_id, create_test_row(test_id));
        batcher.submit_update(test_id, create_test_row(test_id));

        // Should only have 1 entry (latest replaces previous)
        assert_eq!(batcher.pending_count(), 1);
    }

    #[test]
    fn test_clear() {
        let batcher = UiBatcher::default();
        let id1 = Uuid::new_v4();
        let id2 = Uuid::new_v4();

        batcher.submit_update(id1, create_test_row(id1));
        batcher.submit_update(id2, create_test_row(id2));
        assert_eq!(batcher.pending_count(), 2);

        batcher.clear();
        assert_eq!(batcher.pending_count(), 0);
    }

    #[test]
    fn test_clone_preserves_state() {
        let batcher = UiBatcher::default();
        let test_id = Uuid::new_v4();

        batcher.submit_update(test_id, create_test_row(test_id));

        let cloned = batcher.clone();

        // Both should see the same pending count
        assert_eq!(cloned.pending_count(), 1);

        // Clear on clone should affect original
        cloned.clear();
        assert_eq!(batcher.pending_count(), 0);
    }

    #[test]
    fn test_concurrent_submit() {
        use std::thread;

        let batcher = Arc::new(UiBatcher::default());
        let mut handles = vec![];

        // Spawn 10 threads, each submitting 100 updates
        for _i in 0..10 {
            let batcher_clone = Arc::clone(&batcher);
            let handle = thread::spawn(move || {
                for _ in 0..100 {
                    let test_id = Uuid::new_v4();
                    batcher_clone.submit_update(test_id, create_test_row(test_id));
                }
            });
            handles.push(handle);
        }

        // Wait for all threads
        for handle in handles {
            handle.join().unwrap();
        }

        // Should have 1000 updates
        assert_eq!(batcher.pending_count(), 1000);
    }
}
