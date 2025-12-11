// Prevents additional console window on Windows in release builds
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod metrics;
mod models;
mod report;
mod stratum;

use models::*;
use std::sync::Arc;
use tokio::sync::Mutex;
use tracing::info;
use uuid::Uuid;

/// Application state shared across all Tauri commands
#[derive(Default)]
struct AppState {
    /// Currently active test sessions
    sessions: Arc<Mutex<std::collections::HashMap<Uuid, TestSession>>>,
}

/// Start a new test session with given configuration
#[tauri::command]
async fn start_test(
    config: ConnectionConfig,
    state: tauri::State<'_, AppState>,
) -> Result<String, String> {
    info!("Starting test with config: {:?}", config);

    // Validate configuration
    config.validate().map_err(|e| e.to_string())?;

    // Create new session
    let session = TestSession::new(config);
    let session_id = session.id;

    // Store session
    let mut sessions = state.sessions.lock().await;
    sessions.insert(session_id, session);

    Ok(session_id.to_string())
}

/// Stop a running test session
#[tauri::command]
async fn stop_test(session_id: String, state: tauri::State<'_, AppState>) -> Result<(), String> {
    let uuid = Uuid::parse_str(&session_id).map_err(|e| e.to_string())?;

    let mut sessions = state.sessions.lock().await;
    if let Some(session) = sessions.get_mut(&uuid) {
        session.stop();
        Ok(())
    } else {
        Err("Session not found".to_string())
    }
}

/// Get current metrics for a running test
#[tauri::command]
async fn get_current_metrics(
    session_id: String,
    state: tauri::State<'_, AppState>,
) -> Result<CurrentMetrics, String> {
    let uuid = Uuid::parse_str(&session_id).map_err(|e| e.to_string())?;

    let sessions = state.sessions.lock().await;
    if let Some(session) = sessions.get(&uuid) {
        Ok(session.get_current_metrics())
    } else {
        Err("Session not found".to_string())
    }
}

/// Get final report for a completed test
#[tauri::command]
async fn get_report(
    session_id: String,
    state: tauri::State<'_, AppState>,
) -> Result<TestReport, String> {
    let uuid = Uuid::parse_str(&session_id).map_err(|e| e.to_string())?;

    let sessions = state.sessions.lock().await;
    if let Some(session) = sessions.get(&uuid) {
        session.generate_report().map_err(|e| e.to_string())
    } else {
        Err("Session not found".to_string())
    }
}

/// Export report in specified format
#[tauri::command]
async fn export_report(
    session_id: String,
    format: ExportFormat,
    path: String,
    state: tauri::State<'_, AppState>,
) -> Result<(), String> {
    let uuid = Uuid::parse_str(&session_id).map_err(|e| e.to_string())?;

    let sessions = state.sessions.lock().await;
    if let Some(session) = sessions.get(&uuid) {
        let report = session.generate_report().map_err(|e| e.to_string())?;
        report::export(report, format, &path).map_err(|e| e.to_string())
    } else {
        Err("Session not found".to_string())
    }
}

fn main() {
    // Initialize logging
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    info!("Starting StratumTest v1.0");

    tauri::Builder::default()
        .manage(AppState::default())
        .plugin(tauri_plugin_shell::init())
        .invoke_handler(tauri::generate_handler![
            start_test,
            stop_test,
            get_current_metrics,
            get_report,
            export_report,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
