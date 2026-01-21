/// HTML report generation
///
/// Based on PRD Section 3.5
use super::*;
use std::fs;

// Base64 encoded logo (128x128 PNG)
// This is the StratumTest logo embedded directly in the binary
const LOGO_BASE64: &str = include_str!("logo_base64.txt");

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
<html lang="ru">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>Отчет StratumTester - {}</title>
    <link rel="preconnect" href="https://fonts.googleapis.com">
    <link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>
    <link href="https://fonts.googleapis.com/css2?family=Orbitron:wght@400;700;900&family=Rajdhani:wght@400;500;600;700&display=swap" rel="stylesheet">
    <style>
        /* Cyberpunk CSS Variables */
        :root {{
            --neon-cyan: #00ffff;
            --neon-magenta: #ff00ff;
            --neon-purple: #9d00ff;
            --bg-void: #000000;
            --bg-dark: #0a0a0f;
            --bg-darker: #050508;
            --bg-card: rgba(20, 20, 30, 0.8);
            --text-bright: #ffffff;
            --text-neon: #00ffff;
            --text-dim: #8892b0;
            --text-muted: #495670;
            --border-neon: 1px solid #00ffff;
            --border-dim: 1px solid rgba(0, 255, 255, 0.3);
            --status-excellent: #00ff00;
            --status-good: #80ff00;
            --status-acceptable: #ffff00;
            --status-poor: #ff0000;
            --font-display: 'Orbitron', sans-serif;
            --font-body: 'Rajdhani', sans-serif;
        }}

        * {{
            margin: 0;
            padding: 0;
            box-sizing: border-box;
        }}

        body {{
            font-family: var(--font-body);
            background: var(--bg-void);
            color: var(--text-bright);
            line-height: 1.6;
            padding: 20px;
            letter-spacing: 0.5px;
            background-image:
                linear-gradient(rgba(0, 255, 255, 0.03) 1px, transparent 1px),
                linear-gradient(90deg, rgba(0, 255, 255, 0.03) 1px, transparent 1px);
            background-size: 50px 50px;
        }}

        .report {{
            max-width: 900px;
            margin: 0 auto;
            background: var(--bg-card);
            backdrop-filter: blur(10px);
            padding: 40px;
            border-radius: 10px;
            border: var(--border-neon);
            box-shadow:
                0 0 30px rgba(0, 255, 255, 0.2),
                inset 0 0 40px rgba(0, 0, 0, 0.6);
        }}

        h1 {{
            font-family: var(--font-display);
            font-size: 2.5rem;
            font-weight: 900;
            text-align: center;
            color: var(--neon-cyan);
            text-shadow:
                0 0 10px var(--neon-cyan),
                0 0 20px var(--neon-cyan),
                0 0 30px var(--neon-cyan);
            margin-bottom: 15px;
            letter-spacing: 4px;
            text-transform: uppercase;
            border-bottom: 2px solid var(--neon-cyan);
            padding-bottom: 15px;
        }}

        h1::before {{
            content: "⚡ ";
            filter: drop-shadow(0 0 10px var(--neon-cyan));
        }}

        h2 {{
            font-family: var(--font-display);
            font-size: 1.5rem;
            font-weight: 700;
            color: var(--neon-cyan);
            text-shadow: 0 0 10px rgba(0, 255, 255, 0.6);
            margin-top: 15px;
            margin-bottom: 10px;
            border-bottom: 1px solid var(--border-dim);
            padding-bottom: 8px;
            letter-spacing: 2px;
            text-transform: uppercase;
        }}

        h3 {{
            font-family: var(--font-display);
            font-size: 1.1rem;
            font-weight: 600;
            color: var(--text-neon);
            margin-top: 12px;
            margin-bottom: 8px;
            letter-spacing: 1px;
        }}

        .section {{
            margin: 10px 0;
            padding: 15px;
            background: rgba(10, 10, 20, 0.6);
            border-radius: 8px;
            border: var(--border-dim);
            box-shadow: inset 0 0 20px rgba(0, 0, 0, 0.5);
        }}

        .section.score {{
            text-align: center;
            background: rgba(20, 20, 40, 0.8);
            border: 2px solid var(--neon-cyan);
            box-shadow:
                0 0 20px rgba(0, 255, 255, 0.3),
                inset 0 0 30px rgba(0, 0, 0, 0.7);
        }}

        .metric {{
            display: flex;
            justify-content: space-between;
            align-items: center;
            margin: 8px 0;
            padding: 4px 0;
            font-size: 1rem;
        }}

        .metric-label {{
            color: var(--text-dim);
            font-weight: 500;
        }}

        .metric-value {{
            color: var(--text-bright);
            font-weight: 600;
            font-family: var(--font-display);
        }}

        /* Rating Colors */
        .rating-excellent {{
            color: var(--status-excellent);
            text-shadow: 0 0 10px var(--status-excellent);
            font-weight: 700;
        }}

        .rating-good {{
            color: var(--status-good);
            text-shadow: 0 0 10px var(--status-good);
            font-weight: 700;
        }}

        .rating-acceptable {{
            color: var(--status-acceptable);
            text-shadow: 0 0 10px var(--status-acceptable);
            font-weight: 700;
        }}

        .rating-poor {{
            color: var(--status-poor);
            text-shadow: 0 0 10px var(--status-poor);
            font-weight: 700;
        }}

        /* Capabilities */
        .capability {{
            margin: 8px 0;
            padding: 6px 10px;
            border-radius: 4px;
            font-family: var(--font-body);
        }}

        .capability.supported {{
            color: var(--status-excellent);
            background: rgba(0, 255, 0, 0.05);
            border-left: 3px solid var(--status-excellent);
        }}

        .capability.unsupported {{
            color: var(--text-muted);
            background: rgba(100, 116, 139, 0.05);
            border-left: 3px solid var(--text-muted);
        }}

        /* Disconnect Log */
        .disconnect-log {{
            margin-top: 15px;
        }}

        .disconnect-entry {{
            margin: 8px 0;
            padding: 10px;
            background: rgba(5, 5, 15, 0.8);
            border-left: 3px solid var(--neon-cyan);
            border-radius: 5px;
            box-shadow: inset 0 0 15px rgba(0, 0, 0, 0.6);
        }}

        .disconnect-header {{
            display: flex;
            gap: 12px;
            margin-bottom: 8px;
            font-weight: 700;
            font-family: var(--font-display);
        }}

        .disconnect-number {{
            color: var(--text-muted);
            min-width: 30px;
        }}

        .disconnect-time {{
            color: var(--neon-cyan);
            text-shadow: 0 0 5px rgba(0, 255, 255, 0.5);
            min-width: 80px;
        }}

        .disconnect-type {{
            flex: 1;
            color: var(--text-bright);
        }}

        .disconnect-details {{
            font-size: 0.9em;
            color: var(--text-dim);
            margin-left: 42px;
            margin-top: 5px;
        }}

        /* Banner */
        .banner {{
            text-align: center;
            margin-top: 20px;
            padding: 15px;
            background: linear-gradient(135deg, rgba(0, 255, 255, 0.1), rgba(255, 0, 255, 0.1));
            border: var(--border-neon);
            border-radius: 8px;
            box-shadow: 0 0 20px rgba(0, 255, 255, 0.2);
        }}

        .banner strong {{
            color: var(--neon-cyan);
            font-family: var(--font-display);
            font-size: 1.2rem;
            text-shadow: 0 0 10px var(--neon-cyan);
        }}

        .banner a {{
            color: var(--neon-cyan);
            text-decoration: none;
            font-weight: 600;
            transition: all 0.3s;
        }}

        .banner a:hover {{
            color: var(--neon-magenta);
            text-shadow: 0 0 15px var(--neon-magenta);
        }}

        strong {{
            color: var(--neon-cyan);
            font-weight: 700;
        }}

        p {{
            margin: 10px 0;
        }}

        /* Legend */
        .legend {{
            font-size: 0.9em;
            color: var(--text-dim);
            margin-top: 15px;
            padding: 10px;
            background: rgba(0, 0, 0, 0.3);
            border-radius: 5px;
            border-left: 3px solid var(--neon-cyan);
        }}

        /* Responsive */
        @media (max-width: 640px) {{
            .report {{
                padding: 20px;
            }}

            h1 {{
                font-size: 1.8rem;
            }}

            h2 {{
                font-size: 1.2rem;
            }}

            .metric {{
                flex-direction: column;
                align-items: flex-start;
                gap: 5px;
            }}
        }}
    </style>
