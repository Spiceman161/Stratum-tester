/**
 * Multi-Pool Testing Frontend Logic
 * PRD Section 3.8 - Phase 4
 *
 * Responsibilities:
 * - Add/remove pool tests (up to 10)
 * - Start/stop all tests simultaneously
 * - Display comparison table with real-time updates
 * - Listen to batch-metrics-update events (500ms batching)
 * - Export comparative report
 */

// Import logger module for event logging
import { EventLogger } from './logger.js';
// Import i18n module
import i18n from '../i18n/i18n.js';

const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;
const { save } = window.__TAURI__.dialog;

// =============================================================================
// STATE MANAGEMENT
// =============================================================================

let pools = new Map(); // test_id -> pool_info
let updateInterval = null;
let multiEventLogger = null; // Logger instance for multi-pool mode

// =============================================================================
// SCREEN NAVIGATION
// =============================================================================

function switchToMultiPool() {
    document.getElementById('config-screen').classList.remove('active');
    document.getElementById('multi-pool-screen').classList.add('active');

    // Load current test limits
    updateTestLimits();

    // Start listening for batch updates
    startBatchUpdateListener();

    // Initialize event logger for multi-pool mode
    if (multiEventLogger) {
        multiEventLogger.destroy();
    }
    multiEventLogger = new EventLogger('multi-log-panel');
    multiEventLogger.listen();
}

function switchToSingleTest() {
    document.getElementById('multi-pool-screen').classList.remove('active');
    document.getElementById('config-screen').classList.add('active');

    // Stop listening
    stopBatchUpdateListener();

    // Cleanup event logger
    if (multiEventLogger) {
        multiEventLogger.destroy();
        multiEventLogger = null;
    }
}

// =============================================================================
// POOL MANAGEMENT
// =============================================================================

async function addPool(event) {
    event.preventDefault();

    const poolAddress = document.getElementById('multi-pool-address').value.trim();
    const port = parseInt(document.getElementById('multi-port').value);
    const worker = document.getElementById('multi-worker').value.trim();
    const protocol = document.getElementById('multi-protocol').value;

    // Check if can add more tests
    try {
        const canAdd = await invoke('multi_can_add_test');
        if (!canAdd) {
            showError(i18n.t('messages.maxTestsReached'));
            return;
        }
    } catch (error) {
        showError(i18n.t('messages.poolAddFailed') + ': ' + error);
        return;
    }

    // Create config object
    const config = {
        poolAddress,
        port,
        worker,
        password: 'x',
        protocol,
        testDurationSecs: 900, // Default 15 minutes for multi-pool
    };

    try {
        // Add test via Tauri command
        const testId = await invoke('multi_add_test', { config });

        // Store pool info
        pools.set(testId, {
            id: testId,
            poolAddress,
            port,
            protocol,
            status: 'Idle',
        });

        // Update UI
        updateComparisonTable();
        updateTestLimits();

        // Clear form
        document.getElementById('add-pool-form').reset();
        document.getElementById('multi-port').value = '3333';

        hideError();
    } catch (error) {
        showError(i18n.t('messages.poolAddFailed') + ': ' + error);
    }
}

async function removePool(testId) {
    try {
        await invoke('multi_remove_test', { testId });

        pools.delete(testId);

        updateComparisonTable();
        updateTestLimits();

        hideError();
    } catch (error) {
        showError(i18n.t('messages.poolRemoveFailed') + ': ' + error);
    }
}

// =============================================================================
// TEST CONTROL
// =============================================================================

async function startAllTests() {
    if (pools.size === 0) {
        showError(i18n.t('messages.noPoolsAdded'));
        return;
    }

    try {
        const testIds = await invoke('multi_start_all_tests');

        // Update all pool statuses
        testIds.forEach(id => {
            const pool = pools.get(id);
            if (pool) {
                pool.status = 'Running';
            }
        });

        updateComparisonTable();
        hideError();
    } catch (error) {
        showError(i18n.t('messages.testsStartFailed') + ': ' + error);
    }
}

async function stopAllTests() {
    try {
        await invoke('multi_stop_all_tests');

        // Update all pool statuses
        pools.forEach(pool => {
            pool.status = 'Completed';
        });

        updateComparisonTable();
        hideError();
    } catch (error) {
        showError(i18n.t('messages.testsStopFailed') + ': ' + error);
    }
}

