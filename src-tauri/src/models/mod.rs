/// Data models for StratumTester application
///
/// This module contains all core data structures used throughout the application,
/// including configuration, session state, measurements, and reports.
///
/// All models are designed to be serializable for Tauri IPC communication.
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

// Re-export all types
pub use config::*;
pub use event::*;
pub use measurement::*;
pub use multi::*;
pub use rating::*;
pub use report::*;
pub use server::*;
pub use session::*;

mod config;
mod event;
mod measurement;
mod multi;
mod rating;
mod report;
mod server;
mod session;

/// Standard error type for model validation and operations
#[derive(Error, Debug)]
pub enum ModelError {
    #[error("Invalid pool address: {0}")]
    InvalidPoolAddress(String),

    #[error("Invalid port: {0}")]
    InvalidPort(u16),

    #[error("Invalid worker name: {0}")]
    InvalidWorker(String),

    #[error("Invalid password: {0}")]
    InvalidPassword(String),

    #[error("Invalid duration: {0}")]
    InvalidDuration(String),

    #[allow(dead_code)]
    #[error("Session not active")]
    SessionNotActive,

    #[error("Insufficient data for report generation")]
    InsufficientData,
}

pub type ModelResult<T> = std::result::Result<T, ModelError>;

#[cfg(test)]
mod tests;
