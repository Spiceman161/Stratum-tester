//! Multi-Pool Testing Infrastructure
//!
//! This module contains all components for managing multiple concurrent
//! pool tests with shared resources and optimized performance.
//!
//! # Architecture
//!
//! ```text
//! ┌─────────────────────────────────────────────────────────────────┐
//! │                    Multi-Pool Test Manager                      │
//! ├─────────────────────────────────────────────────────────────────┤
//! │                                                                  │
//! │  ┌──────────────────────────────────────────────────────────┐   │
//! │  │                    Shared Services                        │   │
//! │  │  ┌─────────────────┐  ┌─────────────────┐  ┌───────────┐ │   │
//! │  │  │  ICMP Pinger    │  │  UI Batcher     │  │  Memory   │ │   │
//! │  │  │  (single socket)│  │  (500ms batch)  │  │  Manager  │ │   │
//! │  │  └─────────────────┘  └─────────────────┘  └───────────┘ │   │
//! │  └──────────────────────────────────────────────────────────┘   │
//! │                                                                  │
//! │  ┌──────────────────────────────────────────────────────────┐   │
//! │  │                Tokio Async Runtime                        │   │
//! │  │  ┌──────┐ ┌──────┐ ┌──────┐        ┌──────┐             │   │
//! │  │  │Test 1│ │Test 2│ │Test 3│  ...   │Test10│             │   │
//! │  │  └──────┘ └──────┘ └──────┘        └──────┘             │   │
//! │  └──────────────────────────────────────────────────────────┘   │
//! │                                                                  │
//! └─────────────────────────────────────────────────────────────────┘
//! ```
//!
//! # Components
//!
//! - **SharedIcmpPinger**: Single raw socket multiplexed across all tests
//! - **UiBatcher**: Batches UI updates (500ms) to prevent UI lag
//! - **MemoryManager**: Adaptive downsampling for long-duration tests
//! - **MultiTestManager**: Orchestrator for all multi-pool operations
//!
//! # PRD References
//!
//! - Section 3.8: Multi-Pool Testing (F8.1-F8.8)
//! - Section 5.1: Data Models (ComparativeReport, etc.)
//! - Section 5.2: Tauri Commands (add_test, start_all_tests, etc.)
//!
//! # Usage Example
//!
//! ```rust,no_run
//! use stratum_test::multi::MultiTestManager;
//! use stratum_test::models::ConnectionConfig;
//!
//! async fn example(app_handle: tauri::AppHandle) -> Result<(), String> {
//!     // Create manager
//!     let manager = MultiTestManager::new(app_handle, 10).await?;
//!
//!     // Add tests
//!     let config1 = ConnectionConfig { /* ... */ };
//!     let test_id1 = manager.add_test(config1).await?;
//!
//!     let config2 = ConnectionConfig { /* ... */ };
//!     let test_id2 = manager.add_test(config2).await?;
//!
//!     // Start all tests
//!     let started = manager.start_all_tests().await?;
//!
//!     // Get comparison table
//!     let table = manager.get_comparison_table().await?;
//!
//!     // Get comparative report (after completion)
//!     let report = manager.get_comparative_report().await?;
//!
//!     Ok(())
//! }
//! ```

// Re-export all public types
pub use batcher::UiBatcher;
pub use manager::MultiTestManager;
pub use memory::MemoryManager;
pub use pinger::SharedIcmpPinger;
pub use tcp_ping::tcp_ping;

mod batcher;
mod manager;
mod memory;
mod pinger;
mod tcp_ping;