</head>
<body>
    <div class="report">
        <div style="text-align: center; margin-bottom: 20px;">
            <img src="data:image/png;base64,{}" alt="StratumTest Logo" style="max-width: 150px; height: auto; filter: drop-shadow(0 0 10px rgba(0, 255, 255, 0.5));">
        </div>
        <h1>ОТЧЕТ STRATUMTESTER</h1>

        <div class="section">
            <p><strong>Дата теста:</strong> {} - {}</p>
            <p><strong>Пул:</strong> {}</p>
            <p><strong>Воркер:</strong> {}</p>
            <p><strong>Протокол:</strong> {}</p>
            <p><strong>Длительность:</strong> {}</p>
        </div>

        <div class="section score">
            <h2>ОБЩАЯ ОЦЕНКА: {}/100 - <span class="{}">{}</span></h2>
        </div>

        <h2>📡 КАЧЕСТВО СЕТИ</h2>
        <div class="section">
            <div class="metric">
                <span class="metric-label">ICMP Пинг (мин/сред/макс):</span>
                <span class="metric-value rating-{}">{:.1} / {:.1} / {:.1} мс [{}]</span>
            </div>
            <div class="metric">
                <span class="metric-label">Stratum Задержка (мин/сред/макс):</span>
                <span class="metric-value rating-{}">{:.1} / {:.1} / {:.1} мс [{}]</span>
            </div>
            <div class="metric">
                <span class="metric-label">Джиттер:</span>
                <span class="metric-value">{:.1} мс</span>
            </div>
            <div class="metric">
                <span class="metric-label">Потеря пакетов:</span>
                <span class="metric-value rating-{}">{:.2}%</span>
            </div>
        </div>

        {}
        {}

        <h2>🔗 СТАБИЛЬНОСТЬ ПОДКЛЮЧЕНИЯ</h2>
        <div class="section">
            <div class="metric">
                <span class="metric-label">Аптайм:</span>
                <span class="metric-value rating-{}">{:.2}% [{}]</span>
            </div>
            <div class="metric">
                <span class="metric-label">Получено заданий:</span>
                <span class="metric-value">{} ({:.1} / мин)</span>
            </div>
            <div class="metric">
                <span class="metric-label">Сетевые ошибки:</span>
                <span class="metric-value rating-{}">{}</span>
            </div>
            <div class="metric">
                <span class="metric-label">Таймауты ожидания пула:</span>
                <span class="metric-value rating-acceptable">{} (ожидаемо)</span>
            </div>
            <div class="metric">
                <span class="metric-label">Запрошено пулом:</span>
                <span class="metric-value rating-good">{} (плановые)</span>
            </div>
        </div>

        {}

        <div class="banner">
            <p>🤖 <strong>WhatsminerManager</strong></p>
            <p>Управляйте майнерами через Telegram</p>
            <p><a href="https://t.me/WhatsminerManagerBot" target="_blank">t.me/WhatsminerManagerBot</a></p>
        </div>
    </div>
