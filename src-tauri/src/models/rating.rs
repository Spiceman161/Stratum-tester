/// Quality ratings for connection metrics
///
/// Based on PRD Section 3.2 threshold values
use super::*;

/// Quality rating enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Rating {
    /// Unknown - no data available yet
    Unknown,
    /// Excellent quality
    Excellent,
    /// Good quality
    Good,
    /// Acceptable quality
    Acceptable,
    /// Poor quality
    Poor,
}

impl Rating {
    /// Get rating from latency value (in milliseconds)
    ///
    /// Thresholds from PRD Section 3.2:
    /// - Excellent: < 50ms
    /// - Good: 50-100ms
    /// - Acceptable: 100-200ms
    /// - Poor: > 200ms
    pub fn from_latency(latency_ms: f64) -> Self {
        if latency_ms < 50.0 {
            Rating::Excellent
        } else if latency_ms < 100.0 {
            Rating::Good
        } else if latency_ms < 200.0 {
            Rating::Acceptable
        } else {
            Rating::Poor
        }
    }

    /// Get rating from packet loss percentage
    ///
    /// Thresholds from PRD Section 3.2:
    /// - Excellent: 0%
    /// - Good: < 0.5%
    /// - Acceptable: 0.5-1%
    /// - Poor: > 1%
    pub fn from_packet_loss(loss_percent: f64) -> Self {
        if loss_percent == 0.0 {
            Rating::Excellent
        } else if loss_percent < 0.5 {
            Rating::Good
        } else if loss_percent < 1.0 {
            Rating::Acceptable
        } else {
            Rating::Poor
        }
    }

    /// Get rating from jitter value (in milliseconds)
    ///
    /// Thresholds from PRD Section 3.2:
    /// - Excellent: < 10ms
    /// - Good: 10-20ms
    /// - Acceptable: 20-50ms
    /// - Poor: > 50ms
    pub fn from_jitter(jitter_ms: f64) -> Self {
        if jitter_ms < 10.0 {
            Rating::Excellent
        } else if jitter_ms < 20.0 {
            Rating::Good
        } else if jitter_ms < 50.0 {
            Rating::Acceptable
        } else {
            Rating::Poor
        }
    }

    /// Get rating from uptime percentage
    ///
    /// Thresholds from PRD Section 3.2:
    /// - Excellent: > 99.9%
    /// - Good: 99-99.9%
    /// - Acceptable: 95-99%
    /// - Poor: < 95%
    pub fn from_uptime(uptime_percent: f64) -> Self {
        if uptime_percent > 99.9 {
            Rating::Excellent
        } else if uptime_percent >= 99.0 {
            Rating::Good
        } else if uptime_percent >= 95.0 {
            Rating::Acceptable
        } else {
            Rating::Poor
        }
    }

    /// Get rating from server processing time (in milliseconds)
    ///
    /// Thresholds from PRD Section 3.7:
    /// - Excellent: < 20ms
    /// - Good: 20-50ms
    /// - Acceptable: 50-100ms
    /// - Poor: > 100ms
    #[allow(dead_code)]
    pub fn from_server_processing(processing_ms: f64) -> Self {
        if processing_ms < 20.0 {
            Rating::Excellent
        } else if processing_ms < 50.0 {
            Rating::Good
        } else if processing_ms < 100.0 {
            Rating::Acceptable
        } else {
            Rating::Poor
        }
    }

    /// Get rating from overall score (0-100)
    pub fn from_score(score: u8) -> Self {
        if score >= 85 {
            Rating::Excellent
        } else if score >= 70 {
            Rating::Good
        } else if score >= 50 {
            Rating::Acceptable
        } else {
            Rating::Poor
        }
    }

    /// Convert rating to numeric score (0-100)
    pub fn to_score(self) -> u8 {
        match self {
            Rating::Unknown => 0,
            Rating::Excellent => 95,
            Rating::Good => 75,
            Rating::Acceptable => 55,
            Rating::Poor => 25,
        }
    }

    /// Get CSS color class name for this rating
    #[allow(dead_code)]
    pub fn css_class(&self) -> &'static str {
        match self {
            Rating::Unknown => "rating-unknown",
            Rating::Excellent => "rating-excellent",
            Rating::Good => "rating-good",
            Rating::Acceptable => "rating-acceptable",
            Rating::Poor => "rating-poor",
        }
    }

    /// Get color hex value for this rating
    #[allow(dead_code)]
    pub fn color(&self) -> &'static str {
        match self {
            Rating::Unknown => "#9ca3af",
            Rating::Excellent => "#22c55e",
            Rating::Good => "#84cc16",
            Rating::Acceptable => "#eab308",
            Rating::Poor => "#ef4444",
        }
    }

    /// Get display text for this rating
    pub fn as_str(&self) -> &'static str {
        match self {
            Rating::Unknown => "Unknown",
            Rating::Excellent => "Excellent",
            Rating::Good => "Good",
            Rating::Acceptable => "Acceptable",
            Rating::Poor => "Poor",
        }
    }
}

impl std::fmt::Display for Rating {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}
