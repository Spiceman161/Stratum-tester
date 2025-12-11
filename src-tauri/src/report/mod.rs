/// Report generation and export functionality
///
/// This module handles:
/// - HTML report generation
/// - PDF export (using printpdf)
/// - PNG export (via frontend html2canvas)
///
/// Based on PRD Section 3.5
use crate::models::*;

pub mod html;
pub mod pdf;

/// Export a test report in the specified format
pub fn export(report: TestReport, format: ExportFormat, path: &str) -> Result<(), String> {
    match format {
        ExportFormat::Html => html::export_html(&report, path),
        ExportFormat::Pdf => pdf::export_pdf(&report, path),
        ExportFormat::Png => {
            // PNG export is handled by frontend using html2canvas
            Err("PNG export must be triggered from frontend".to_string())
        }
    }
}
