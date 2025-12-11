/**
 * StratumTest Latency Chart Module
 * Real-time visualization of ICMP ping and Stratum latency
 * PRD Section 3.4 (F4.7) - Live graph implementation
 */

/**
 * Latency Chart Manager
 * Handles Chart.js instance and real-time data updates
 */
export class LatencyChart {
    constructor(canvasId) {
        this.canvas = document.getElementById(canvasId);
        this.chart = null;
        this.maxDataPoints = 300; // ~5 minutes at 1 second intervals (PRD: memory efficiency)
        this.disconnectAnnotations = [];

        this.init();
    }

    /**
     * Initialize Chart.js with configuration
     * PRD Section 6.2 - Color palette for chart
     */
    init() {
        const ctx = this.canvas.getContext('2d');

        this.chart = new Chart(ctx, {
            type: 'line',
            data: {
                labels: [], // timestamps
                datasets: [
                    {
                        label: 'ICMP Ping',
                        data: [],
                        borderColor: 'rgb(34, 197, 94)', // --status-excellent green
                        backgroundColor: 'rgba(34, 197, 94, 0.1)',
                        borderWidth: 2,
                        tension: 0.3,
                        pointRadius: 0, // no points for performance
                        pointHitRadius: 10, // but allow hover detection
                    },
                    {
                        label: 'Stratum Latency',
                        data: [],
                        borderColor: 'rgb(59, 130, 246)', // --accent-blue
                        backgroundColor: 'rgba(59, 130, 246, 0.1)',
                        borderWidth: 2,
                        tension: 0.3,
                        pointRadius: 0,
                        pointHitRadius: 10,
                    }
                ]
            },
            options: {
                responsive: true,
                maintainAspectRatio: false,
                interaction: {
                    intersect: false,
                    mode: 'index',
                },
                plugins: {
                    legend: {
                        display: true,
                        position: 'top',
                        labels: {
                            color: '#f8fafc', // --text-primary
                            usePointStyle: true,
                            padding: 15,
                        }
                    },
                    tooltip: {
                        enabled: true,
                        backgroundColor: 'rgba(15, 23, 42, 0.9)', // --bg-primary with opacity
                        titleColor: '#f8fafc',
                        bodyColor: '#f8fafc',
                        borderColor: '#334155',
                        borderWidth: 1,
                        padding: 12,
                        displayColors: true,
                        callbacks: {
                            label: (context) => {
                                const label = context.dataset.label || '';
                                const value = context.parsed.y;
                                if (value === null) return `${label}: N/A`;
                                return `${label}: ${value.toFixed(1)} ms`;
                            }
                        }
                    },
                    annotation: {
                        annotations: {}  // Will be populated by markDisconnection()
                    }
                },
                scales: {
                    x: {
                        type: 'category',
                        display: true,
                        title: {
                            display: true,
                            text: 'Time Elapsed',
                            color: '#94a3b8', // --text-secondary
                        },
                        ticks: {
                            color: '#94a3b8',
                            maxRotation: 0,
                            autoSkipPadding: 20,
                            callback: function(value, index) {
                                // Show time labels every 30 seconds
                                if (index % 30 === 0 || index === 0) {
                                    return this.getLabelForValue(value);
                                }
                                return '';
                            }
                        },
                        grid: {
                            color: 'rgba(148, 163, 184, 0.1)',
                        }
                    },
                    y: {
                        type: 'linear',
                        display: true,
                        title: {
                            display: true,
                            text: 'Latency (ms)',
                            color: '#94a3b8',
                        },
                        ticks: {
                            color: '#94a3b8',
                        },
                        grid: {
                            color: 'rgba(148, 163, 184, 0.1)',
                        },
                        beginAtZero: true,
                        // Add threshold lines for rating boundaries (PRD Section 3.2)
                        suggestedMax: 200,
                    }
                },
                animation: {
                    duration: 0, // Disable animations for real-time performance
                },
            }
        });
    }

