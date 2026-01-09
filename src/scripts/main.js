/**
 * StratumTester Frontend Application
 * Integrates with Tauri backend via IPC commands
 */

// Import chart module
import { LatencyChart } from './chart.js';
// Import logger module
import { EventLogger } from './logger.js';

// Wait for Tauri to be ready before accessing API
// (requires withGlobalTauri: true in tauri.conf.json)
function waitForTauri() {
    return new Promise((resolve, reject) => {
        if (window.__TAURI__ && window.__TAURI__.core) {
            console.log('✅ Tauri API available immediately');
            resolve();
        } else {
            console.log('⏳ Waiting for Tauri API to load...');
            window.addEventListener('DOMContentLoaded', () => {
                if (window.__TAURI__ && window.__TAURI__.core) {
                    console.log('✅ Tauri API loaded after DOMContentLoaded');
                    resolve();
                } else {
                    console.error('❌ Tauri API not available. Check tauri.conf.json has withGlobalTauri: true');
                    reject(new Error('Tauri API not available'));
                }
            });

            // Timeout after 5 seconds
            setTimeout(() => {
                if (!window.__TAURI__ || !window.__TAURI__.core) {
                    console.error('❌ Tauri API timeout. Application may not work correctly.');
                    reject(new Error('Tauri API timeout'));
                }
            }, 5000);
        }
    });
}

let invoke;

// Initialize Tauri API
try {
    await waitForTauri();
    invoke = window.__TAURI__.core.invoke;
    console.log('✅ Tauri invoke function ready');
} catch (error) {
    console.error('Failed to initialize Tauri:', error);
    // Show error to user
    alert('Failed to initialize Tauri API. Please restart the application.');
}

// Import dialog functions (available via tauri-plugin-dialog)
// In Tauri 2.x, plugins are accessible via window.__TAURI_INTERNALS__.plugins
const saveFile = async (defaultPath, filters) => {
    // Use Tauri dialog plugin to get save file path
    // This will be handled by tauri-plugin-dialog
    try {
        const result = await invoke('plugin:dialog|save', {
            defaultPath,
            filters
        });
        return result;
    } catch (e) {
        // Fallback: simple prompt for path (development only)
        return prompt('Enter file path:', defaultPath);
    }
};

// App state
let currentSessionId = null;
let metricsInterval = null;
let latencyChart = null; // Chart instance for live graph
let eventLogger = null; // Logger instance for real-time logs

// DOM elements
const screens = {
    config: document.getElementById('config-screen'),
    dashboard: document.getElementById('dashboard-screen'),
    report: document.getElementById('report-screen'),
};

const configForm = document.getElementById('config-form');
const configError = document.getElementById('config-error');
const stopTestBtn = document.getElementById('stop-test-btn');
const newTestBtn = document.getElementById('new-test-btn');

// === Screen Management ===
function showScreen(screenName) {
    Object.values(screens).forEach(screen => screen.classList.remove('active'));
    screens[screenName].classList.add('active');
}

// === Configuration Form ===
configForm.addEventListener('submit', async (e) => {
    e.preventDefault();

    const formData = new FormData(configForm);
    const config = {
        poolAddress: formData.get('poolAddress'),
        port: parseInt(formData.get('port')),
        worker: formData.get('worker'),
        password: formData.get('password') || 'x',
        protocol: formData.get('protocol'),
        testDurationSecs: parseInt(formData.get('testDurationSecs')),
    };

    try {
        hideError();
        const sessionId = await invoke('start_test', { config });
        currentSessionId = sessionId;

        // Update dashboard with config info
        updateDashboardInfo(config);

        // Switch to dashboard
        showScreen('dashboard');

        // Initialize chart for this test session
        if (latencyChart) {
            latencyChart.clear();
        } else {
            latencyChart = new LatencyChart('latency-chart');
        }

        // Initialize event logger (Phase 2 - Logging System)
        if (eventLogger) {
            // Destroy old listener before recreating
            eventLogger.destroy();
        }
        eventLogger = new EventLogger('log-panel');
        eventLogger.listen();

        // Start polling metrics
        startMetricsPolling();

    } catch (error) {
        showError(error);
    }
});

// === Dashboard Updates ===
function updateDashboardInfo(config) {
    document.getElementById('pool-display').textContent =
        `Pool: stratum+tcp://${config.poolAddress}:${config.port}`;
    document.getElementById('worker-display').textContent =
        `Worker: ${config.worker}`;
    document.getElementById('protocol-display').textContent =
        `Protocol: ${config.protocol}`;

    // Set total time
    const totalMinutes = Math.floor(config.testDurationSecs / 60);
    const totalSeconds = config.testDurationSecs % 60;
    document.getElementById('total-time').textContent =
        `${String(totalMinutes).padStart(2, '0')}:${String(totalSeconds).padStart(2, '0')}`;
}

