/// PDF report generation using printpdf
///
/// Based on PRD Section 3.5
use super::*;
use printpdf::*;
use std::fs::File;
use std::io::BufWriter;

/// Export report as PDF
pub fn export_pdf(report: &TestReport, path: &str) -> Result<(), String> {
    // Create PDF document (A4 size)
    let (doc, page1, layer1) = PdfDocument::new(
        "StratumTester Report",
        Mm(210.0), // A4 width
        Mm(297.0), // A4 height
        "Layer 1",
    );

    // Try loading fonts with fallback chain (Courier -> Helvetica -> Times)
    let font = doc
        .add_builtin_font(BuiltinFont::Courier)
        .or_else(|_| doc.add_builtin_font(BuiltinFont::Helvetica))
        .or_else(|_| doc.add_builtin_font(BuiltinFont::TimesRoman))
        .map_err(|e| format!("Failed to load any font: {}", e))?;

    let current_layer = doc.get_page(page1).get_layer(layer1);

    // Starting Y position (from top)
    let mut y_pos = 280.0;
    let line_height = 5.0;
    let left_margin = 15.0;

    // Helper function to add text line
    let add_line = |layer: &PdfLayerReference,
                    font: &IndirectFontRef,
                    text: &str,
                    size: f32,
                    y: f32,
                    x: f32|
     -> f32 {
        layer.use_text(text, size, Mm(x), Mm(y), font);
        y - line_height
    };

    // Title
    y_pos = add_line(
        &current_layer,
        &font,
        "StratumTester REPORT",
        16.0,
        y_pos,
        left_margin,
    );
    y_pos -= line_height;

    // Test Info
    y_pos = add_line(
        &current_layer,
        &font,
        &format!(
            "Test Date: {} - {}",
            report.start_time.format("%Y-%m-%d %H:%M:%S"),
            report.end_time.format("%Y-%m-%d %H:%M:%S")
        ),
        10.0,
        y_pos,
        left_margin,
    );

    y_pos = add_line(
        &current_layer,
        &font,
        &format!("Pool: {}", report.pool_connection_string()),
        10.0,
        y_pos,
        left_margin,
    );

    y_pos = add_line(
        &current_layer,
        &font,
        &format!("Worker: {}", report.config.worker),
        10.0,
        y_pos,
        left_margin,
    );

    y_pos = add_line(
        &current_layer,
        &font,
        &format!("Protocol: {}", report.config.protocol),
        10.0,
        y_pos,
        left_margin,
    );

    y_pos = add_line(
        &current_layer,
        &font,
        &format!("Duration: {}", report.formatted_duration()),
        10.0,
        y_pos,
        left_margin,
    );

    y_pos -= line_height;

    // Overall Score
    y_pos = add_line(
        &current_layer,
        &font,
        &format!(
            "OVERALL SCORE: {} ({}/100)",
            report.overall_rating.as_str().to_uppercase(),
            report.overall_score
        ),
        12.0,
        y_pos,
        left_margin,
    );

    y_pos -= line_height;

    // Network Quality
    y_pos = add_line(
        &current_layer,
        &font,
        "NETWORK QUALITY",
        12.0,
        y_pos,
        left_margin,
    );

    y_pos = add_line(
        &current_layer,
        &font,
        &format!(
            "ICMP Ping: Min {:.1}ms, Avg {:.1}ms [{}], Max {:.1}ms",
            report.icmp_min_ms,
            report.icmp_avg_ms,
            report.network_rating.as_str().to_uppercase(),
            report.icmp_max_ms
        ),
        10.0,
        y_pos,
        left_margin,
    );

    y_pos = add_line(
        &current_layer,
        &font,
        &format!(
            "Stratum Latency: Min {:.1}ms, Avg {:.1}ms, Max {:.1}ms",
            report.stratum_min_ms, report.stratum_avg_ms, report.stratum_max_ms
        ),
        10.0,
        y_pos,
        left_margin,
    );

    y_pos = add_line(
        &current_layer,
        &font,
        &format!(
            "Jitter: {:.1}ms    Packet Loss: {:.2}%",
            report.jitter_ms, report.packet_loss_percent
        ),
        10.0,
        y_pos,
        left_margin,
    );

    y_pos -= line_height;

    // Server Assessment (if available)
    if let Some(assessment) = &report.server_assessment {
        y_pos = add_line(
            &current_layer,
            &font,
            "POOL SERVER ASSESSMENT",
            12.0,
            y_pos,
            left_margin,
        );

        y_pos = add_line(
            &current_layer,
            &font,
            &format!(
                "Server Processing Time: {:.1}ms [{}]",
                assessment.server_processing_avg_ms,
                assessment.server_processing_rating.as_str().to_uppercase()
            ),
            10.0,
            y_pos,
            left_margin,
        );

        y_pos = add_line(
            &current_layer,
            &font,
            &format!("Protocol: {}", assessment.protocol_version),
            10.0,
            y_pos,
            left_margin,
        );

        if let Some(software) = &assessment.server_software {
            y_pos = add_line(
                &current_layer,
                &font,
                &format!("Server Software: {}", software),
                10.0,
                y_pos,
                left_margin,
            );
        }

        y_pos -= line_height;
    }

    // Connection Stability
    y_pos = add_line(
        &current_layer,
        &font,
        "CONNECTION STABILITY",
        12.0,
        y_pos,
        left_margin,
    );

    y_pos = add_line(
        &current_layer,
        &font,
        &format!(
            "Uptime: {:.1}% [{}]",
            report.uptime_percent,
            report.stability_rating.as_str().to_uppercase()
        ),
        10.0,
        y_pos,
        left_margin,
    );

    y_pos = add_line(
        &current_layer,
        &font,
        &format!("Jobs Received: {}", report.total_jobs_received),
        10.0,
        y_pos,
        left_margin,
    );

    y_pos = add_line(
        &current_layer,
        &font,
        &format!(
            "Network Errors: {} (affects rating)",
            report.disconnect_stats.network_errors
        ),
        10.0,
        y_pos,
        left_margin,
    );

    y_pos = add_line(
        &current_layer,
        &font,
        &format!(
            "Pool Idle Timeouts: {} (expected)",
            report.disconnect_stats.pool_idle_timeouts
        ),
        10.0,
        y_pos,
        left_margin,
    );

    y_pos = add_line(
        &current_layer,
        &font,
        &format!(
            "Pool Requested: {} (planned)",
            report.disconnect_stats.pool_requested
        ),
        10.0,
        y_pos,
        left_margin,
    );

    y_pos -= line_height;

    // Disconnection Log
    if !report.disconnect_log.is_empty() {
        y_pos = add_line(
            &current_layer,
            &font,
            &format!("DISCONNECTION LOG ({} events)", report.disconnect_log.len()),
            12.0,
            y_pos,
            left_margin,
        );

        for (index, event) in report.disconnect_log.iter().enumerate().take(10) {
            // Limit to first 10 to fit on page
            let type_str = match &event.disconnect_type {
                crate::models::DisconnectType::NetworkError { .. } => "Network Error",
                crate::models::DisconnectType::PoolIdleTimeout { .. } => "Pool Idle Timeout",
                crate::models::DisconnectType::PoolRequested { .. } => "Pool Requested",
                crate::models::DisconnectType::Unknown => "Unknown",
            };

            y_pos = add_line(
                &current_layer,
                &font,
                &format!(
                    "#{} {} - {} ({}s since last job)",
                    index + 1,
                    event.timestamp.format("%H:%M:%S"),
                    type_str,
                    event.time_since_last_job_sec
                ),
                9.0,
                y_pos,
                left_margin + 5.0,
            );
        }

        if report.disconnect_log.len() > 10 {
            y_pos = add_line(
                &current_layer,
                &font,
                &format!("... and {} more events", report.disconnect_log.len() - 10),
                9.0,
                y_pos,
                left_margin + 5.0,
            );
        }

        y_pos -= line_height;
    }

    // Whatsminer Manager Bot Banner
    y_pos -= line_height;
    add_line(
        &current_layer,
        &font,
        "Whatsminer Manager Bot - t.me/whatsminer_manager_bot",
        10.0,
        y_pos,
        left_margin,
    );

    // Save PDF
    doc.save(&mut BufWriter::new(
        File::create(path).map_err(|e| format!("Failed to create file: {}", e))?,
    ))
    .map_err(|e| format!("Failed to save PDF: {}", e))?;

    Ok(())
}