    /**
     * Add new measurement to chart
     * PRD Section 3.4 (F4.7) - Real-time updates every second
     *
     * @param {number} elapsedSecs - Seconds since test start
     * @param {number|null} icmpMs - ICMP ping in milliseconds
     * @param {number|null} stratumMs - Stratum latency in milliseconds
     */
    addMeasurement(elapsedSecs, icmpMs, stratumMs) {
        if (!this.chart) return;

        // Format timestamp label (MM:SS format)
        const minutes = Math.floor(elapsedSecs / 60);
        const seconds = elapsedSecs % 60;
        const timeLabel = `${String(minutes).padStart(2, '0')}:${String(seconds).padStart(2, '0')}`;

        // Add data point
        this.chart.data.labels.push(timeLabel);
        this.chart.data.datasets[0].data.push(icmpMs); // ICMP
        this.chart.data.datasets[1].data.push(stratumMs); // Stratum

        // Limit data points to prevent memory overflow
        // PRD Challenge 4: Long test duration memory management
        if (this.chart.data.labels.length > this.maxDataPoints) {
            this.chart.data.labels.shift();
            this.chart.data.datasets[0].data.shift();
            this.chart.data.datasets[1].data.shift();
        }

        // Update chart without animation for smooth real-time updates
        this.chart.update('none');
    }

    /**
     * Mark disconnection event on graph
     * PRD Section 3.4 - Disconnects marked with red vertical lines
     * PRD Section 3.6 - Disconnection classification (Network/Idle/Requested)
     *
     * @param {number} elapsedSecs - When disconnection occurred
     * @param {string} type - 'network' | 'idle' | 'requested'
     */
    markDisconnection(elapsedSecs, type = 'network') {
        if (!this.chart) return;

        const minutes = Math.floor(elapsedSecs / 60);
        const seconds = elapsedSecs % 60;
        const timeLabel = `${String(minutes).padStart(2, '0')}:${String(seconds).padStart(2, '0')}`;

        // Color based on disconnect type (PRD Section 3.6)
        const colors = {
            network: 'rgba(239, 68, 68, 0.7)',    // Red - affects rating
            idle: 'rgba(234, 179, 8, 0.7)',       // Yellow - expected behavior
            requested: 'rgba(59, 130, 246, 0.7)', // Blue - planned reconnect
        };

        // Emoji labels for disconnect types
        const labels = {
            network: '🔴 Network Error',
            idle: '🟡 Pool Idle',
            requested: '🔵 Pool Request',
        };

        const annotationId = `disconnect_${elapsedSecs}`;
        const annotationColor = colors[type] || colors.network;
        const annotationLabel = labels[type] || labels.network;

        // Add annotation using chartjs-plugin-annotation
        // PRD Section 3.4: "Disconnects marked on graph with red vertical lines"
        this.chart.options.plugins.annotation.annotations[annotationId] = {
            type: 'line',
            xMin: timeLabel,
            xMax: timeLabel,
            borderColor: annotationColor,
            borderWidth: 2,
            borderDash: [5, 5],
            label: {
                display: true,
                content: annotationLabel,
                position: 'start',
                backgroundColor: annotationColor,
                color: '#f8fafc',
                font: {
                    size: 10,
                    weight: 'bold',
                },
                padding: 4,
                rotation: -90,
            }
        };

        // Store for reference
        this.disconnectAnnotations.push({
            time: timeLabel,
            type: type,
            color: annotationColor,
        });

        // Update chart to show the new annotation
        this.chart.update('none');
    }

    /**
     * Clear all chart data
     * Used when starting a new test
     */
    clear() {
        if (!this.chart) return;

        this.chart.data.labels = [];
        this.chart.data.datasets[0].data = [];
        this.chart.data.datasets[1].data = [];
        this.disconnectAnnotations = [];

        // Clear all annotation markers
        this.chart.options.plugins.annotation.annotations = {};

        this.chart.update('none');
    }

    /**
     * Destroy chart instance
     * Clean up when component unmounts
     */
    destroy() {
        if (this.chart) {
            this.chart.destroy();
            this.chart = null;
        }
    }

    /**
     * Get current data point count
     * For debugging and monitoring
     */
    getDataPointCount() {
        return this.chart ? this.chart.data.labels.length : 0;
    }

    /**
     * Update max data points limit
     * Allows dynamic adjustment for long tests
     *
     * @param {number} maxPoints - Maximum data points to keep
     */
    setMaxDataPoints(maxPoints) {
        this.maxDataPoints = Math.max(60, maxPoints); // Minimum 1 minute of data
    }
}
