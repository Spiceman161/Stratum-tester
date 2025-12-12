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

    format!(
        r#"<!DOCTYPE html>
<html>
<head>
    <meta charset="UTF-8">
    <title>StratumTest Report - {}</title>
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
        <h1>STRATUMTEST REPORT</h1>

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
                <span>ICMP Ping (avg):</span>
                <span class="{}">{:.1}ms [{}]</span>
            </div>
            <div class="metric">
                <span>Stratum Latency (avg):</span>
                <span class="{}">{:.1}ms [{}]</span>
            </div>
            <div class="metric">
                <span>Jitter:</span>
                <span>{:.1}ms</span>
            </div>
            <div class="metric">
                <span>Packet Loss:</span>
                <span>{:.2}%</span>
            </div>
        </div>

        {}

        <h2>CONNECTION STABILITY</h2>
        <div class="section">
            <div class="metric">
                <span>Uptime:</span>
                <span class="{}">{:.2}% [{}]</span>
            </div>
            <div class="metric">
                <span>Jobs Received:</span>
                <span>{}</span>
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
            <p>🤖 <strong>Whatsminer Manager Bot</strong></p>
            <p>Управляйте майнерами через Telegram</p>
            <p><a href="https://t.me/whatsminer_manager_bot" style="color: #3b82f6;">t.me/whatsminer_manager_bot</a></p>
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
        report.icmp_avg_ms,
        report.network_rating,
        report.network_rating.css_class(),
        report.stratum_avg_ms,
        report.network_rating,
        report.jitter_ms,
        report.packet_loss_percent,
        server_section,
        report.stability_rating.css_class(),
        report.uptime_percent,
        report.stability_rating,
        report.total_jobs_received,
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
        let software = assessment
            .server_software
            .as_ref()
            .map(|s| s.as_str())
            .unwrap_or("Unknown");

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
                <span>Server Processing Time (avg):</span>
                <span class="{}">{:.1}ms [{}]</span>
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
            assessment.server_processing_avg_ms,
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
                    <div>Time since last job: {}s ({})</div>
                </div>
            </div>
            "#,
            index + 1,
            event.timestamp.format("%H:%M:%S"),
            emoji,
            type_name,
            event.time_since_last_job_sec,
            if event.time_since_last_job_sec >= 600 {
                format!("{:.1} min", event.time_since_last_job_sec as f64 / 60.0)
            } else {
                format!("{} sec", event.time_since_last_job_sec)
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
