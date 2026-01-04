# Real-time Dashboard (Frontend)

**Files:**
- `src/scripts/chart.js` - LatencyChart class
- `src/scripts/main.js` - Dashboard integration & metrics polling
- `src/index.html` - Dashboard UI structure & Chart.js CDN
- `src/styles/main.css` - Dashboard styling (see architecture docs)

**Purpose:** Live visualization of connection quality metrics with Chart.js real-time graph, status indicators, and metrics cards

**Dependencies:**
- [Chart.js 4.4.0](https://www.chartjs.org/) - Via CDN
- [Tauri IPC Interface](../architecture/tauri-ipc-interface.md) - Backend communication
- [Core Data Models](01-core-data-models.md) - CurrentMetrics, TestReport
- [Metrics Collection](20-metrics-collection.md) - ICMP & Stratum latency sources

## Overview

The Real-time Dashboard is the **Testing State** (State 2) of the StratumTester application, displaying live metrics as the connection quality test runs. It implements PRD Section 3.4 requirements for real-time monitoring with:

- **Live latency graph** showing ICMP ping and Stratum latency over time
- **Metrics cards** with color-coded ratings (Excellent/Good/Acceptable/Poor)
- **Connection status** indicator (Connected/Disconnected)
- **Test progress** timer (elapsed/total duration)
- **Event counters** (jobs received, disconnects, jitter)
- **Disconnection markers** on graph (red vertical indicators)

**Frontend Architecture:**
```
┌─────────────────────────────────────────────────────────────┐
│                    Frontend (WebView)                        │
├─────────────────────────────────────────────────────────────┤
│  Dashboard Screen (dashboard-screen)                         │
│  ┌────────────────────┐  ┌────────────────────────────────┐ │
│  │  Metrics Polling   │  │      LatencyChart Class        │ │
│  │  (every 1 second)  │  │                                │ │
│  │                    │  │  • Chart.js instance           │ │
│  │  get_current_      │──►  • addMeasurement()            │ │
│  │  metrics()         │  │  • markDisconnection()         │ │
│  │                    │  │  • Memory management (300pts)  │ │
│  └────────────────────┘  └────────────────────────────────┘ │
│           │                           │                      │
│           ▼                           ▼                      │
│  ┌─────────────────────────────────────────────────────────┐│
│  │           DOM Updates (metrics cards, status)           ││
│  └─────────────────────────────────────────────────────────┘│
└─────────────────────────────────────────────────────────────┘
                          │
                          ▼ (Tauri IPC)
┌─────────────────────────────────────────────────────────────┐
│                  Backend (Rust - Tauri)                      │
│  ┌─────────────────────────────────────────────────────────┐│
│  │  get_current_metrics(sessionId) → CurrentMetrics        ││
│  │  • connectionActive, elapsedSecs                        ││
│  │  • icmpCurrentMs, stratumCurrentMs                      ││
│  │  • jobsReceived, totalDisconnects                       ││
│  └─────────────────────────────────────────────────────────┘│
└─────────────────────────────────────────────────────────────┘
```

## Key Components

### Class: `LatencyChart`

**File:** `src/scripts/chart.js`

**Purpose:** Manages Chart.js instance for real-time latency visualization with dual datasets (ICMP ping and Stratum latency)

**Constructor:**
```javascript
new LatencyChart(canvasId)
```

**Parameters:**
- `canvasId`: String - DOM element ID of the canvas (e.g., `"latency-chart"`)

**Properties:**
- `canvas`: HTMLCanvasElement - Canvas DOM element
- `chart`: Chart - Chart.js instance (initialized in `init()`)
- `maxDataPoints`: Number - Memory limit for data points (default: 300 = ~5 minutes at 1s intervals)
- `disconnectAnnotations`: Array - Stored disconnection markers (for future annotation plugin)

**Example:**
```javascript
// Initialize chart on canvas element
const latencyChart = new LatencyChart('latency-chart');

// Add measurement every second
latencyChart.addMeasurement(
    elapsedSecs,    // 42
    icmpMs,         // 47.2
    stratumMs       // 52.8
);

// Mark disconnection event
latencyChart.markDisconnection(120, 'network'); // Red marker at 2:00

// Clear for new test
latencyChart.clear();
```

---

### Method: `init()`

**Purpose:** Initializes Chart.js instance with StratumTester-specific configuration

**Called by:** Constructor (automatic initialization)

**Chart.js Configuration:**
- **Type:** Line chart with 2 datasets
- **Datasets:**
  - ICMP Ping: Green (`rgb(34, 197, 94)`) - PRD Section 6.2 `--status-excellent`
  - Stratum Latency: Blue (`rgb(59, 130, 246)`) - PRD Section 6.2 `--accent-blue`
- **Tension:** 0.3 (smooth curves)
- **Point radius:** 0 (performance optimization - no visible points)
- **Point hit radius:** 10 (hover detection area)

**Scales:**
- **X-axis:** Time labels in MM:SS format (shows every 30 seconds)
- **Y-axis:** Latency in milliseconds (starts at 0, suggested max 200ms)

**Tooltip Configuration:**
- Dark theme background (`rgba(15, 23, 42, 0.9)`)
- Displays value in `XX.X ms` format
- Handles null values with "N/A"

**Animation:** Disabled (`duration: 0`) for real-time performance

**PRD Compliance:**
- PRD Section 3.4 (F4.7): Live graph implementation
- PRD Section 6.2: Color palette matching

---

### Method: `addMeasurement(elapsedSecs, icmpMs, stratumMs)`

**Purpose:** Adds new data point to graph and triggers chart update

**Arguments:**
- `elapsedSecs`: Number - Seconds since test start (e.g., 120 for 2:00)
- `icmpMs`: Number | null - ICMP ping latency in milliseconds
- `stratumMs`: Number | null - Stratum response latency in milliseconds

**Behavior:**
1. Formats timestamp label as `MM:SS` (e.g., `"02:00"`)
2. Appends data point to both datasets
3. Enforces `maxDataPoints` limit (shifts oldest point if exceeded)
4. Updates chart with `'none'` animation mode (smooth real-time updates)

**Memory Management:**
```javascript
// PRD Challenge 4: Long test duration memory management
if (this.chart.data.labels.length > this.maxDataPoints) {
    this.chart.data.labels.shift();
    this.chart.data.datasets[0].data.shift(); // ICMP
    this.chart.data.datasets[1].data.shift(); // Stratum
}
```

**Example:**
```javascript
// Called from main.js updateMetrics() every 1 second
latencyChart.addMeasurement(
    metrics.elapsedSecs,      // 42
    metrics.icmpCurrentMs,    // 47.2 (or null if unavailable)
    metrics.stratumCurrentMs  // 52.8 (or null if unavailable)
);
```

**PRD Compliance:**
- PRD Section 3.4 (F4.7): Real-time updates every second
- PRD Section 3.2 (F2.1, F2.2): Dual latency display

---

### Method: `markDisconnection(elapsedSecs, type)`

**Purpose:** Marks disconnection event on graph with color-coded indicator

**Arguments:**
- `elapsedSecs`: Number - When disconnection occurred
- `type`: String - Disconnection type: `'network'` | `'idle'` | `'requested'`

**Disconnection Colors (PRD Section 3.6):**
- `'network'`: `rgba(239, 68, 68, 0.3)` - Red (affects rating)
- `'idle'`: `rgba(234, 179, 8, 0.3)` - Yellow (expected behavior)
- `'requested'`: `rgba(59, 130, 246, 0.3)` - Blue (planned reconnect)

**Current Implementation:**
Stores annotation data for future use. Full visual marking requires Chart.js annotation plugin (planned enhancement).

**Example:**
```javascript
// Detect disconnection in main.js
if (previousConnectionState === true && metrics.connectionActive === false) {
    latencyChart.markDisconnection(metrics.elapsedSecs, 'network');
}
```

**PRD Compliance:**
- PRD Section 3.4: Disconnects marked on graph
- PRD Section 3.6: Disconnection classification

---

### Method: `clear()`

**Purpose:** Clears all chart data for new test session

**Behavior:**
- Removes all labels and data points
- Clears disconnection annotations
- Updates chart display (empty graph)

**Called by:**
- `newTestBtn` click handler
- Test start handler (if chart already exists)

**Example:**
```javascript
// Start new test
if (latencyChart) {
    latencyChart.clear();
} else {
    latencyChart = new LatencyChart('latency-chart');
}
```

---

### Method: `destroy()`

**Purpose:** Destroys Chart.js instance and releases resources

**Called by:** Component unmount or cleanup

**Example:**
```javascript
// Cleanup when changing screens
if (latencyChart) {
    latencyChart.destroy();
    latencyChart = null;
}
```

---

### Utility Methods

#### `getDataPointCount()`
**Returns:** Number - Current data point count (for debugging)

#### `setMaxDataPoints(maxPoints)`
**Purpose:** Dynamically adjust memory limit
**Arguments:** `maxPoints`: Number - New maximum (minimum 60)

---

## Dashboard Integration (main.js)

### Metrics Polling Loop

**Function:** `startMetricsPolling()`

**Purpose:** Polls backend every 1 second for current metrics and updates UI

**Implementation:**
```javascript
function startMetricsPolling() {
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
    }, 1000); // 1-second interval
}
```

**PRD Compliance:**
- PRD Section 3.4 (F4.1-F4.8): All real-time requirements
- PRD Section 3.2: 1-second measurement interval

---

### UI Update Function

**Function:** `updateMetrics(metrics)`

**Purpose:** Updates all dashboard UI elements with latest metrics

**Updates:**
1. **Connection Status Indicator**
   - Green dot + "Connected" when `metrics.connectionActive === true`
   - Red dot + "Disconnected" when `metrics.connectionActive === false`

2. **Timer Display**
   - Formats elapsed seconds as `MM:SS`
   - Example: `15:42 / 1:00:00`

3. **Metrics Cards** (ICMP, Stratum, Uptime)
   - Value display (e.g., `47.1 ms`)
   - Color-coded rating badge
   - Rating text (Excellent/Good/Acceptable/Poor)

4. **Event Counters**
   - Jobs received
   - Total disconnects
   - Jitter (if available)

5. **Latency Chart**
   - Calls `latencyChart.addMeasurement()`

**Metrics Card Example:**
```javascript
// Update ICMP metric card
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
```

---

### Rating Calculation

**Function:** `calculateRating(value, type)`

**Purpose:** Maps metric values to rating categories per PRD Section 3.2

**Thresholds (Latency):**
- Excellent: `< 50ms`
- Good: `50-100ms`
- Acceptable: `100-200ms`
- Poor: `> 200ms`

**Thresholds (Uptime):**
- Excellent: `> 99.9%`
- Good: `99-99.9%`
- Acceptable: `95-99%`
- Poor: `< 95%`

**Returns:** String - Rating class name (`'excellent'`, `'good'`, `'acceptable'`, `'poor'`)

**CSS Classes (PRD Section 6.2):**
```css
.rating-excellent { color: #22c55e; } /* Green */
.rating-good      { color: #84cc16; } /* Lime */
.rating-acceptable{ color: #eab308; } /* Yellow */
.rating-poor      { color: #ef4444; } /* Red */
```

---

### Disconnection Detection

**Function:** `detectConnectionStateChange(metrics)`

**Purpose:** Detects connection state transitions and marks on graph

**Implementation:**
```javascript
let previousConnectionState = null;

function detectConnectionStateChange(metrics) {
    if (previousConnectionState === null) {
        previousConnectionState = metrics.connectionActive;
        return;
    }

    // Disconnection detected
    if (previousConnectionState === true && metrics.connectionActive === false) {
        if (latencyChart) {
            // Mark on graph (type detection will be enhanced with backend classification)
            latencyChart.markDisconnection(metrics.elapsedSecs, 'network');
        }
    }

    previousConnectionState = metrics.connectionActive;
}
```

**Enhancement Planned:**
Backend will provide disconnect type classification (Network Error/Pool Idle/Pool Requested) in future iteration.

**PRD Compliance:**
- PRD Section 3.6: Disconnection classification
- PRD Section 3.4: Visual marking on graph

---

## HTML Structure

**File:** `src/index.html`

**Dashboard Screen:**
```html
<div id="dashboard-screen" class="screen">
    <!-- Header: Pool info, status, timer -->
    <div class="dashboard-header">...</div>

    <!-- Metrics Cards -->
    <div class="metrics-cards">
        <div class="metric-card">
            <div class="metric-label">ICMP Ping</div>
            <div class="metric-value" id="icmp-value">-- ms</div>
            <div class="metric-rating" id="icmp-rating"></div>
        </div>
        <!-- Stratum, Uptime cards... -->
    </div>

    <!-- Stats Row -->
    <div class="stats-row">
        <span>Jobs: <strong id="jobs-count">0</strong></span>
        <span>Disconnects: <strong id="disconnect-count">0</strong></span>
        <span>Jitter: <strong id="jitter-value">-- ms</strong></span>
    </div>

    <!-- Chart Container -->
    <div class="chart-container">
        <canvas id="latency-chart"></canvas>
    </div>

    <!-- Stop Button -->
    <button class="btn btn-secondary" id="stop-test-btn">Stop Test</button>
</div>
```

**Chart.js CDN:**
```html
<head>
    <!-- Chart.js for live latency graph (PRD Section 3.4, 4.1) -->
    <script src="https://cdn.jsdelivr.net/npm/chart.js@4.4.0/dist/chart.umd.min.js"></script>
</head>
```

**Module Loading:**
```html
<script src="scripts/main.js" type="module"></script>
```

---

## Chart Configuration Details

### Dataset Configuration

**ICMP Ping Dataset:**
```javascript
{
    label: 'ICMP Ping',
    data: [],
    borderColor: 'rgb(34, 197, 94)',        // --status-excellent green
    backgroundColor: 'rgba(34, 197, 94, 0.1)',
    borderWidth: 2,
    tension: 0.3,
    pointRadius: 0,
    pointHitRadius: 10
}
```

**Stratum Latency Dataset:**
```javascript
{
    label: 'Stratum Latency',
    data: [],
    borderColor: 'rgb(59, 130, 246)',       // --accent-blue
    backgroundColor: 'rgba(59, 130, 246, 0.1)',
    borderWidth: 2,
    tension: 0.3,
    pointRadius: 0,
    pointHitRadius: 10
}
```

### X-Axis Configuration

**Label Format:** MM:SS (minutes:seconds)

**Tick Callback:**
```javascript
ticks: {
    callback: function(value, index) {
        // Show time labels every 30 seconds
        if (index % 30 === 0 || index === 0) {
            return this.getLabelForValue(value);
        }
        return '';
    }
}
```

**Example Labels:**
```
00:00, 00:30, 01:00, 01:30, 02:00, ...
```

### Y-Axis Configuration

**Range:** 0ms to 200ms (suggested max, auto-scales)

**Grid:** Light gray with low opacity (`rgba(148, 163, 184, 0.1)`)

**Title:** "Latency (ms)"

---

## Memory Management

**Challenge:** Long tests (24 hours = 86,400 data points) can cause memory issues

**Solution:** Rolling window with `maxDataPoints` limit

**Default:** 300 points = 5 minutes of data at 1-second intervals

**Behavior:**
```javascript
// When maxDataPoints exceeded, oldest point is removed
if (this.chart.data.labels.length > this.maxDataPoints) {
    this.chart.data.labels.shift();
    this.chart.data.datasets[0].data.shift();
    this.chart.data.datasets[1].data.shift();
}
```

**Tradeoffs:**
- ✅ Prevents memory overflow
- ✅ Maintains smooth real-time performance
- ❌ Older data not visible in live view (available in final report)

**Alternative (future):** Adaptive downsampling (aggregate to 10s/1m intervals after threshold)

**PRD Reference:** PRD Challenge 4 - Long test duration memory management

---

## PRD Requirements Mapping

### Section 3.4 (Real-time Dashboard)

| Requirement | Implementation | Status |
|-------------|----------------|--------|
| F4.1 - Connection status display | Green/red status dot + text | ✅ Complete |
| F4.2 - Current ICMP/Stratum values | Metrics cards with live updates | ✅ Complete |
| F4.3 - Test timer (elapsed/total) | MM:SS format, 1s updates | ✅ Complete |
| F4.4 - Jobs received counter | Stats row counter | ✅ Complete |
| F4.5 - Disconnects counter | Stats row counter | ✅ Complete |
| F4.6 - Current uptime | Metrics card with % | ✅ Complete |
| F4.7 - Live latency graph | Chart.js dual-line graph | ✅ Complete |
| F4.8 - Stop test button | Stop button with handler | ✅ Complete |

### Section 6.2 (Color Palette)

| Color Variable | Usage | Implementation |
|----------------|-------|----------------|
| `--status-excellent` (#22c55e) | ICMP line color | ✅ Chart dataset |
| `--accent-blue` (#3b82f6) | Stratum line color | ✅ Chart dataset |
| `--bg-primary` (#0f172a) | Tooltip background | ✅ Tooltip config |
| `--text-primary` (#f8fafc) | Tooltip text | ✅ Tooltip config |
| `--text-secondary` (#94a3b8) | Axis labels | ✅ Scales config |

### Section 4.1 (Technology Choices)

| Component | Technology | Implementation |
|-----------|------------|----------------|
| Charts | Chart.js 4.4.0 | ✅ CDN in index.html |
| Frontend | Vanilla JavaScript | ✅ ES6 modules |
| Framework | Tauri 2.x | ✅ IPC commands |

---

## Testing

**Manual Test Scenarios:**

1. **Chart Initialization:**
   - Start test → Chart appears with empty datasets
   - Verify axes labels, legend, grid styling

2. **Real-time Updates:**
   - Observe data points appearing every second
   - Verify ICMP (green) and Stratum (blue) lines
   - Check tooltip on hover shows correct values

3. **Memory Management:**
   - Run test > 5 minutes (300 seconds)
   - Verify oldest points are removed
   - Monitor browser memory usage (should stabilize)

4. **Disconnection Marking:**
   - Stop pool connection manually
   - Verify disconnection annotation stored
   - Check console for markDisconnection() call

5. **Rating Colors:**
   - Inject metrics with different latency values
   - Verify color changes: <50ms green, 50-100ms lime, 100-200ms yellow, >200ms red

6. **Screen Transitions:**
   - Start test → Check dashboard appears
   - Stop test → Check report appears
   - New test → Check chart clears

**Browser Developer Tools:**
```javascript
// Check chart state
window.latencyChart = latencyChart; // Expose globally
latencyChart.getDataPointCount();   // Check point count
```

---

## Configuration

**Chart.js CDN Version:** 4.4.0
- Source: `https://cdn.jsdelivr.net/npm/chart.js@4.4.0/dist/chart.umd.min.js`
- Build: UMD (universal module definition)

**Polling Interval:** 1000ms (1 second)
- Defined in `startMetricsPolling()`

**Max Data Points:** 300
- Configurable via `setMaxDataPoints()`
- Default: 5 minutes of data

**Chart Update Mode:** `'none'`
- Disables animations for smooth real-time performance

---

## Future Enhancements

1. **Annotation Plugin:**
   - Add `chartjs-plugin-annotation` for visual disconnect markers
   - Draw vertical lines at disconnection timestamps
   - Color-code by disconnect type (red/yellow/blue)

2. **Adaptive Downsampling:**
   - After 1 hour: aggregate to 10-second intervals
   - After 6 hours: aggregate to 1-minute intervals
   - Preserve full data in backend, downsample for UI

3. **Zoom/Pan:**
   - Add `chartjs-plugin-zoom` for interactive exploration
   - Allow users to zoom into specific time ranges

4. **Export Chart as Image:**
   - Use `chart.toBase64Image()` for standalone graph export
   - Include in PNG/PDF reports

5. **Threshold Lines:**
   - Add horizontal lines at rating boundaries (50ms, 100ms, 200ms)
   - Visual reference for quality thresholds

---

## Related Modules

- [Core Data Models](01-core-data-models.md) - CurrentMetrics, TestReport structures
- [Tauri IPC Interface](../architecture/tauri-ipc-interface.md) - get_current_metrics command
- [Metrics Collection](20-metrics-collection.md) - ICMP and Stratum latency measurement
- [Stratum V1 Client](10-stratum-v1-client.md) - Source of Stratum latency data

---

## Cross-References

**PRD Sections:**
- Section 3.2 - Dual Latency Monitoring (threshold values)
- Section 3.4 - Real-time Dashboard (F4.1-F4.8 requirements)
- Section 3.6 - Disconnection Classification (disconnect type colors)
- Section 4.1 - Technology Choices (Chart.js selection)
- Section 6.2 - Color Palette (CSS variables)

**Architecture:**
- Frontend uses ES6 modules (`type="module"`)
- No build process (vanilla JS per tauri.conf.json)
- Chart.js loaded via CDN (offline support planned)

---

**Last Updated:** Iteration 4 - Real-time Dashboard Implementation
**Lines of Code:** 254 (chart.js) + 409 (main.js integration)
**Next Iteration:** Report Generation with Chart Export (Iteration 6)
