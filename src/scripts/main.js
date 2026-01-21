/**
 * StratumTester Frontend Application
 * Integrates with Tauri backend via IPC commands
 */

// Import chart module
import { LatencyChart } from './chart.js';
// Import logger module
import { EventLogger } from './logger.js';
// Import i18n module
import i18n from '../i18n/i18n.js';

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

    // Verify shell API is available
    if (window.__TAURI__.shell) {
        console.log('✅ Tauri shell API ready');
    } else {
        console.warn('⚠️ Tauri shell API not available - external links may not work');
    }
} catch (error) {
    console.error('Failed to initialize Tauri:', error);
    // Show error to user
    alert('Failed to initialize Tauri API. Please restart the application.');
}

// Import dialog functions from Tauri 2.x API
// In Tauri 2.x, dialog API is accessible via window.__TAURI__.dialog
const saveFile = async (defaultPath, filters) => {
    try {
        // Check if Tauri dialog API is available
        if (!window.__TAURI__ || !window.__TAURI__.dialog) {
            throw new Error('Tauri dialog API not available');
        }

        // Use Tauri 2.x dialog.save() API
        const { save } = window.__TAURI__.dialog;
        const filePath = await save({
            defaultPath: defaultPath,
            filters: filters || []
        });

        // save() returns null if user cancels the dialog
        return filePath;
    } catch (e) {
        console.error('Dialog error:', e);
        // Show error to user
        alert(i18n.t('messages.dialogError') + ': ' + e.message);
        return null;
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
    document.getElementById('pool-display').innerHTML =
        `<i class="fa-solid fa-server"></i> <span data-i18n="dashboard.pool">${i18n.t('dashboard.pool')}</span>: stratum+tcp://${config.poolAddress}:${config.port}`;
    document.getElementById('worker-display').innerHTML =
        `<i class="fa-solid fa-user-astronaut"></i> <span data-i18n="dashboard.worker">${i18n.t('dashboard.worker')}</span>: ${config.worker}`;
    document.getElementById('protocol-display').innerHTML =
        `<i class="fa-solid fa-bolt"></i> <span data-i18n="dashboard.protocol">${i18n.t('dashboard.protocol')}</span>: ${config.protocol}`;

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
        statusText.textContent = i18n.t('dashboard.connected');
    } else if (metrics.reconnecting) {
        // Show reconnection status with countdown and attempt number
        statusDot.className = 'status-dot reconnecting';

        // Determine disconnect type emoji
        let typeEmoji = '🔴'; // Default: Network Error
        let typeText = i18n.t('report.disconnectTypeNetwork');

        if (metrics.lastDisconnectType) {
            if (metrics.lastDisconnectType.PoolIdleTimeout) {
                typeEmoji = '🟡';
                typeText = i18n.t('report.disconnectTypeIdle');
            } else if (metrics.lastDisconnectType.PoolRequested) {
                typeEmoji = '🔵';
                typeText = i18n.t('report.disconnectTypePoolRequested');
            }
        }

        // Build status message
        let statusMessage = `${typeEmoji} ${i18n.t('dashboard.reconnecting')}`;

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
        statusText.textContent = i18n.t('dashboard.disconnected');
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
    return i18n.t(`ratings.${rating}`);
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
        showError(i18n.t('messages.reportGenerationFailed') + ': ' + error);
    }
}