</body>
</html>"#,
        LOGO_BASE64,
        report.session_id,
        report.start_time.format("%Y-%m-%d %H:%M:%S"),
        report.end_time.format("%Y-%m-%d %H:%M:%S"),
        report.pool_connection_string(),
        report.config.worker,
        report.config.protocol,
        report.formatted_duration(),
        report.overall_score,
        report.overall_rating.css_class(),
        translate_rating(&report.overall_rating),
        report
            .network_rating
            .css_class()
            .trim_start_matches("rating-"),
        report.icmp_min_ms,
        report.icmp_avg_ms,
        report.icmp_max_ms,
        translate_rating(&report.network_rating),
        report
            .network_rating
            .css_class()
            .trim_start_matches("rating-"),
        report.stratum_min_ms,
        report.stratum_avg_ms,
        report.stratum_max_ms,
        translate_rating(&report.network_rating),
        report.jitter_ms,
        Rating::from_packet_loss(report.packet_loss_percent)
            .css_class()
            .trim_start_matches("rating-"),
        report.packet_loss_percent,
        latency_graph,
        server_section,
        report
            .stability_rating
            .css_class()
            .trim_start_matches("rating-"),
        report.uptime_percent,
        translate_rating(&report.stability_rating),
        report.total_jobs_received,
        report.jobs_per_minute,
        {
            if report.disconnect_stats.network_errors == 0 {
                "excellent"
            } else if report.disconnect_stats.network_errors <= 3 {
                "good"
            } else if report.disconnect_stats.network_errors <= 10 {
                "acceptable"
            } else {
                "poor"
            }
        },
        report.disconnect_stats.network_errors,
        report.disconnect_stats.pool_idle_timeouts,
        report.disconnect_stats.pool_requested,
        disconnect_log_section,
    )
}

