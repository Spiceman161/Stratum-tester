/// HTML report generation
///
/// Based on PRD Section 3.5
use super::*;
use std::fs;

/// Export report as HTML
pub fn export_html(report: &TestReport, path: &str) -> Result<(), String> {
    // TODO: Implement in Iteration 6
    let html = generate_html(report);
    fs::write(path, html).map_err(|e| e.to_string())
}

/// Generate HTML content for report
fn generate_html(report: &TestReport) -> String {
    let server_section = generate_server_assessment_section(report);
    let disconnect_log_section = generate_disconnect_log_section(report);
    let latency_graph = generate_latency_graph_svg(report);

    format!(
        r#"<!DOCTYPE html>
<html>
<head>
    <meta charset="UTF-8">
    <title>StratumTester Report - {}</title>
    <style>
        body {{ font-family: monospace; background: #0f172a; color: #f8fafc; padding: 20px; }}
        .report {{ max-width: 900px; margin: 0 auto; background: #1e293b; padding: 30px; border-radius: 10px; }}
        h1 {{ text-align: center; color: #3b82f6; border-bottom: 2px solid #334155; padding-bottom: 10px; }}
        h2 {{ color: #8b5cf6; margin-top: 30px; border-bottom: 1px solid #334155; padding-bottom: 5px; }}
        .section {{ margin: 20px 0; padding: 15px; background: #334155; border-radius: 5px; }}
        .metric {{ display: flex; justify-content: space-between; margin: 10px 0; }}
        .rating-excellent {{ color: #22c55e; }}
        .rating-good {{ color: #84cc16; }}
        .rating-acceptable {{ color: #eab308; }}
        .rating-poor {{ color: #ef4444; }}
        .capability {{ margin: 5px 0; }}
        .capability.supported {{ color: #22c55e; }}
        .capability.unsupported {{ color: #64748b; }}
        .disconnect-log {{ margin-top: 15px; }}
        .disconnect-entry {{ margin: 10px 0; padding: 10px; background: #1e293b; border-left: 3px solid #334155; border-radius: 3px; }}
        .disconnect-header {{ display: flex; gap: 10px; margin-bottom: 5px; font-weight: bold; }}
        .disconnect-number {{ color: #64748b; }}
        .disconnect-time {{ color: #3b82f6; }}
        .disconnect-type {{ flex: 1; }}
        .disconnect-details {{ font-size: 0.9em; color: #94a3b8; margin-left: 20px; }}
        .banner {{ text-align: center; margin-top: 30px; padding: 15px; background: #334155; border-radius: 5px; }}
    </style>
</head>
<body>
    <div class="report">
        <h1>StratumTester REPORT</h1>

        <div class="section">
            <p><strong>Test Date:</strong> {} - {}</p>
            <p><strong>Pool:</strong> {}</p>
            <p><strong>Worker:</strong> {}</p>
            <p><strong>Protocol:</strong> {}</p>
            <p><strong>Duration:</strong> {}</p>
        </div>

        <div class="section" style="text-align: center;">
            <h2>OVERALL SCORE: {}/100 - <span class="{}">{}</span></h2>
        </div>

        <h2>NETWORK QUALITY</h2>
        <div class="section">
            <div class="metric">
                <span>ICMP Ping (min/avg/max):</span>
                <span class="{}">{:.1} / {:.1} / {:.1} ms [{}]</span>
            </div>
            <div class="metric">
                <span>Stratum Latency (min/avg/max):</span>
                <span class="{}">{:.1} / {:.1} / {:.1} ms [{}]</span>
            </div>
            <div class="metric">
                <span>Jitter:</span>
                <span>{:.1}ms</span>
            </div>
            <div class="metric">
                <span>Packet Loss:</span>
                <span class="{}">{:.2}%</span>
            </div>
        </div>

        {}
        {}

        <h2>CONNECTION STABILITY</h2>
        <div class="section">
            <div class="metric">
                <span>Uptime:</span>
                <span class="{}">{:.2}% [{}]</span>
            </div>
            <div class="metric">
                <span>Jobs Received:</span>
                <span>{} ({:.1} / min)</span>
            </div>
            <div class="metric">
                <span>Network Errors:</span>
                <span class="rating-poor">{}</span>
            </div>
            <div class="metric">
                <span>Pool Idle Timeouts:</span>
                <span class="rating-acceptable">{} (expected)</span>
            </div>
            <div class="metric">
                <span>Pool Requested:</span>
                <span class="rating-good">{} (planned)</span>
            </div>
        </div>

        {}

        <div class="banner">
            <p>🤖 <strong>WhatsminerManager</strong></p>
            <p>Управляйте майнерами через Telegram</p>
            <p><a href="https://t.me/WhatsminerManagerBot" style="color: #3b82f6;">t.me/WhatsminerManagerBot</a></p>
        </div>
    </div>
</body>
</html>"#,
        report.session_id,
        report.start_time.format("%Y-%m-%d %H:%M:%S"),
        report.end_time.format("%Y-%m-%d %H:%M:%S"),
        report.pool_connection_string(),
        report.config.worker,
        report.config.protocol,
        report.formatted_duration(),
        report.overall_score,
        report.overall_rating.css_class(),
        report.overall_rating,
        report.network_rating.css_class(),
        report.icmp_min_ms, report.icmp_avg_ms, report.icmp_max_ms,
        report.network_rating,
        report.network_rating.css_class(),
        report.stratum_min_ms, report.stratum_avg_ms, report.stratum_max_ms,
        report.network_rating,
        report.jitter_ms,
        Rating::from_packet_loss(report.packet_loss_percent).css_class(),
        report.packet_loss_percent,
        latency_graph,
        server_section,
        report.stability_rating.css_class(),
        report.uptime_percent,
        report.stability_rating,
        report.total_jobs_received,
        report.jobs_per_minute,
        report.disconnect_stats.network_errors,
        report.disconnect_stats.pool_idle_timeouts,
        report.disconnect_stats.pool_requested,
        disconnect_log_section,
    )
}

/// Generate Server Assessment HTML section
fn generate_server_assessment_section(report: &TestReport) -> String {
    if let Some(assessment) = &report.server_assessment {
        let capabilities_html = generate_capabilities_html(&assessment.capabilities);
        let software = assessment.server_software.as_deref().unwrap_or("Unknown");

        format!(
            r#"
        <h2>POOL SERVER ASSESSMENT</h2>
        <div class="section">
            <h3>Server Response Analysis</h3>
            <div class="metric">
                <span>Network RTT (ICMP):</span>
                <span>{:.1}ms</span>
            </div>
            <div class="metric">
                <span>Stratum Response:</span>
                <span>{:.1}ms</span>
            </div>
            <div class="metric">
                <span>Server Processing Time (min/avg/max):</span>
                <span class="{}">{:.1} / {:.1} / {:.1} ms [{}]</span>
            </div>
            <div class="metric">
                <span>Processing Time Jitter:</span>
                <span>{:.1}ms</span>
            </div>

            <h3 style="margin-top: 20px;">Protocol Information</h3>
            <div class="metric">
                <span>Protocol Version:</span>
                <span>{}</span>
            </div>
            <div class="metric">
                <span>Server Software:</span>
                <span>{}</span>
            </div>

            <h3 style="margin-top: 20px;">Supported Capabilities</h3>
            {}

            <p style="margin-top: 20px; text-align: center;">
                <strong>Server Rating: <span class="{}">{}</span></strong>
            </p>
        </div>
        "#,
            report.icmp_avg_ms,
            report.stratum_avg_ms,
            assessment.server_processing_rating.css_class(),
            assessment.server_processing_min_ms, assessment.server_processing_avg_ms, assessment.server_processing_max_ms,
            assessment.server_processing_rating,
            assessment.server_processing_jitter_ms,
            assessment.protocol_version,
            software,
            capabilities_html,
            assessment.server_processing_rating.css_class(),
            assessment.server_processing_rating,
        )
    } else {
        String::new()
    }
}

/// Generate capabilities HTML list
fn generate_capabilities_html(capabilities: &crate::models::ProtocolCapabilities) -> String {
    match capabilities {
        crate::models::ProtocolCapabilities::V1(caps) => {
            let mut html = String::new();

            let extensions = [
                ("mining.set_difficulty", caps.mining_set_difficulty),
                ("mining.set_extranonce", caps.mining_set_extranonce),
                ("mining.suggest_difficulty", caps.mining_suggest_difficulty),
                ("mining.suggest_target", caps.mining_suggest_target),
                ("client.reconnect", caps.client_reconnect),
                ("client.get_version", caps.client_get_version),
                ("client.show_message", caps.client_show_message),
            ];

            for (name, supported) in extensions.iter() {
                let (symbol, class) = if *supported {
                    ("✓", "supported")
                } else {
                    ("✗", "unsupported")
                };
                html.push_str(&format!(
                    r#"<div class="capability {}"><span>{}</span> {}</div>"#,
                    class, symbol, name
                ));
            }

            html
        }
        crate::models::ProtocolCapabilities::V2(caps) => {
            let mut html = String::new();

            let protocols = [
                ("Mining Protocol", caps.mining_protocol),
                ("Job Declaration Protocol", caps.job_declaration_protocol),
                (
                    "Template Distribution Protocol",
                    caps.template_distribution_protocol,
                ),
                ("Header-Only Mining", caps.header_only_mining),
            ];

            for (name, supported) in protocols.iter() {
                let (symbol, class) = if *supported {
                    ("✓", "supported")
                } else {
                    ("✗", "unsupported")
                };
                html.push_str(&format!(
                    r#"<div class="capability {}"><span>{}</span> {}</div>"#,
                    class, symbol, name
                ));
            }

            html.push_str(&format!(
                r#"<div class="capability supported"><span>✓</span> Noise Version: {}</div>"#,
                caps.noise_version
            ));

            html
        }
    }
}

/// Generate Disconnection Log HTML section (PRD Section 3.5 - F5.5)
fn generate_disconnect_log_section(report: &TestReport) -> String {
    if report.disconnect_log.is_empty() {
        return String::new();
    }

    let mut log_html = String::new();

    for (index, event) in report.disconnect_log.iter().enumerate() {
        let emoji = event.disconnect_type.emoji();
        let type_name = match &event.disconnect_type {
            crate::models::DisconnectType::NetworkError { error_message, .. } => {
                format!("Network Error: {}", error_message)
            }
            crate::models::DisconnectType::PoolIdleTimeout { .. } => {
                "Pool Idle Timeout (Expected)".to_string()
            }
            crate::models::DisconnectType::PoolRequested {
                new_host, new_port, ..
            } => {
                if let (Some(host), Some(port)) = (new_host, new_port) {
                    format!("Pool Requested: {}:{}", host, port)
                } else {
                    "Pool Requested".to_string()
                }
            }
            crate::models::DisconnectType::Unknown => "Unknown Reason".to_string(),
        };

        log_html.push_str(&format!(
            r#"
            <div class="disconnect-entry">
                <div class="disconnect-header">
                    <span class="disconnect-number">#{}</span>
                    <span class="disconnect-time">{}</span>
                    <span class="disconnect-type">{} {}</span>
                </div>
                <div class="disconnect-details">
                    <div>Time since last job: {}</div>
                </div>
            </div>
            "#,
            index + 1,
            event.timestamp.format("%H:%M:%S"),
            emoji,
            type_name,
            // Validate and format time_since_last_job to prevent overflow display
            if event.time_since_last_job_sec > 0 && event.time_since_last_job_sec < 86400 {
                let mins = event.time_since_last_job_sec / 60;
                let secs = event.time_since_last_job_sec % 60;
                if mins == 0 {
                    format!("{}s", secs)
                } else if secs == 0 {
                    format!("{}m", mins)
                } else {
                    format!("{}m {}s ({:.1} min)", mins, secs, event.time_since_last_job_sec as f64 / 60.0)
                }
            } else if event.time_since_last_job_sec == 0 {
                "No jobs received yet".to_string()
            } else {
                "N/A (data error)".to_string()
            }
        ));
    }

    format!(
        r#"
        <h2>DISCONNECTION LOG</h2>
        <div class="section">
            <p>Total disconnections: {} (🔴 Network: {}, 🟡 Idle: {}, 🔵 Requested: {})</p>
            <div class="disconnect-log">
                {}
            </div>
            <p style="margin-top: 15px; font-size: 0.9em; color: #94a3b8;">
                Legend: 🔴 Network Error (affects rating) | 🟡 Pool Idle Timeout (expected) | 🔵 Pool Requested (planned)
            </p>
        </div>
        "#,
        report.disconnect_stats.total,
        report.disconnect_stats.network_errors,
        report.disconnect_stats.pool_idle_timeouts,
        report.disconnect_stats.pool_requested,
        log_html
    )
}

/// Generate Latency Graph SVG
fn generate_latency_graph_svg(report: &TestReport) -> String {
    let data = &report.latency_history;
    if data.is_empty() {
        return String::new();
    }

    let width = 800.0;
    let height = 250.0;
    let padding = 40.0;
    
    // Find limits
    let max_time = data.last().map(|p| p.time_offset_sec).unwrap_or(1).max(1) as f64;
    let max_icmp = data.iter().filter_map(|p| p.icmp_ms).fold(0.0, f64::max);
    let max_stratum = data.iter().filter_map(|p| p.stratum_ms).fold(0.0, f64::max);
    let max_latency = f64::max(max_icmp, max_stratum).max(10.0) * 1.1; // +10% padding

    // Scales
    let scale_x = |t: u64| -> f64 {
        padding + (t as f64 / max_time) * (width - 2.0 * padding)
    };
    
    let scale_y = |lat: f64| -> f64 {
        height - padding - (lat / max_latency) * (height - 2.0 * padding)
    };

    // Build disconnect periods for red highlighting
    let mut disconnect_periods: Vec<(i64, i64)> = Vec::new();
    for disconnect in &report.disconnect_log {
        let start = (disconnect.timestamp - report.start_time).num_seconds();
        let end = start + (disconnect.duration_offline_ms / 1000) as i64;
        disconnect_periods.push((start, end));
    }

    // Check if a time point is during disconnect
    let is_disconnected = |time_sec: u64| -> bool {
        let time = time_sec as i64;
        disconnect_periods.iter().any(|(start, end)| time >= *start && time <= *end)
    };

    // Generate paths with color segments for ICMP (red during disconnect, yellow otherwise)
    let mut icmp_segments: Vec<(String, bool)> = Vec::new(); // (path, is_red)
    let mut current_icmp_path = String::new();
    let mut current_is_red = false;
    let mut first_icmp_point = true;

    let mut stratum_path = String::new();

    for p in data {
        let x = scale_x(p.time_offset_sec);
        let point_is_disconnected = is_disconnected(p.time_offset_sec);

        if let Some(val) = p.icmp_ms {
            let y = scale_y(val);

            // Start new segment if color changes
            if !first_icmp_point && current_is_red != point_is_disconnected {
                // Save current segment
                if !current_icmp_path.is_empty() {
                    icmp_segments.push((current_icmp_path.clone(), current_is_red));
                    current_icmp_path.clear();
                }
                // Start new segment with current point as start
                current_icmp_path.push_str(&format!("M {:.1},{:.1}", x, y));
                current_is_red = point_is_disconnected;
            } else {
                // Continue current segment
                if current_icmp_path.is_empty() {
                    current_icmp_path.push_str(&format!("M {:.1},{:.1}", x, y));
                    current_is_red = point_is_disconnected;
                } else {
                    current_icmp_path.push_str(&format!(" L {:.1},{:.1}", x, y));
                }
            }
            first_icmp_point = false;
        }

        if let Some(val) = p.stratum_ms {
             let y = scale_y(val);
             if stratum_path.is_empty() {
                 stratum_path.push_str(&format!("M {:.1},{:.1}", x, y));
             } else {
                 stratum_path.push_str(&format!(" L {:.1},{:.1}", x, y));
             }
        }
    }

    // Save last ICMP segment
    if !current_icmp_path.is_empty() {
        icmp_segments.push((current_icmp_path, current_is_red));
    }
    
    let mut svg = String::with_capacity(4096);
    svg.push_str("\n        <h2>LATENCY HISTORY</h2>\n        <div class=\"section\" style=\"background: #1e293b; text-align: center; overflow: hidden;\">\n");
    
    svg.push_str(&format!("            <svg viewBox=\"0 0 {} {}\" style=\"background: #0f172a; border-radius: 5px; max-width: 100%; height: auto;\">\n", width, height));
    
    // Grid Lines
    svg.push_str("                <!-- Grid Lines & Axis -->\n");
    svg.push_str(&format!("                <line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" stroke=\"#334155\" stroke-dasharray=\"4\" />\n", 
        padding, height - padding, width - padding, height - padding));
    svg.push_str(&format!("                <line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" stroke=\"#334155\" stroke-dasharray=\"4\" />\n", 
        padding, padding, padding, height - padding));
    
    // Axis Labels
    svg.push_str("                <!-- Axis Labels -->\n");
    svg.push_str(&format!("                <text x=\"{}\" y=\"{}\" fill=\"#94a3b8\" font-size=\"12\" text-anchor=\"end\">0ms</text>\n",
        padding - 5.0, height - padding));
    svg.push_str(&format!("                <text x=\"{}\" y=\"{}\" fill=\"#94a3b8\" font-size=\"12\" text-anchor=\"end\">{:.0}ms</text>\n",
        padding - 5.0, padding + 10.0, max_latency));
    
    // Time axis labels (X-axis) - Phase 1: Timeline scale
    let test_duration_secs = max_time as u64;
    let tick_interval = if test_duration_secs <= 300 { 
        60  // <= 5 min: every minute
    } else if test_duration_secs <= 900 { 
        120  // <= 15 min: every 2 minutes
    } else { 
        300  // > 15 min: every 5 minutes
    };
    
    let num_ticks = (test_duration_secs / tick_interval) + 1;
    for i in 0..=num_ticks {
        let time_secs = i * tick_interval;
        if time_secs > test_duration_secs {
            break;
        }
        let x_pos = scale_x(time_secs);
        let mins = time_secs / 60;
        let secs = time_secs % 60;
        svg.push_str(&format!("                <text x=\"{:.1}\" y=\"{}\" fill=\"#94a3b8\" font-size=\"10\" text-anchor=\"middle\">{}:{:02}</text>\n",
            x_pos, height - padding + 15.0, mins, secs));
    }
        
    // Paths
    svg.push_str("                <!-- Paths -->\n");

    // ICMP ping - draw segments with appropriate colors (yellow=normal, red=disconnected)
    for (path, is_red) in &icmp_segments {
        let color = if *is_red { "#ef4444" } else { "#eab308" };
        svg.push_str(&format!("                <path d=\"{}\" stroke=\"{}\" stroke-width=\"2\" fill=\"none\" />\n", path, color));
    }

    // Stratum latency - always purple
    svg.push_str(&format!("                <path d=\"{}\" stroke=\"#8b5cf6\" stroke-width=\"2\" fill=\"none\" />\n", stratum_path));

    // Disconnects (red) and Reconnects (green)
    svg.push_str("                <!-- Disconnects -->\n");
    for disconnect in &report.disconnect_log {
        let offset = (disconnect.timestamp - report.start_time).num_seconds();
        if offset >= 0 {
             let x = scale_x(offset as u64);
             if x >= padding && x <= width - padding {
                 // Red line for disconnect
                 svg.push_str(&format!("                <line x1=\"{:.1}\" y1=\"{}\" x2=\"{:.1}\" y2=\"{}\" stroke=\"#ef4444\" stroke-width=\"1.5\" stroke-dasharray=\"4\" opacity=\"0.8\" />\n", 
                    x, padding, x, height - padding));
             }
        }
    }
    
    // Reconnects (green lines)
    svg.push_str("                <!-- Reconnects -->\n");

    // Draw green reconnect lines based on disconnect log
    for disconnect in &report.disconnect_log {
        if disconnect.duration_offline_ms > 0 {
            let reconnect_offset = (disconnect.timestamp - report.start_time).num_seconds() 
                + (disconnect.duration_offline_ms / 1000) as i64;
            if reconnect_offset >= 0 {
                let x = scale_x(reconnect_offset as u64);
                if x >= padding && x <= width - padding {
                    // Green line for reconnect
                    svg.push_str(&format!("                <line x1=\"{:.1}\" y1=\"{}\" x2=\"{:.1}\" y2=\"{}\" stroke=\"#22c55e\" stroke-width=\"1.5\" stroke-dasharray=\"4\" opacity=\"0.8\" />\n", 
                        x, padding, x, height - padding));
                }
            }
        }
    }
    
    // Legend - arranged in two rows to prevent overlap
    svg.push_str("                <!-- Legend -->\n");

    // Row 1: ICMP and Stratum
    let legend_icmp_x = width - 280.0;
    let legend_stratum_x = width - 140.0;
    // ICMP ping - yellow color
    svg.push_str(&format!("                <rect x=\"{}\" y=\"10\" width=\"10\" height=\"10\" fill=\"#eab308\" />\n", legend_icmp_x));
    svg.push_str(&format!("                <text x=\"{}\" y=\"19\" fill=\"#94a3b8\" font-size=\"12\">ICMP Ping</text>\n", legend_icmp_x + 15.0));

    svg.push_str(&format!("                <rect x=\"{}\" y=\"10\" width=\"10\" height=\"10\" fill=\"#8b5cf6\" />\n", legend_stratum_x));
    svg.push_str(&format!("                <text x=\"{}\" y=\"19\" fill=\"#94a3b8\" font-size=\"12\">Stratum Latency</text>\n", legend_stratum_x + 15.0));

    // Row 2: Disconnect and Reconnect events
    let legend_disconnect_x = width - 280.0;
    let legend_reconnect_x = width - 140.0;
    svg.push_str(&format!("                <line x1=\"{}\" y1=\"30\" x2=\"{}\" y2=\"30\" stroke=\"#ef4444\" stroke-width=\"1.5\" stroke-dasharray=\"4\" />\n", legend_disconnect_x, legend_disconnect_x + 10.0));
    svg.push_str(&format!("                <text x=\"{}\" y=\"34\" fill=\"#94a3b8\" font-size=\"12\">Disconnect</text>\n", legend_disconnect_x + 15.0));

    svg.push_str(&format!("                <line x1=\"{}\" y1=\"30\" x2=\"{}\" y2=\"30\" stroke=\"#22c55e\" stroke-width=\"1.5\" stroke-dasharray=\"4\" />\n", legend_reconnect_x, legend_reconnect_x + 10.0));
    svg.push_str(&format!("                <text x=\"{}\" y=\"34\" fill=\"#94a3b8\" font-size=\"12\">Reconnect</text>\n", legend_reconnect_x + 15.0));
    
    svg.push_str("            </svg>\n        </div>\n");
    
    svg
}
