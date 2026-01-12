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

// Helper function to determine network errors rating color
function getNetworkErrorsRating(networkErrorsCount) {
    if (networkErrorsCount === 0) {
        return 'excellent'; // Green - 0 errors is excellent
    } else if (networkErrorsCount <= 3) {
        return 'good'; // Yellow-green - 1-3 errors are good
    } else if (networkErrorsCount <= 10) {
        return 'acceptable'; // Yellow - 4-10 errors are acceptable
    } else {
        return 'poor'; // Red - more than 10 errors are poor
    }
}

function renderReport(report) {
    const reportContainer = document.getElementById('report-content');

    // Calculate duration correctly (parse dates first)
    const startDate = new Date(report.startTime);
    const endDate = new Date(report.endTime);
    const durationMs = endDate - startDate;
    const duration = formatDuration(durationMs);

    // Translate rating to Russian
    const ratingTranslations = {
        'excellent': 'Отлично',
        'good': 'Хорошо',
        'acceptable': 'Приемлемо',
        'poor': 'Плохо'
    };

    const translateRating = (rating) => ratingTranslations[rating.toLowerCase()] || rating;

    // Generate server assessment section if available
    let serverSection = '';
    if (report.serverAssessment) {
        serverSection = `<div class="report-section"><h2 class="report-section-title">⚙️ ОЦЕНКА СЕРВЕРА ПУЛА</h2><div class="report-metrics"><div class="report-metric"><span class="metric-label">Сетевой RTT (ICMP):</span><span class="metric-value">${report.icmpAvgMs.toFixed(1)} мс</span></div><div class="report-metric"><span class="metric-label">Stratum отклик:</span><span class="metric-value">${report.stratumAvgMs.toFixed(1)} мс</span></div><div class="report-metric"><span class="metric-label">Время обработки сервера (мин/сред/макс):</span><span class="metric-value rating-${report.serverAssessment.serverProcessingRating.toLowerCase()}">${report.serverAssessment.serverProcessingMinMs.toFixed(1)} / ${report.serverAssessment.serverProcessingAvgMs.toFixed(1)} / ${report.serverAssessment.serverProcessingMaxMs.toFixed(1)} мс [${translateRating(report.serverAssessment.serverProcessingRating)}]</span></div><div class="report-metric"><span class="metric-label">Джиттер времени обработки:</span><span class="metric-value">${report.serverAssessment.serverProcessingJitterMs.toFixed(1)} мс</span></div></div></div>`;
    }

    // Generate disconnection log if available
    let disconnectSection = '';
    if (report.disconnectLog && report.disconnectLog.length > 0) {
        const disconnectEntries = report.disconnectLog.map((event, index) => {
            const emoji = event.disconnectType.NetworkError ? '🔴' :
                         event.disconnectType.PoolIdleTimeout ? '🟡' :
                         event.disconnectType.PoolRequested ? '🔵' : '⚪';

            const typeName = event.disconnectType.NetworkError ?
                `Сетевая ошибка: ${event.disconnectType.NetworkError.errorMessage}` :
                event.disconnectType.PoolIdleTimeout ? 'Таймаут ожидания пула (ожидаемо)' :
                event.disconnectType.PoolRequested ? 'Запрошено пулом' : 'Неизвестная причина';

            const time = new Date(event.timestamp).toLocaleTimeString('ru-RU');

            return `<div class="disconnect-entry"><span class="disconnect-number">#${index + 1}</span><span class="disconnect-time">${time}</span><span class="disconnect-type">${emoji} ${typeName}</span></div>`;
        }).join('');

        disconnectSection = `<div class="report-section"><h2 class="report-section-title">📋 ЖУРНАЛ ОТКЛЮЧЕНИЙ</h2><div class="disconnect-summary"><strong>Всего отключений:</strong> ${report.disconnectStats.total} (🔴 Сетевые: ${report.disconnectStats.networkErrors}, 🟡 Таймауты: ${report.disconnectStats.poolIdleTimeouts}, 🔵 Запросы: ${report.disconnectStats.poolRequested})</div><div class="disconnect-log">${disconnectEntries}</div><div class="legend"><strong>Легенда:</strong> 🔴 Сетевая ошибка (влияет на рейтинг) | 🟡 Таймаут ожидания пула (ожидаемо) | 🔵 Запрос пула (плановое)</div></div>`;
    }

    // Calculate network errors rating
    const networkErrorsRating = getNetworkErrorsRating(report.disconnectStats.networkErrors);

    const reportHTML = `<div class="report-header"><h1 class="cyber-title"><i class="fa-solid fa-bolt"></i> ОТЧЕТ STRATUMTESTER</h1></div><div class="report-section"><div class="report-info"><p><strong>Дата теста:</strong> ${startDate.toLocaleString('ru-RU')} - ${endDate.toLocaleString('ru-RU')}</p><p><strong>Пул:</strong> stratum+tcp://${report.config.poolAddress}:${report.config.port}</p><p><strong>Воркер:</strong> ${report.config.worker}</p><p><strong>Протокол:</strong> ${report.config.protocol}</p><p><strong>Длительность:</strong> ${duration}</p></div></div><div class="report-section score-section"><h2 class="score-title">ОБЩАЯ ОЦЕНКА: ${report.overallScore}/100 - <span class="rating-${report.overallRating.toLowerCase()}">${translateRating(report.overallRating)}</span></h2></div><div class="report-section"><h2 class="report-section-title">📡 КАЧЕСТВО СЕТИ</h2><div class="report-metrics"><div class="report-metric"><span class="metric-label">ICMP Пинг (мин/сред/макс):</span><span class="metric-value rating-${report.networkRating.toLowerCase()}">${report.icmpMinMs.toFixed(1)} / ${report.icmpAvgMs.toFixed(1)} / ${report.icmpMaxMs.toFixed(1)} мс [${translateRating(report.networkRating)}]</span></div><div class="report-metric"><span class="metric-label">Stratum Задержка (мин/сред/макс):</span><span class="metric-value rating-${report.networkRating.toLowerCase()}">${report.stratumMinMs.toFixed(1)} / ${report.stratumAvgMs.toFixed(1)} / ${report.stratumMaxMs.toFixed(1)} мс [${translateRating(report.networkRating)}]</span></div><div class="report-metric"><span class="metric-label">Джиттер:</span><span class="metric-value">${report.jitterMs.toFixed(1)} мс</span></div><div class="report-metric"><span class="metric-label">Потеря пакетов:</span><span class="metric-value">${report.packetLossPercent.toFixed(2)}%</span></div></div></div>${serverSection}<div class="report-section"><h2 class="report-section-title">🔗 СТАБИЛЬНОСТЬ ПОДКЛЮЧЕНИЯ</h2><div class="report-metrics"><div class="report-metric"><span class="metric-label">Аптайм:</span><span class="metric-value rating-${report.stabilityRating.toLowerCase()}">${report.uptimePercent.toFixed(2)}% [${translateRating(report.stabilityRating)}]</span></div><div class="report-metric"><span class="metric-label">Получено заданий:</span><span class="metric-value">${report.totalJobsReceived} (${report.jobsPerMinute.toFixed(1)} / мин)</span></div><div class="report-metric"><span class="metric-label">Сетевые ошибки:</span><span class="metric-value rating-${networkErrorsRating}">${report.disconnectStats.networkErrors}</span></div><div class="report-metric"><span class="metric-label">Таймауты ожидания пула:</span><span class="metric-value rating-acceptable">${report.disconnectStats.poolIdleTimeouts} (ожидаемо)</span></div><div class="report-metric"><span class="metric-label">Запрошено пулом:</span><span class="metric-value rating-good">${report.disconnectStats.poolRequested} (плановые)</span></div></div></div>${disconnectSection}<div class="report-banner"><p class="banner-icon">🤖</p><p><strong>WhatsminerManager</strong></p><p>Управляйте майнерами через Telegram</p><p><a href="https://t.me/WhatsminerManagerBot" target="_blank">t.me/WhatsminerManagerBot</a></p></div>`;

    reportContainer.innerHTML = reportHTML;
}

function formatDuration(ms) {
    const seconds = Math.floor(ms / 1000);
    const hours = Math.floor(seconds / 3600);
    const minutes = Math.floor((seconds % 3600) / 60);
    const secs = seconds % 60;

    if (hours > 0) {
        return `${hours}ч ${minutes}м ${secs}с`;
    } else if (minutes > 0) {
        return `${minutes}м ${secs}с`;
    } else {
        return `${secs}с`;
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

            // Check if element exists and has content
            if (!reportElement) {
                alert('Отчет не найден. Пожалуйста, сначала завершите тест.');
                return;
            }

            if (!reportElement.innerHTML || reportElement.innerHTML.trim().length === 0) {
                alert('Отчет пуст. Пожалуйста, сначала завершите тест.');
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

                alert('PNG отчет успешно экспортирован!');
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
        alert('Ошибка экспорта PNG: ' + error.message);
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