/// Translate rating to Russian
fn translate_rating(rating: &Rating) -> &'static str {
    match rating {
        Rating::Unknown => "Нет данных",
        Rating::Excellent => "Отлично",
        Rating::Good => "Хорошо",
        Rating::Acceptable => "Приемлемо",
        Rating::Poor => "Плохо",
    }
}

/// Generate Server Assessment HTML section
fn generate_server_assessment_section(report: &TestReport) -> String {
    if let Some(assessment) = &report.server_assessment {
        let capabilities_html = generate_capabilities_html(&assessment.capabilities);
        let software = assessment
            .server_software
            .as_deref()
            .unwrap_or("Неизвестно");

        format!(
            r#"<h2>⚙️ ОЦЕНКА СЕРВЕРА ПУЛА</h2>
<div class="section">
<h3>Анализ отклика сервера</h3>
<div class="metric">
<span class="metric-label">Сетевой RTT (ICMP):</span>
<span class="metric-value">{:.1} мс</span>
</div>
<div class="metric">
<span class="metric-label">Stratum отклик:</span>
<span class="metric-value">{:.1} мс</span>
</div>
<div class="metric">
<span class="metric-label">Время обработки сервера (мин/сред/макс):</span>
<span class="metric-value rating-{}">{:.1} / {:.1} / {:.1} мс [{}]</span>
</div>
<div class="metric">
<span class="metric-label">Джиттер времени обработки:</span>
<span class="metric-value">{:.1} мс</span>
</div>
<h3>Информация о протоколе</h3>
<div class="metric">
<span class="metric-label">Версия протокола:</span>
<span class="metric-value">{}</span>
</div>
<div class="metric">
<span class="metric-label">ПО сервера:</span>
<span class="metric-value">{}</span>
</div>
<h3>Поддерживаемые возможности</h3>
{}
<p style="margin-top: 10px; text-align: center;">
<strong>Рейтинг сервера: <span class="rating-{}">{}</span></strong>
</p>
</div>
"#,
            report.icmp_avg_ms,
            report.stratum_avg_ms,
            assessment
                .server_processing_rating
                .css_class()
                .trim_start_matches("rating-"),
            assessment.server_processing_min_ms,
            assessment.server_processing_avg_ms,
            assessment.server_processing_max_ms,
            translate_rating(&assessment.server_processing_rating),
            assessment.server_processing_jitter_ms,
            assessment.protocol_version,
            software,
            capabilities_html,
            assessment
                .server_processing_rating
                .css_class()
                .trim_start_matches("rating-"),
            translate_rating(&assessment.server_processing_rating),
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
                format!("Сетевая ошибка: {}", error_message)
            }
            crate::models::DisconnectType::PoolIdleTimeout { .. } => {
                "Таймаут ожидания пула (ожидаемо)".to_string()
            }
            crate::models::DisconnectType::PoolRequested {
                new_host, new_port, ..
            } => {
                if let (Some(host), Some(port)) = (new_host, new_port) {
                    format!("Запрос пула: {}:{}", host, port)
                } else {
                    "Запрошено пулом".to_string()
                }
            }
            crate::models::DisconnectType::Unknown => "Неизвестная причина".to_string(),
        };

        log_html.push_str(&format!(
            r#"<div class="disconnect-entry">
<div class="disconnect-header">
<span class="disconnect-number">#{}</span>
<span class="disconnect-time">{}</span>
<span class="disconnect-type">{} {}</span>
</div>
<div class="disconnect-details">
<div>Время с последнего задания: {}</div>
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
                    format!("{}с", secs)
                } else if secs == 0 {
                    format!("{}м", mins)
                } else {
                    format!(
                        "{}м {}с ({:.1} мин)",
                        mins,
                        secs,
                        event.time_since_last_job_sec as f64 / 60.0
                    )
                }
            } else if event.time_since_last_job_sec == 0 {
                "Задания еще не получены".to_string()
            } else {
                "Н/Д (ошибка данных)".to_string()
            }
        ));
    }

    format!(
        r#"<h2>📋 ЖУРНАЛ ОТКЛЮЧЕНИЙ</h2>
<div class="section">
<p><strong>Всего отключений:</strong> {} (🔴 Сетевые: {}, 🟡 Таймауты: {}, 🔵 Запросы: {})</p>
<div class="disconnect-log">
{}
</div>
<div class="legend">
<strong>Легенда:</strong> 🔴 Сетевая ошибка (влияет на рейтинг) | 🟡 Таймаут ожидания пула (ожидаемо) | 🔵 Запрос пула (плановое)
</div>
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
    let scale_x = |t: u64| -> f64 { padding + (t as f64 / max_time) * (width - 2.0 * padding) };

    let scale_y =
        |lat: f64| -> f64 { height - padding - (lat / max_latency) * (height - 2.0 * padding) };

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
        disconnect_periods
            .iter()
            .any(|(start, end)| time >= *start && time <= *end)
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
    svg.push_str("<h2>📊 ИСТОРИЯ ЗАДЕРЖКИ</h2>\n<div class=\"section\" style=\"background: rgba(5, 5, 15, 0.8); text-align: center; overflow: hidden; border: var(--border-neon); box-shadow: inset 0 0 30px rgba(0, 0, 0, 0.7);\">\n");

    svg.push_str(&format!("<svg viewBox=\"0 0 {} {}\" style=\"background: var(--bg-darker); border-radius: 5px; max-width: 100%; height: auto;\">\n", width, height));

    // Grid Lines
    svg.push_str("<!-- Grid Lines & Axis -->\n");
    svg.push_str(&format!("<line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" stroke=\"rgba(0, 255, 255, 0.3)\" stroke-width=\"1\" stroke-dasharray=\"4\" />\n",
        padding, height - padding, width - padding, height - padding));
    svg.push_str(&format!("<line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" stroke=\"rgba(0, 255, 255, 0.3)\" stroke-width=\"1\" stroke-dasharray=\"4\" />\n",
        padding, padding, padding, height - padding));

    // Axis Labels
    svg.push_str("<!-- Axis Labels -->\n");
    svg.push_str(&format!("<text x=\"{}\" y=\"{}\" fill=\"#00ffff\" font-size=\"12\" font-family=\"Orbitron\" text-anchor=\"end\">0мс</text>\n",
        padding - 5.0, height - padding));
    svg.push_str(&format!("<text x=\"{}\" y=\"{}\" fill=\"#00ffff\" font-size=\"12\" font-family=\"Orbitron\" text-anchor=\"end\">{:.0}мс</text>\n",
        padding - 5.0, padding + 10.0, max_latency));

    // Time axis labels (X-axis) - Phase 1: Timeline scale
    let test_duration_secs = max_time as u64;
    let tick_interval = if test_duration_secs <= 300 {
        60 // <= 5 min: every minute
    } else if test_duration_secs <= 900 {
        120 // <= 15 min: every 2 minutes
    } else {
        300 // > 15 min: every 5 minutes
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
        svg.push_str(&format!("<text x=\"{:.1}\" y=\"{}\" fill=\"#00ffff\" font-size=\"10\" font-family=\"Orbitron\" text-anchor=\"middle\">{}:{:02}</text>\n",
            x_pos, height - padding + 15.0, mins, secs));
    }

    // Paths
    svg.push_str("<!-- Paths -->\n");

    // ICMP ping - draw segments with appropriate colors (yellow=normal, red=disconnected)
    for (path, is_red) in &icmp_segments {
        let color = if *is_red { "#ef4444" } else { "#eab308" };
        svg.push_str(&format!(
            "<path d=\"{}\" stroke=\"{}\" stroke-width=\"2\" fill=\"none\" />\n",
            path, color
        ));
    }

    // Stratum latency - always purple
    svg.push_str(&format!(
        "<path d=\"{}\" stroke=\"#8b5cf6\" stroke-width=\"2\" fill=\"none\" />\n",
        stratum_path
    ));

    // Disconnects (red) and Reconnects (green)
    svg.push_str("<!-- Disconnects -->\n");
    for disconnect in &report.disconnect_log {
        let offset = (disconnect.timestamp - report.start_time).num_seconds();
        if offset >= 0 {
            let x = scale_x(offset as u64);
            if x >= padding && x <= width - padding {
                // Red line for disconnect
                svg.push_str(&format!("<line x1=\"{:.1}\" y1=\"{}\" x2=\"{:.1}\" y2=\"{}\" stroke=\"#ef4444\" stroke-width=\"1.5\" stroke-dasharray=\"4\" opacity=\"0.8\" />\n",
                    x, padding, x, height - padding));
            }
        }
    }

    // Reconnects (green lines)
    svg.push_str("<!-- Reconnects -->\n");

    // Draw green reconnect lines based on disconnect log
    for disconnect in &report.disconnect_log {
        if disconnect.duration_offline_ms > 0 {
            let reconnect_offset = (disconnect.timestamp - report.start_time).num_seconds()
                + (disconnect.duration_offline_ms / 1000) as i64;
            if reconnect_offset >= 0 {
                let x = scale_x(reconnect_offset as u64);
                if x >= padding && x <= width - padding {
                    // Green line for reconnect
                    svg.push_str(&format!("<line x1=\"{:.1}\" y1=\"{}\" x2=\"{:.1}\" y2=\"{}\" stroke=\"#22c55e\" stroke-width=\"1.5\" stroke-dasharray=\"4\" opacity=\"0.8\" />\n",
                        x, padding, x, height - padding));
                }
            }
        }
    }

    // Legend - arranged in two rows to prevent overlap
    svg.push_str("<!-- Legend -->\n");

    // Row 1: ICMP and Stratum
    let legend_icmp_x = width - 300.0;
    let legend_stratum_x = width - 150.0;
    // ICMP ping - yellow color
    svg.push_str(&format!(
        "<rect x=\"{}\" y=\"10\" width=\"10\" height=\"10\" fill=\"#eab308\" />\n",
        legend_icmp_x
    ));
    svg.push_str(&format!("<text x=\"{}\" y=\"19\" fill=\"#00ffff\" font-size=\"12\" font-family=\"Rajdhani\">ICMP Пинг</text>\n", legend_icmp_x + 15.0));

    svg.push_str(&format!(
        "<rect x=\"{}\" y=\"10\" width=\"10\" height=\"10\" fill=\"#8b5cf6\" />\n",
        legend_stratum_x
    ));
    svg.push_str(&format!("<text x=\"{}\" y=\"19\" fill=\"#00ffff\" font-size=\"12\" font-family=\"Rajdhani\">Stratum Задержка</text>\n", legend_stratum_x + 15.0));

    // Row 2: Disconnect and Reconnect events
    let legend_disconnect_x = width - 300.0;
    let legend_reconnect_x = width - 150.0;
    svg.push_str(&format!("<line x1=\"{}\" y1=\"30\" x2=\"{}\" y2=\"30\" stroke=\"#ef4444\" stroke-width=\"1.5\" stroke-dasharray=\"4\" />\n", legend_disconnect_x, legend_disconnect_x + 10.0));
    svg.push_str(&format!("<text x=\"{}\" y=\"34\" fill=\"#00ffff\" font-size=\"12\" font-family=\"Rajdhani\">Отключение</text>\n", legend_disconnect_x + 15.0));

    svg.push_str(&format!("<line x1=\"{}\" y1=\"30\" x2=\"{}\" y2=\"30\" stroke=\"#22c55e\" stroke-width=\"1.5\" stroke-dasharray=\"4\" />\n", legend_reconnect_x, legend_reconnect_x + 10.0));
    svg.push_str(&format!("<text x=\"{}\" y=\"34\" fill=\"#00ffff\" font-size=\"12\" font-family=\"Rajdhani\">Переподключение</text>\n", legend_reconnect_x + 15.0));

    svg.push_str("</svg>\n</div>\n");

    svg
}
