/// StratumTester library crate
///
/// This library provides core functionality for testing mining pool connections
/// without GPU load. It emulates Stratum V1/V2 clients and measures network
/// and application-level latency.
pub mod logging;
pub mod metrics;
pub mod models;
pub mod multi;
pub mod report;
pub mod stratum;