function startMetricsPolling() {
    // Poll every second
    metricsInterval = setInterval(async () => {
        try {
            const metrics = await invoke('get_current_metrics', {
                sessionId: currentSessionId
            });
            updateMetrics(metrics);

            // Check if test is complete
            if (metrics.status !== 'Running') {
                stopMetricsPolling();
                await showReport();
            }
        } catch (error) {
            console.error('Failed to fetch metrics:', error);
        }
    }, 1000);
}

function stopMetricsPolling() {
    if (metricsInterval) {
        clearInterval(metricsInterval);
        metricsInterval = null;
    }
}

function updateMetrics(metrics) {
    // Update connection status (PRD Section 3.6 - Auto-reconnect display)
    const statusDot = document.getElementById('connection-status');
    const statusText = document.getElementById('status-text');

    if (metrics.connectionActive) {
        statusDot.className = 'status-dot connected';
        statusText.textContent = 'Connected';
    } else if (metrics.reconnecting) {
        // Show reconnection status with countdown and attempt number
        statusDot.className = 'status-dot reconnecting';

        // Determine disconnect type emoji
        let typeEmoji = '🔴'; // Default: Network Error
        let typeText = 'Network Error';

        if (metrics.lastDisconnectType) {
            if (metrics.lastDisconnectType.PoolIdleTimeout) {
                typeEmoji = '🟡';
                typeText = 'Pool Idle Timeout';
            } else if (metrics.lastDisconnectType.PoolRequested) {
                typeEmoji = '🔵';
                typeText = 'Pool Requested';
            }
        }

        // Build status message
        let statusMessage = `${typeEmoji} Reconnecting`;

        if (metrics.reconnectAttempt !== null && metrics.reconnectAttempt !== undefined) {
            statusMessage += ` (attempt ${metrics.reconnectAttempt})`;
        }

        if (metrics.reconnectCountdownSecs !== null && metrics.reconnectCountdownSecs !== undefined) {
            statusMessage += ` in ${metrics.reconnectCountdownSecs}s`;
        }

        statusText.textContent = statusMessage;
        statusText.title = typeText; // Tooltip with full disconnect type
    } else {
        statusDot.className = 'status-dot disconnected';
        statusText.textContent = 'Disconnected';
    }

    // Update timer
    const elapsedMinutes = Math.floor(metrics.elapsedSecs / 60);
    const elapsedSeconds = metrics.elapsedSecs % 60;
    document.getElementById('elapsed-time').textContent =
        `${String(elapsedMinutes).padStart(2, '0')}:${String(elapsedSeconds).padStart(2, '0')}`;

    // Update ICMP metric
    if (metrics.icmpCurrentMs !== null) {
        document.getElementById('icmp-value').textContent =
            `${metrics.icmpCurrentMs.toFixed(1)} ms`;
        document.getElementById('icmp-rating').textContent =
            getRatingText(metrics.icmpCurrentMs, 'latency');
        document.getElementById('icmp-rating').className =
            `metric-rating ${getRatingClass(metrics.icmpCurrentMs, 'latency')}`;
    } else {
        document.getElementById('icmp-value').textContent = '-- ms';
        document.getElementById('icmp-rating').textContent = 'N/A';
    }

    // Update Stratum metric
    if (metrics.stratumCurrentMs !== null) {
        document.getElementById('stratum-value').textContent =
            `${metrics.stratumCurrentMs.toFixed(1)} ms`;
        document.getElementById('stratum-rating').textContent =
            getRatingText(metrics.stratumCurrentMs, 'latency');
        document.getElementById('stratum-rating').className =
            `metric-rating ${getRatingClass(metrics.stratumCurrentMs, 'latency')}`;
    } else {
        document.getElementById('stratum-value').textContent = '-- ms';
        document.getElementById('stratum-rating').textContent = 'N/A';
    }

    // Update Uptime metric (if available in metrics)
    // Note: uptime will be calculated when we have enough measurement data
    if (metrics.uptimePercent !== undefined && metrics.uptimePercent !== null) {
        document.getElementById('uptime-value').textContent =
            `${metrics.uptimePercent.toFixed(1)}%`;
        document.getElementById('uptime-rating').textContent =
            getRatingText(metrics.uptimePercent, 'uptime');
        document.getElementById('uptime-rating').className =
            `metric-rating ${getRatingClass(metrics.uptimePercent, 'uptime')}`;
    } else {
        document.getElementById('uptime-value').textContent = '--%';
        document.getElementById('uptime-rating').textContent = 'N/A';
    }

    // Update jitter (if available)
    if (metrics.jitterMs !== undefined && metrics.jitterMs !== null) {
        document.getElementById('jitter-value').textContent = `${metrics.jitterMs.toFixed(1)} ms`;
    } else {
        document.getElementById('jitter-value').textContent = '-- ms';
    }

    // Update stats
    document.getElementById('jobs-count').textContent = metrics.jobsReceived;
    document.getElementById('disconnect-count').textContent = metrics.totalDisconnects;

    // Detect connection state changes for graph markers
    detectConnectionStateChange(metrics);

    // Update live latency chart (PRD Section 3.4 - F4.7)
    if (latencyChart) {
        latencyChart.addMeasurement(
            metrics.elapsedSecs,
            metrics.icmpCurrentMs,
            metrics.stratumCurrentMs
        );
    }
}