// =============================================================================
// UI UPDATES
// =============================================================================

async function updateTestLimits() {
    try {
        const limits = await invoke('multi_get_test_limits');

        document.getElementById('current-tests').textContent = limits.current_tests;
        document.getElementById('max-tests').textContent = limits.max_tests;
        document.getElementById('memory-used').textContent = limits.memory_used_mb.toFixed(1);
        document.getElementById('memory-limit').textContent = limits.memory_limit_mb;
    } catch (error) {
        console.error('Failed to update test limits:', error);
    }
}

async function updateComparisonTable() {
    try {
        const rows = await invoke('multi_get_comparison_table');

        const tbody = document.getElementById('comparison-table-body');

        if (rows.length === 0) {
            tbody.innerHTML = `
                <tr class="empty-state">
                    <td colspan="9">
                        <i class="fa-solid fa-inbox"></i>
                        <br>
                        <span data-i18n="multi.emptyState">${i18n.t('multi.emptyState')}</span>
                    </td>
                </tr>
            `;
            return;
        }

        tbody.innerHTML = rows.map((row, index) => {
            // Update local pool info
            const pool = pools.get(row.test_id);
            if (pool) {
                pool.status = row.status;
            }

            return `
                <tr class="pool-row" data-test-id="${row.test_id}">
                    <td class="pool-address">
                        ${row.pool_address}:${row.port}
                    </td>
                    <td>
                        <span class="status-badge status-${row.status.toLowerCase()}">
                            ${translateStatus(row.status)}
                        </span>
                    </td>
                    <td class="metric-cell">
                        <div class="metric-value">${formatLatency(row.current_ping_ms)}</div>
                        <div class="metric-avg">(сред: ${row.avg_ping_ms.toFixed(1)})</div>
                        <span class="rating-badge rating-${row.ping_rating.toLowerCase()}">
                            ${translateRating(row.ping_rating)}
                        </span>
                    </td>
                    <td class="metric-cell">
                        <div class="metric-value">${formatLatency(row.current_stratum_ms)}</div>
                        <div class="metric-avg">(сред: ${row.avg_stratum_ms.toFixed(1)})</div>
                        <span class="rating-badge rating-${row.stratum_rating.toLowerCase()}">
                            ${translateRating(row.stratum_rating)}
                        </span>
                    </td>
                    <td class="metric-cell">
                        <div class="metric-value">${formatLatency(row.current_server_ms)}</div>
                        <div class="metric-avg">(сред: ${row.avg_server_ms.toFixed(1)})</div>
                        <span class="rating-badge rating-${row.server_rating.toLowerCase()}">
                            ${translateRating(row.server_rating)}
                        </span>
                    </td>
                    <td class="uptime-cell">
                        ${row.uptime_percent.toFixed(2)}%
                    </td>
                    <td class="errors-cell">
                        <span class="${row.network_errors > 0 ? 'error-count' : ''}">${row.network_errors}</span>
                    </td>
                    <td class="rating-cell">
                        <div class="overall-rating rating-${row.ping_rating.toLowerCase()}">
                            ${translateRating(calculateOverallRating(row))}
                        </div>
                    </td>
                    <td class="actions-cell">
                        <button
                            class="btn btn-xs btn-danger"
                            onclick="window.multiPool.removePool('${row.test_id}')"
                            ${row.status === 'Running' ? 'disabled' : ''}
                        >
                            Удалить
                        </button>
                    </td>
                </tr>
            `;
        }).join('');

    } catch (error) {
        console.error('Failed to update comparison table:', error);
    }
}

// =============================================================================
// REAL-TIME UPDATES (Batch Events)
// =============================================================================

let batchUpdateUnlisten = null;

async function startBatchUpdateListener() {
    if (batchUpdateUnlisten) {
        return; // Already listening
    }

    try {
        batchUpdateUnlisten = await listen('batch-metrics-update', (event) => {
            // Update comparison table with new data
            updateComparisonTable();
        });
    } catch (error) {
        console.error('Failed to start batch update listener:', error);
    }

    // Also poll comparison table every 2 seconds as fallback
    updateInterval = setInterval(() => {
        updateComparisonTable();
        updateTestLimits();
    }, 2000);
}

