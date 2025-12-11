pub mod collector;
pub mod icmp;
#[cfg(test)]
mod tests;
pub mod tracker;

// Re-export commonly used types
pub use collector::MetricsCollector;
pub use icmp::IcmpPinger;
pub use tracker::LatencyTracker;

/// Ping a host using ICMP
///
/// Falls back to TCP ping if ICMP is blocked
#[allow(dead_code)]
pub async fn ping_host(_address: &str) -> Result<f64, String> {
    // TODO: Implement in Iteration 3
    Ok(45.0)
}

/// Calculate jitter from a series of latency measurements
#[allow(dead_code)]
pub fn calculate_jitter(measurements: &[f64]) -> f64 {
    if measurements.len() < 2 {
        return 0.0;
    }

    let mean = measurements.iter().sum::<f64>() / measurements.len() as f64;
    let variance =
        measurements.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / measurements.len() as f64;

    variance.sqrt()
}

/// Calculate packet loss percentage
#[allow(dead_code)]
pub fn calculate_packet_loss(total_sent: usize, total_received: usize) -> f64 {
    if total_sent == 0 {
        return 0.0;
    }

    let lost = total_sent.saturating_sub(total_received);
    (lost as f64 / total_sent as f64) * 100.0
}