function renderReport(report) {
    const reportContainer = document.getElementById('report-content');

    // Calculate duration correctly (parse dates first)
    const startDate = new Date(report.startTime);
    const endDate = new Date(report.endTime);
    const durationMs = endDate - startDate;
    const duration = formatDuration(durationMs);

    // Translate rating using i18n
    const translateRating = (rating) => i18n.t(`ratings.${rating.toLowerCase()}`);

    // Generate server assessment section if available
    let serverSection = '';
    if (report.serverAssessment) {
        serverSection = `<div class="report-section"><h2 class="report-section-title">⚙️ ${i18n.t('report.serverAssessment')}</h2><div class="report-metrics"><div class="report-metric"><span class="metric-label">${i18n.t('report.networkRTT')}:</span><span class="metric-value">${report.icmpAvgMs.toFixed(1)} мс</span></div><div class="report-metric"><span class="metric-label">${i18n.t('report.stratumResponse')}:</span><span class="metric-value">${report.stratumAvgMs.toFixed(1)} мс</span></div><div class="report-metric"><span class="metric-label">${i18n.t('report.serverProcessing')}:</span><span class="metric-value rating-${report.serverAssessment.serverProcessingRating.toLowerCase()}">${report.serverAssessment.serverProcessingMinMs.toFixed(1)} / ${report.serverAssessment.serverProcessingAvgMs.toFixed(1)} / ${report.serverAssessment.serverProcessingMaxMs.toFixed(1)} мс [${translateRating(report.serverAssessment.serverProcessingRating)}]</span></div><div class="report-metric"><span class="metric-label">${i18n.t('report.serverProcessingJitter')}:</span><span class="metric-value">${report.serverAssessment.serverProcessingJitterMs.toFixed(1)} мс</span></div></div></div>`;
    }

    // Generate disconnection log if available
    let disconnectSection = '';
    if (report.disconnectLog && report.disconnectLog.length > 0) {
        const disconnectEntries = report.disconnectLog.map((event, index) => {
            const emoji = event.disconnectType.NetworkError ? '🔴' :
                         event.disconnectType.PoolIdleTimeout ? '🟡' :
                         event.disconnectType.PoolRequested ? '🔵' : '⚪';

            const typeName = event.disconnectType.NetworkError ?
                `${i18n.t('report.disconnectTypeNetwork')}: ${event.disconnectType.NetworkError.errorMessage}` :
                event.disconnectType.PoolIdleTimeout ? i18n.t('report.disconnectTypeIdle') :
                event.disconnectType.PoolRequested ? i18n.t('report.disconnectTypePoolRequested') : i18n.t('report.disconnectTypeUnknown');

            const locale = i18n.getCurrentLanguage() === 'ru' ? 'ru-RU' : 'en-US';
            const time = new Date(event.timestamp).toLocaleTimeString(locale);

            return `<div class="disconnect-entry"><span class="disconnect-number">#${index + 1}</span><span class="disconnect-time">${time}</span><span class="disconnect-type">${emoji} ${typeName}</span></div>`;
        }).join('');

        disconnectSection = `<div class="report-section"><h2 class="report-section-title">📋 ${i18n.t('report.disconnectLog')}</h2><div class="disconnect-summary"><strong>${i18n.t('report.totalDisconnects')}:</strong> ${report.disconnectStats.total} (🔴 ${i18n.t('report.networkErrorsShort')}: ${report.disconnectStats.networkErrors}, 🟡 ${i18n.t('report.timeoutsShort')}: ${report.disconnectStats.poolIdleTimeouts}, 🔵 ${i18n.t('report.requestsShort')}: ${report.disconnectStats.poolRequested})</div><div class="disconnect-log">${disconnectEntries}</div><div class="legend"><strong>${i18n.t('report.legend')}:</strong> 🔴 ${i18n.t('report.legendNetworkError')} | 🟡 ${i18n.t('report.legendIdleTimeout')} | 🔵 ${i18n.t('report.legendPoolRequested')}</div></div>`;
    }

    const locale = i18n.getCurrentLanguage() === 'ru' ? 'ru-RU' : 'en-US';

    const reportHTML = `
        <div class="report-header">
            <h1 class="cyber-title"><i class="fa-solid fa-bolt"></i> ${i18n.t('report.title')}</h1>
        </div>
        <div class="report-section">
            <div class="report-info">
                <p><strong>${i18n.t('report.testDate')}:</strong> ${startDate.toLocaleString(locale)} - ${endDate.toLocaleString(locale)}</p>
                <p><strong>${i18n.t('report.pool')}:</strong> stratum+tcp://${report.config.poolAddress}:${report.config.port}</p>
                <p><strong>${i18n.t('report.worker')}:</strong> ${report.config.worker}</p>
                <p><strong>${i18n.t('report.protocol')}:</strong> ${report.config.protocol}</p>
                <p><strong>${i18n.t('report.duration')}:</strong> ${duration}</p>
            </div>
        </div>
        <div class="report-section score-section">
            <h2 class="score-title">${i18n.t('report.overallScore')}: ${report.overallScore}/100 - <span class="rating-${report.overallRating.toLowerCase()}">${translateRating(report.overallRating)}</span></h2>
        </div>
        <div class="report-section">
            <h2 class="report-section-title">📡 ${i18n.t('report.networkQuality')}</h2>
            <div class="report-metrics">
                <div class="report-metric">
                    <span class="metric-label">${i18n.t('report.icmpPing')}:</span>
                    <span class="metric-value rating-${report.networkRating.toLowerCase()}">${report.icmpMinMs.toFixed(1)} / ${report.icmpAvgMs.toFixed(1)} / ${report.icmpMaxMs.toFixed(1)} мс [${translateRating(report.networkRating)}]</span>
                </div>
                <div class="report-metric">
                    <span class="metric-label">${i18n.t('report.stratumLatency')}:</span>
                    <span class="metric-value rating-${report.networkRating.toLowerCase()}">${report.stratumMinMs.toFixed(1)} / ${report.stratumAvgMs.toFixed(1)} / ${report.stratumMaxMs.toFixed(1)} мс [${translateRating(report.networkRating)}]</span>
                </div>
                <div class="report-metric">
                    <span class="metric-label">${i18n.t('report.jitter')}:</span>
                    <span class="metric-value">${report.jitterMs.toFixed(1)} мс</span>
                </div>
                <div class="report-metric">
                    <span class="metric-label">${i18n.t('report.packetLoss')}:</span>
                    <span class="metric-value">${report.packetLossPercent.toFixed(2)}%</span>
                </div>
            </div>
        </div>
        ${serverSection}
        <div class="report-section">
            <h2 class="report-section-title">🔗 ${i18n.t('report.connectionStability')}</h2>
            <div class="report-metrics">
                <div class="report-metric">
                    <span class="metric-label">${i18n.t('report.uptime')}:</span>
                    <span class="metric-value rating-${report.stabilityRating.toLowerCase()}">${report.uptimePercent.toFixed(2)}% [${translateRating(report.stabilityRating)}]</span>
                </div>
                <div class="report-metric">
                    <span class="metric-label">${i18n.t('report.jobsReceived')}:</span>
                    <span class="metric-value">${report.totalJobsReceived} (${report.jobsPerMinute.toFixed(1)} ${i18n.t('report.jobsPerMinute')})</span>
                </div>
                <div class="report-metric">
                    <span class="metric-label">${i18n.t('report.networkErrors')}:</span>
                    <span class="metric-value rating-poor">${report.disconnectStats.networkErrors}</span>
                </div>
                <div class="report-metric">
                    <span class="metric-label">${i18n.t('report.poolIdleTimeouts')}:</span>
                    <span class="metric-value rating-acceptable">${report.disconnectStats.poolIdleTimeouts} ${i18n.t('report.expected')}</span>
                </div>
                <div class="report-metric">
                    <span class="metric-label">${i18n.t('report.poolRequested')}:</span>
                    <span class="metric-value rating-good">${report.disconnectStats.poolRequested} ${i18n.t('report.planned')}</span>
                </div>
            </div>
        </div>
        ${disconnectSection}
        <div class="report-banner">
            <p class="banner-icon">🤖</p>
            <p><strong>WhatsminerManager</strong></p>
            <p>${i18n.t('banner.text')}</p>
            <p><a href="https://t.me/WhatsminerManagerBot" target="_blank">t.me/WhatsminerManagerBot</a></p>
        </div>
    `;

    reportContainer.innerHTML = reportHTML;
}