// === Rating Helpers ===
function getRatingClass(value, type) {
    const rating = calculateRating(value, type);
    return `rating-${rating}`;
}

function getRatingText(value, type) {
    const rating = calculateRating(value, type);
    return rating.charAt(0).toUpperCase() + rating.slice(1);
}

function calculateRating(value, type) {
    if (type === 'latency') {
        if (value < 50) return 'excellent';
        if (value < 100) return 'good';
        if (value < 200) return 'acceptable';
        return 'poor';
    }
    if (type === 'uptime') {
        if (value > 99.9) return 'excellent';
        if (value >= 99.0) return 'good';
        if (value >= 95.0) return 'acceptable';
        return 'poor';
    }
    return 'good';
}

// === Stop Test ===
stopTestBtn.addEventListener('click', async () => {
    try {
        await invoke('stop_test', { sessionId: currentSessionId });
        stopMetricsPolling();
        await showReport();
    } catch (error) {
        console.error('Failed to stop test:', error);
    }
});

// === Report ===
async function showReport() {
    try {
        const report = await invoke('get_report', { sessionId: currentSessionId });
        renderReport(report);
        showScreen('report');
    } catch (error) {
        console.error('Failed to generate report:', error);
        showError('Failed to generate report: ' + error);
    }
}

function renderReport(report) {
    const reportContainer = document.getElementById('report-content');

    // Simple text-based report for now (will be enhanced in Iteration 6)
    const reportText = `
═══════════════════════════════════════════════════════════
                    StratumTester REPORT
           Connection Quality Analysis
═══════════════════════════════════════════════════════════
Test Date: ${new Date(report.startTime).toLocaleString()} - ${new Date(report.endTime).toLocaleString()}
Pool: stratum+tcp://${report.config.poolAddress}:${report.config.port}
Worker: ${report.config.worker}
Protocol: ${report.config.protocol}
Duration: ${formatDuration(report.endTime - report.startTime)}
═══════════════════════════════════════════════════════════

                    OVERALL SCORE: ${report.overallRating.toUpperCase()} (${report.overallScore}/100)

═══════════════════════════════════════════════════════════
NETWORK QUALITY
───────────────────────────────────────────────────────

ICMP Ping                        Stratum Latency
● Min: ${report.icmpMinMs.toFixed(1)}ms                      ● Min: ${report.stratumMinMs.toFixed(1)}ms
● Avg: ${report.icmpAvgMs.toFixed(1)}ms [${report.networkRating.toUpperCase()}]        ● Avg: ${report.stratumAvgMs.toFixed(1)}ms
● Max: ${report.icmpMaxMs.toFixed(1)}ms                      ● Max: ${report.stratumMaxMs.toFixed(1)}ms

Jitter: ${report.jitterMs.toFixed(1)}ms                  Packet Loss: ${report.packetLossPercent.toFixed(2)}%

Network Rating: ${report.networkRating.toUpperCase()}

═══════════════════════════════════════════════════════════
CONNECTION STABILITY
───────────────────────────────────────────────────────

Uptime: ${report.uptimePercent.toFixed(1)}% [${report.stabilityRating.toUpperCase()}]
Jobs Received: ${report.totalJobsReceived}

Disconnections by Type:
🔴 Network Errors:        ${report.disconnectStats.networkErrors}  (affects rating)
🟡 Pool Idle Timeouts:    ${report.disconnectStats.poolIdleTimeouts}  (expected behavior)
🔵 Pool Requested:        ${report.disconnectStats.poolRequested}  (planned reconnects)
─────────────────────────────────────────────────────
   Total Disconnections:  ${report.disconnectStats.total}

Stability Rating: ${report.stabilityRating.toUpperCase()}
(Based on network errors only; idle timeouts excluded)

═══════════════════════════════════════════════════════════

🤖 WhatsminerManager
Удобное управление майнерами через Telegram
→ t.me/WhatsminerManagerBot

═══════════════════════════════════════════════════════════
    `;

    reportContainer.textContent = reportText;
}