function stopBatchUpdateListener() {
    if (batchUpdateUnlisten) {
        batchUpdateUnlisten();
        batchUpdateUnlisten = null;
    }

    if (updateInterval) {
        clearInterval(updateInterval);
        updateInterval = null;
    }
}

// =============================================================================
// EXPORT COMPARATIVE REPORT
// =============================================================================

async function exportComparativeReport() {
    try {
        const report = await invoke('multi_get_comparative_report');

        // Ask user for save location
        const filePath = await save({
            defaultPath: 'comparative-report.html',
            filters: [{
                name: 'HTML',
                extensions: ['html']
            }]
        });

        if (!filePath) {
            return; // User cancelled
        }

        // Generate HTML report
        const html = generateComparativeReportHTML(report);

        // Save file using Tauri command
        await invoke('save_html_report', {
            filePath: filePath,
            htmlContent: html
        });

        alert(i18n.t('messages.reportExportSuccess') + ': ' + filePath);
        hideError();

    } catch (error) {
        showError(i18n.t('messages.reportExportFailed') + ': ' + error);
    }
}

function generateComparativeReportHTML(report) {
    // Generate formatted HTML from ComparativeReport
    const date = new Date(report.test_date).toLocaleString();
    const durationMinutes = Math.floor(report.duration / 60);

    let rankingHTML = '';
    if (report.ranking && report.ranking.length > 0) {
        rankingHTML = report.ranking.map(pool => {
            const scoreClass = pool.overall_score >= 80 ? 'excellent' :
                               pool.overall_score >= 60 ? 'good' :
                               pool.overall_score >= 40 ? 'acceptable' : 'poor';

            return `
                <tr>
                    <td>${pool.rank}</td>
                    <td>${pool.pool_address}</td>
                    <td class="score-${scoreClass}">${pool.overall_score}/100</td>
                    <td>${pool.network_score}/100</td>
                    <td>${pool.server_score}/100</td>
                    <td>${pool.stability_score}/100</td>
                </tr>
            `;
        }).join('');
    } else {
        rankingHTML = '<tr><td colspan="6">No ranking data available</td></tr>';
    }

    return `
<!DOCTYPE html>
<html>
<head>
    <meta charset="UTF-8">
    <title>Multi-Pool Comparative Report</title>
    <style>
        body {
            font-family: Arial, sans-serif;
            max-width: 1200px;
            margin: 20px auto;
            padding: 20px;
            background: #f5f5f5;
        }
        .header {
            background: #2c3e50;
            color: white;
            padding: 20px;
            border-radius: 8px;
            margin-bottom: 20px;
        }
        h1 {
            margin: 0 0 10px 0;
        }
        .info {
            opacity: 0.9;
            font-size: 14px;
        }
        table {
            width: 100%;
            border-collapse: collapse;
            background: white;
            border-radius: 8px;
            overflow: hidden;
            box-shadow: 0 2px 4px rgba(0,0,0,0.1);
            margin-bottom: 20px;
        }
        th {
            background: #34495e;
            color: white;
            padding: 12px;
            text-align: left;
            font-weight: bold;
        }
        td {
            padding: 12px;
            border-bottom: 1px solid #ecf0f1;
        }
        tr:last-child td {
            border-bottom: none;
        }
        tr:hover {
            background: #f8f9fa;
        }
        .score-excellent { color: #27ae60; font-weight: bold; }
        .score-good { color: #3498db; font-weight: bold; }
        .score-acceptable { color: #f39c12; font-weight: bold; }
        .score-poor { color: #e74c3c; font-weight: bold; }
        .recommendation {
            background: #ecf0f1;
            padding: 15px;
            border-radius: 8px;
            margin-bottom: 20px;
        }
        .recommendation h3 {
            margin-top: 0;
            color: #2c3e50;
        }
        .footer {
            text-align: center;
            color: #7f8c8d;
            font-size: 12px;
            margin-top: 30px;
        }
    </style>
</head>
<body>
    <div class="header">
        <h1>🔀 Multi-Pool Comparative Report</h1>
        <div class="info">
            Generated: ${date} | Duration: ${durationMinutes} minutes | Pools tested: ${report.pools_tested}
        </div>
    </div>

    ${report.recommended_primary ? `
    <div class="recommendation">
        <h3>📊 Recommendations</h3>
        <p><strong>Primary Pool:</strong> ${report.ranking.find(p => p.test_id === report.recommended_primary)?.pool_address || 'N/A'}</p>
        ${report.recommended_failover ? `<p><strong>Failover Pool:</strong> ${report.ranking.find(p => p.test_id === report.recommended_failover)?.pool_address || 'N/A'}</p>` : ''}
        ${report.not_recommended && report.not_recommended.length > 0 ? `<p><strong>Not Recommended:</strong> ${report.not_recommended.length} pool(s) scored below 60/100</p>` : ''}
    </div>
    ` : ''}

    <h2>Pool Rankings</h2>
    <table>
        <thead>
            <tr>
                <th>Rank</th>
                <th>Pool Address</th>
                <th>Overall Score</th>
                <th>Network Score</th>
                <th>Server Score</th>
                <th>Stability Score</th>
            </tr>
        </thead>
        <tbody>
            ${rankingHTML}
        </tbody>
    </table>

    <div class="footer">
        🤖 Generated with StratumTester - WhatsminerManager (<a href="https://t.me/WhatsminerManagerBot" target="_blank">t.me/WhatsminerManagerBot</a>)
    </div>
</body>
</html>
    `.trim();
}