function formatDuration(ms) {
    const seconds = Math.floor(ms / 1000);
    const hours = Math.floor(seconds / 3600);
    const minutes = Math.floor((seconds % 3600) / 60);
    const secs = seconds % 60;

    const h = i18n.t('time.hours');
    const m = i18n.t('time.minutes');
    const s = i18n.t('time.seconds');

    if (hours > 0) {
        return `${hours}${h} ${minutes}${m} ${secs}${s}`;
    } else if (minutes > 0) {
        return `${minutes}${m} ${secs}${s}`;
    } else {
        return `${secs}${s}`;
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
            alert(i18n.t('messages.pdfExportSuccess'));
        }
    } catch (error) {
        alert(i18n.t('messages.pdfExportFailed') + ': ' + error);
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

            // Check if element exists and has content
            if (!reportElement) {
                alert(i18n.t('messages.reportNotFound'));
                return;
            }

            if (!reportElement.innerHTML || reportElement.innerHTML.trim().length === 0) {
                alert(i18n.t('messages.reportEmpty'));
                return;
            }

            // Check if html2canvas is available
            if (typeof html2canvas === 'undefined') {
                alert('html2canvas library not loaded. PNG export unavailable.');
                return;
            }

            // Find the container with max-height restriction
            const container = reportElement.closest('.report-container');

            // Save original styles
            let originalMaxHeight = '';
            let originalOverflowY = '';

            try {
                if (container) {
                    originalMaxHeight = container.style.maxHeight;
                    originalOverflowY = container.style.overflowY;

                    // Remove height restrictions to capture full content
                    container.style.maxHeight = 'none';
                    container.style.overflowY = 'visible';
                }

                // Wait for fonts to load (Google Fonts can be slow)
                try {
                    await document.fonts.ready;
                } catch (fontError) {
                    console.warn('Font loading wait failed, continuing anyway:', fontError);
                }

                // Give DOM extra time to fully render with new height
                await new Promise(resolve => setTimeout(resolve, 500));

                // Capture the report with html2canvas
                const canvas = await html2canvas(reportElement, {
                    backgroundColor: '#000000',
                    scale: 2,
                    logging: true,
                    useCORS: true,
                    allowTaint: true, // Allow cross-origin to avoid issues
                    foreignObjectRendering: false, // Disable for better compatibility
                    removeContainer: true,
                    imageTimeout: 15000,
                    onclone: (clonedDoc) => {
                        // Remove backdrop-filter which html2canvas doesn't support well
                        const clonedReport = clonedDoc.getElementById('report-content');
                        if (clonedReport) {
                            clonedReport.style.backdropFilter = 'none';
                            clonedReport.style.webkitBackdropFilter = 'none';
                        }
                    }
                });

                if (!canvas || canvas.width === 0 || canvas.height === 0) {
                    throw new Error('Canvas is empty or invalid');
                }

                // Convert canvas to blob and then to base64
                const blob = await new Promise(resolve => canvas.toBlob(resolve, 'image/png'));

                if (!blob) {
                    throw new Error('Failed to create image blob');
                }

                const base64 = await new Promise((resolve, reject) => {
                    const reader = new FileReader();
                    reader.onloadend = () => {
                        const dataUrl = reader.result;
                        if (!dataUrl || typeof dataUrl !== 'string') {
                            reject(new Error('Invalid data URL'));
                            return;
                        }
                        const base64Part = dataUrl.split(',')[1];
                        if (!base64Part) {
                            reject(new Error('Failed to extract base64 data'));
                            return;
                        }
                        // Remove all whitespace characters
                        resolve(base64Part.replace(/\s/g, ''));
                    };
                    reader.onerror = reject;
                    reader.readAsDataURL(blob);
                });

                // Save via Tauri backend
                await invoke('save_png_file', {
                    path: path,
                    base64Data: base64
                });

                alert(i18n.t('messages.pngExportSuccess'));
            } catch (canvasError) {
                console.error('html2canvas error:', canvasError);
                const errorMsg = canvasError && canvasError.message
                    ? canvasError.message
                    : (canvasError ? String(canvasError) : 'Unknown error');
                throw new Error('Failed to capture report: ' + errorMsg);
            } finally {
                // Always restore original styles
                if (container) {
                    container.style.maxHeight = originalMaxHeight;
                    container.style.overflowY = originalOverflowY;
                }
            }
        }
    } catch (error) {
        console.error('PNG export error:', error);
        alert(i18n.t('messages.pngExportFailed') + ': ' + error.message);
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
            alert(i18n.t('messages.htmlExportSuccess'));
        }
    } catch (error) {
        alert(i18n.t('messages.htmlExportFailed') + ': ' + error);
    }
});

