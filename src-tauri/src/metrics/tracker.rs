/// Latency tracker for collecting and analyzing measurements
#[allow(dead_code)]
pub struct LatencyTracker {
    measurements: Vec<f64>,
}

#[allow(dead_code)]
impl LatencyTracker {
    pub fn new() -> Self {
        Self {
            measurements: Vec::new(),
        }
    }

    /// Add a measurement
    pub fn add_measurement(&mut self, latency_ms: f64) {
        self.measurements.push(latency_ms);
    }

    /// Get minimum latency
    pub fn min(&self) -> Option<f64> {
        self.measurements
            .iter()
            .copied()
            .min_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal))
    }

    /// Get maximum latency
    pub fn max(&self) -> Option<f64> {
        self.measurements
            .iter()
            .copied()
            .max_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal))
    }

    /// Get average latency
    pub fn avg(&self) -> Option<f64> {
        if self.measurements.is_empty() {
            None
        } else {
            Some(self.measurements.iter().sum::<f64>() / self.measurements.len() as f64)
        }
    }

    /// Get jitter (standard deviation)
    pub fn jitter(&self) -> Option<f64> {
        if self.measurements.len() < 2 {
            None
        } else {
            let mean = self.avg()?;
            let variance = self
                .measurements
                .iter()
                .map(|v| (v - mean).powi(2))
                .sum::<f64>()
                / self.measurements.len() as f64;
            Some(variance.sqrt())
        }
    }
}

impl Default for LatencyTracker {
    fn default() -> Self {
        Self::new()
    }
}
