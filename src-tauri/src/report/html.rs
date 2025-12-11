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
    format!(
        r#"<!DOCTYPE html>
<html>
<head>
    <meta charset="UTF-8">
    <title>StratumTest Report - {}</title>
    <style>
        body {{ font-family: monospace; background: #0f172a; color: #f8fafc; padding: 20px; }}
        .report {{ max-width: 800px; margin: 0 auto; }}
    </style>
</head>
<body>
    <div class="report">
        <h1>StratumTest Report</h1>
        <p>Pool: {}</p>
        <p>Duration: {}</p>
        <p>Overall Score: {}/100 - {}</p>
        <!-- TODO: Add full report details -->
    </div>
</body>
</html>"#,
        report.session_id,
        report.pool_connection_string(),
        report.formatted_duration(),
        report.overall_score,
        report.overall_rating
    )
}
