/// Stratum protocol client implementations
///
/// This module provides implementations for:
/// - Stratum V1 (JSON-RPC over TCP)
/// - Stratum V2 (Binary protocol with Noise encryption)
///
/// Based on PRD Section 3.1
use crate::models::*;

#[cfg(test)]
mod tests;
pub mod v1;
pub mod v2;

/// Stratum client trait
#[allow(dead_code)]
#[async_trait::async_trait]
pub trait StratumClient: Send + Sync {
    /// Connect to the pool
    async fn connect(&mut self) -> Result<(), String>;

    /// Disconnect from the pool
    async fn disconnect(&mut self) -> Result<(), String>;

    /// Send authorization
    async fn authorize(&mut self, worker: &str, password: &str) -> Result<bool, String>;

    /// Measure current latency
    async fn measure_latency(&mut self) -> Result<f64, String>;

    /// Check if connected
    fn is_connected(&self) -> bool;
}

/// Create a Stratum client for given protocol version
#[allow(dead_code)]
pub fn create_client(config: ConnectionConfig) -> Box<dyn StratumClient> {
    match config.protocol {
        ProtocolVersion::StratumV1 => Box::new(v1::StratumV1Client::new(config)),
        ProtocolVersion::StratumV2 => Box::new(v2::StratumV2Client::new(config)),
    }
}