// =============================================================================
// UTILITY FUNCTIONS
// =============================================================================

function formatLatency(value) {
    if (value === null || value === undefined) {
        return '--';
    }
    return value.toFixed(1) + ' ms';
}

function calculateOverallRating(row) {
    const ratings = [row.ping_rating, row.stratum_rating, row.server_rating];

    // Count unknown/excellent/good/acceptable/poor
    const counts = {
        Unknown: 0,
        Excellent: 0,
        Good: 0,
        Acceptable: 0,
        Poor: 0,
    };

    ratings.forEach(rating => {
        if (counts[rating] !== undefined) {
            counts[rating]++;
        }
    });

    // Overall rating based on majority
    if (counts.Unknown >= 2) return 'Unknown';
    if (counts.Excellent >= 2) return 'Excellent';
    if (counts.Good >= 2) return 'Good';
    if (counts.Poor >= 2) return 'Poor';
    return 'Acceptable';
}

function translateStatus(status) {
    const statusMap = {
        'Pending': 'Ожидание',
        'Running': 'Запущен',
        'Completed': 'Завершен',
        'Stopped': 'Остановлен',
        'Failed': 'Ошибка',
    };
    return statusMap[status] || status;
}

function translateRating(rating) {
    const ratingMap = {
        'Unknown': 'Нет данных',
        'Excellent': 'Отлично',
        'Good': 'Хорошо',
        'Acceptable': 'Приемлемо',
        'Poor': 'Плохо',
    };
    return ratingMap[rating] || rating;
}

function showError(message) {
    const errorEl = document.getElementById('multi-error');
    errorEl.textContent = message;
    errorEl.style.display = 'block';
}

function hideError() {
    const errorEl = document.getElementById('multi-error');
    errorEl.style.display = 'none';
}

// =============================================================================
// EVENT LISTENERS
// =============================================================================

document.addEventListener('DOMContentLoaded', () => {
    // Navigation
    document.getElementById('switch-to-multi-btn')?.addEventListener('click', switchToMultiPool);
    document.getElementById('back-to-main-btn')?.addEventListener('click', switchToSingleTest);

    // Pool management
    document.getElementById('add-pool-form')?.addEventListener('submit', addPool);

    // Test control
    document.getElementById('multi-start-all-btn')?.addEventListener('click', startAllTests);
    document.getElementById('multi-stop-all-btn')?.addEventListener('click', stopAllTests);
    document.getElementById('multi-export-report-btn')?.addEventListener('click', exportComparativeReport);

    // Download logs
    document.getElementById('multi-download-logs-btn')?.addEventListener('click', async () => {
        try {
            const logPath = await invoke('download_logs');
            alert(`${i18n.t('messages.logsSaved')}:\n${logPath}\n\n${i18n.t('messages.logsViewHint')}`);
        } catch (error) {
            alert(i18n.t('messages.logsDownloadFailed') + ': ' + error);
        }
    });
});

// Export functions for global access (e.g., from onclick handlers)
window.multiPool = {
    removePool,
    updateComparisonTable,
    startAllTests,
    stopAllTests,
};