function formatDuration(ms) {
    const seconds = Math.floor(ms / 1000);
    const hours = Math.floor(seconds / 3600);
    const minutes = Math.floor((seconds % 3600) / 60);
    const secs = seconds % 60;

    if (hours > 0) {
        return `${hours}h ${minutes}m ${secs}s`;
    } else if (minutes > 0) {
        return `${minutes}m ${secs}s`;
    } else {
        return `${secs}s`;
    }
}

// === Export Buttons ===
document.getElementById('export-pdf-btn').addEventListener('click', async () => {
    try {
        const timestamp = new Date().toISOString().replace(/[:.]/g, '-').substring(0, 19);
        const path = await saveFile(
            `StratumTester-report-${timestamp}.pdf`,
            [{ name: 'PDF Document', extensions: ['pdf'] }]
        );

        if (path) {
            await invoke('export_report', {
                sessionId: currentSessionId,
                format: 'Pdf',
                path: path,
            });
            alert('PDF report exported successfully!');
        }
    } catch (error) {
        alert('PDF export failed: ' + error);
    }
});

document.getElementById('export-png-btn').addEventListener('click', async () => {
    try {
        const timestamp = new Date().toISOString().replace(/[:.]/g, '-').substring(0, 19);
        const path = await saveFile(
            `StratumTester-report-${timestamp}.png`,
            [{ name: 'PNG Image', extensions: ['png'] }]
        );

        if (path) {
            // PNG export: Capture report container as image
            const reportElement = document.getElementById('report-content');

            // Use html2canvas if available (should be loaded via CDN)
            if (typeof html2canvas !== 'undefined') {
                const canvas = await html2canvas(reportElement, {
                    backgroundColor: '#0f172a',
                    scale: 2
                });

                // Convert canvas to blob
                canvas.toBlob(async (blob) => {
                    // Convert blob to base64
                    const reader = new FileReader();
                    reader.onloadend = async () => {
                        const base64 = reader.result.split(',')[1];

                        // Save via Tauri (need custom command for binary data)
                        await invoke('save_png_file', {
                            path: path,
                            base64Data: base64
                        });
                        alert('PNG report exported successfully!');
                    };
                    reader.readAsDataURL(blob);
                }, 'image/png');
            } else {
                alert('html2canvas library not loaded. PNG export unavailable.');
            }
        }
    } catch (error) {
        alert('PNG export failed: ' + error);
    }
});

document.getElementById('export-html-btn').addEventListener('click', async () => {
    try {
        const timestamp = new Date().toISOString().replace(/[:.]/g, '-').substring(0, 19);
        const path = await saveFile(
            `StratumTester-report-${timestamp}.html`,
            [{ name: 'HTML Document', extensions: ['html'] }]
        );

        if (path) {
            await invoke('export_report', {
                sessionId: currentSessionId,
                format: 'Html',
                path: path,
            });
            alert('HTML report exported successfully!');
        }
    } catch (error) {
        alert('HTML export failed: ' + error);
    }
});

// === Download Logs ===
document.getElementById('download-logs-btn').addEventListener('click', async () => {
    try {
        const logPath = await invoke('download_logs');
        alert(`Logs saved at:\n${logPath}\n\nYou can open this file to view detailed logs.`);
    } catch (error) {
        alert('Failed to download logs: ' + error);
    }
});

// === New Test ===
newTestBtn.addEventListener('click', () => {
    currentSessionId = null;
    configForm.reset();

    // Clear chart for new test
    if (latencyChart) {
        latencyChart.clear();
    }

    showScreen('config');
});

// === Error Handling ===
function showError(message) {
    configError.textContent = message;
    configError.style.display = 'block';
}

function hideError() {
    configError.style.display = 'none';
}

// === Event Listeners for Backend Events ===
// Listen for connection events (PRD Section 5.3 - Frontend Events)
// This will be used to mark disconnections on graph

// Note: This will be fully implemented when backend emits events
// For now, we detect disconnection state changes in updateMetrics()
let previousConnectionState = null;

// Detect connection state changes and mark on graph
function detectConnectionStateChange(metrics) {
    if (previousConnectionState === null) {
        previousConnectionState = metrics.connectionActive;
        return;
    }

    // Disconnection detected (PRD Section 3.6)
    if (previousConnectionState === true && metrics.connectionActive === false) {
        if (latencyChart) {
            // Mark disconnection on graph
            // Type detection: network/idle/requested (will be enhanced when backend provides classification)
            latencyChart.markDisconnection(metrics.elapsedSecs, 'network');
        }
    }

    // Reconnection detected
    if (previousConnectionState === false && metrics.connectionActive === true) {
        if (latencyChart) {
            // Mark reconnection on graph with green line
            latencyChart.markReconnection(metrics.elapsedSecs);
        }
    }

    previousConnectionState = metrics.connectionActive;
}

// === Initialize ===
console.log('StratumTester frontend initialized');