// === Download Logs ===
document.getElementById('download-logs-btn').addEventListener('click', async () => {
    try {
        const logPath = await invoke('download_logs');
        alert(`${i18n.t('messages.logsSaved')}:\n${logPath}\n\n${i18n.t('messages.logsViewHint')}`);
    } catch (error) {
        alert(i18n.t('messages.logsDownloadFailed') + ': ' + error);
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

// === Language Switcher ===
const languageToggle = document.getElementById('language-toggle');
const languageMenu = document.getElementById('language-menu');
const languageOptions = document.querySelectorAll('.language-option');

// Toggle language menu
languageToggle?.addEventListener('click', (e) => {
    e.stopPropagation();
    const isVisible = languageMenu.style.display === 'block';
    languageMenu.style.display = isVisible ? 'none' : 'block';
});

// Close menu when clicking outside
document.addEventListener('click', (e) => {
    if (languageMenu && !languageMenu.contains(e.target) && e.target !== languageToggle) {
        languageMenu.style.display = 'none';
    }
});

// Handle language selection
languageOptions.forEach(option => {
    option.addEventListener('click', () => {
        const lang = option.getAttribute('data-lang');
        i18n.switchLanguage(lang);
        languageMenu.style.display = 'none';

        // Update active state
        languageOptions.forEach(opt => opt.classList.remove('active'));
        option.classList.add('active');
    });
});

// Set initial active language
const currentLang = i18n.getCurrentLanguage();
languageOptions.forEach(option => {
    if (option.getAttribute('data-lang') === currentLang) {
        option.classList.add('active');
    }
});

// Initialize DOM translations
i18n.updateDOM();

// === Handle External Links ===
// Prevent default link behavior and open in system browser
// This works for both Windows and Linux
document.addEventListener('click', (e) => {
    const target = e.target.closest('a[target="_blank"]');
    if (target && target.href) {
        // CRITICAL: Stop all event propagation immediately to prevent double-opening
        e.preventDefault();
        e.stopPropagation();
        e.stopImmediatePropagation();

        // Open URL in system browser asynchronously (don't await to avoid blocking)
        (async () => {
            try {
                // Use Tauri 2.x shell API
                if (window.__TAURI__ && window.__TAURI__.shell) {
                    await window.__TAURI__.shell.open(target.href);
                } else {
                    console.error('Tauri shell API not available');
                    alert('Failed to open link. Please visit: ' + target.href);
                }
            } catch (error) {
                console.error('Failed to open link:', error);
                alert('Failed to open link. Please visit: ' + target.href);
            }
        })();

        // Return false for extra safety (legacy approach)
        return false;
    }
}, true); // Use capture phase to intercept event before any other handlers

// === Initialize ===
console.log('StratumTester frontend initialized');
