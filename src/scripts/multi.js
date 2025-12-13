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

const { invoke, listen } = window.__TAURI__.core;
const { save } = window.__TAURI__.dialog;

// =============================================================================
// STATE MANAGEMENT
// =============================================================================

let pools = new Map(); // test_id -> pool_info
let updateInterval = null;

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
}

function switchToSingleTest() {
    document.getElementById('multi-pool-screen').classList.remove('active');
    document.getElementById('config-screen').classList.add('active');

    // Stop listening
    stopBatchUpdateListener();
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
            showError('Maximum 10 tests reached. Remove a test to add another.');
            return;
        }
    } catch (error) {
        showError('Failed to check test limits: ' + error);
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
        showError('Failed to add pool: ' + error);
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
        showError('Failed to remove pool: ' + error);
    }
}

// =============================================================================
// TEST CONTROL
// =============================================================================

async function startAllTests() {
    if (pools.size === 0) {
        showError('No pools added. Add at least one pool to start testing.');
        return;
    }

    try {
        const testIds = await invoke('multi_start_all_tests');
        console.log(`Started ${testIds.length} tests`);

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
        showError('Failed to start tests: ' + error);
    }
}

async function stopAllTests() {
    try {
        await invoke('multi_stop_all_tests');
        console.log('Stopped all tests');

        // Update all pool statuses
        pools.forEach(pool => {
            pool.status = 'Completed';
        });

        updateComparisonTable();
        hideError();
    } catch (error) {
        showError('Failed to stop tests: ' + error);
    }
}

// =============================================================================
// UI UPDATES
// =============================================================================

async function updateTestLimits() {
    try {
        const limits = await invoke('multi_get_test_limits');

        document.getElementById('current-tests').textContent = limits.currentTests;
        document.getElementById('max-tests').textContent = limits.maxTests;
        document.getElementById('memory-used').textContent = limits.memoryUsedMb.toFixed(1);
        document.getElementById('memory-limit').textContent = limits.memoryLimitMb;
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
                        No pools added. Use the form above to add up to 10 pools.
                    </td>
                </tr>
            `;
            return;
        }

        tbody.innerHTML = rows.map(row => {
            // Update local pool info
            const pool = pools.get(row.testId);
            if (pool) {
                pool.status = row.status;
            }

            return `
                <tr class="pool-row" data-test-id="${row.testId}">
                    <td class="pool-address">
                        ${row.poolAddress}:${row.port}
                    </td>
                    <td>
                        <span class="status-badge status-${row.status.toLowerCase()}">
                            ${row.status}
                        </span>
                    </td>
                    <td class="metric-cell">
                        <div class="metric-value">${formatLatency(row.currentPingMs)}</div>
                        <div class="metric-avg">(avg: ${row.avgPingMs.toFixed(1)})</div>
                        <span class="rating-badge rating-${row.pingRating.toLowerCase()}">
                            ${row.pingRating}
                        </span>
                    </td>
                    <td class="metric-cell">
                        <div class="metric-value">${formatLatency(row.currentStratumMs)}</div>
                        <div class="metric-avg">(avg: ${row.avgStratumMs.toFixed(1)})</div>
                        <span class="rating-badge rating-${row.stratumRating.toLowerCase()}">
                            ${row.stratumRating}
                        </span>
                    </td>
                    <td class="metric-cell">
                        <div class="metric-value">${formatLatency(row.currentServerMs)}</div>
                        <div class="metric-avg">(avg: ${row.avgServerMs.toFixed(1)})</div>
                        <span class="rating-badge rating-${row.serverRating.toLowerCase()}">
                            ${row.serverRating}
                        </span>
                    </td>
                    <td class="uptime-cell">
                        ${row.uptimePercent.toFixed(2)}%
                    </td>
                    <td class="errors-cell">
                        <span class="${row.networkErrors > 0 ? 'error-count' : ''}">${row.networkErrors}</span>
                    </td>
                    <td class="rating-cell">
                        <div class="overall-rating rating-${row.pingRating.toLowerCase()}">
                            ${calculateOverallRating(row)}
                        </div>
                    </td>
                    <td class="actions-cell">
                        <button
                            class="btn btn-xs btn-danger"
                            onclick="window.multiPool.removePool('${row.testId}')"
                            ${row.status === 'Running' ? 'disabled' : ''}
                        >
                            Remove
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
            console.log('Batch update received:', event.payload.length, 'pools');

            // Update comparison table with new data
            updateComparisonTable();
        });

        console.log('Started listening for batch-metrics-update events');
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
        console.log('Stopped listening for batch updates');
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

        // Save file (TODO: Need to implement save_file command or use filesystem API)
        console.log('Comparative report generated:', report);
        alert('Comparative report export not yet implemented (TODO)');

    } catch (error) {
        showError('Failed to export report: ' + error);
    }
}

function generateComparativeReportHTML(report) {
    // TODO: Generate formatted HTML from ComparativeReport
    // Similar to report generation in single-pool testing
    return '<html>...</html>';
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
    const ratings = [row.pingRating, row.stratumRating, row.serverRating];

    // Count excellent/good/acceptable/poor
    const counts = {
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
    if (counts.Excellent >= 2) return 'Excellent';
    if (counts.Good >= 2) return 'Good';
    if (counts.Poor >= 2) return 'Poor';
    return 'Acceptable';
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
});

// Export functions for global access (e.g., from onclick handlers)
window.multiPool = {
    removePool,
    updateComparisonTable,
    startAllTests,
    stopAllTests,
};
