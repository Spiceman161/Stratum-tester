/**
 * StratumTester Latency Chart Module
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
                        label: 'ICMP Пинг',
                        data: [],
                        borderColor: '#eab308', // Yellow (matches HTML report)
                        backgroundColor: 'rgba(234, 179, 8, 0.1)',
                        borderWidth: 2,
                        tension: 0.3,
                        pointRadius: 0, // no points for performance
                        pointHitRadius: 10, // but allow hover detection
                    },
                    {
                        label: 'Stratum Задержка',
                        data: [],
                        borderColor: '#8b5cf6', // Purple (matches HTML report)
                        backgroundColor: 'rgba(139, 92, 246, 0.1)',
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
                            color: '#e0f7ff', // Cyan-white
                            usePointStyle: true,
                            padding: 15,
                            font: {
                                family: 'Rajdhani, sans-serif',
                                size: 13,
                                weight: '600'
                            }
                        }
                    },
                    tooltip: {
                        enabled: true,
                        backgroundColor: 'rgba(10, 14, 26, 0.95)', // Dark with blur effect
                        titleColor: '#00ffff',
                        bodyColor: '#e0f7ff',
                        borderColor: '#00ffff',
                        borderWidth: 1,
                        padding: 12,
                        displayColors: true,
                        titleFont: {
                            family: 'Orbitron, sans-serif',
                            size: 12,
                            weight: 'bold'
                        },
                        bodyFont: {
                            family: 'Rajdhani, sans-serif',
                            size: 13
                        },
                        callbacks: {
                            label: (context) => {
                                const label = context.dataset.label || '';
                                const value = context.parsed.y;
                                if (value === null) return `${label}: N/A`;
                                return `${label}: ${value.toFixed(1)} мс`;
                            }
                        }
                    },
                    annotation: {
                        annotations: {
                            // Threshold lines для границ качества (PRD Section 3.2)
                            threshold50: {
                                type: 'line',
                                yMin: 50,
                                yMax: 50,
                                borderColor: 'rgba(0, 255, 136, 0.4)', // Green - Excellent/Good граница
                                borderWidth: 1,
                                borderDash: [5, 5],
                                label: {
                                    display: true,
                                    content: 'Отлично (< 50мс)',
                                    position: 'end',
                                    backgroundColor: 'rgba(0, 255, 136, 0.8)',
                                    color: '#0a0e1a',
                                    font: {
                                        size: 10,
                                        weight: 'bold',
                                        family: 'Rajdhani, sans-serif'
                                    },
                                    padding: 4,
                                }
                            },
                            threshold100: {
                                type: 'line',
                                yMin: 100,
                                yMax: 100,
                                borderColor: 'rgba(255, 255, 0, 0.4)', // Yellow - Good/Acceptable граница
                                borderWidth: 1,
                                borderDash: [5, 5],
                                label: {
                                    display: true,
                                    content: 'Хорошо (50-100мс)',
                                    position: 'end',
                                    backgroundColor: 'rgba(255, 255, 0, 0.8)',
                                    color: '#0a0e1a',
                                    font: {
                                        size: 10,
                                        weight: 'bold',
                                        family: 'Rajdhani, sans-serif'
                                    },
                                    padding: 4,
                                }
                            },
                            threshold200: {
                                type: 'line',
                                yMin: 200,
                                yMax: 200,
                                borderColor: 'rgba(255, 0, 85, 0.4)', // Red - Acceptable/Poor граница
                                borderWidth: 1,
                                borderDash: [5, 5],
                                label: {
                                    display: true,
                                    content: 'Приемлемо (100-200мс)',
                                    position: 'end',
                                    backgroundColor: 'rgba(255, 0, 85, 0.8)',
                                    color: '#ffffff',
                                    font: {
                                        size: 10,
                                        weight: 'bold',
                                        family: 'Rajdhani, sans-serif'
                                    },
                                    padding: 4,
                                }
                            }
                        }  // Disconnect markers будут добавлены markDisconnection()
                    }
                },
                scales: {
                    x: {
                        type: 'category',
                        display: true,
                        title: {
                            display: true,
                            text: 'Время',
                            color: '#8fb3d1',
                            font: {
                                family: 'Rajdhani, sans-serif',
                                size: 12,
                                weight: '600'
                            }
                        },
                        ticks: {
                            color: '#8fb3d1',
                            maxRotation: 0,
                            autoSkipPadding: 20,
                            font: {
                                family: 'Rajdhani, sans-serif',
                                size: 11
                            },
                            callback: function(value, index) {
                                // Show time labels every 30 seconds
                                if (index % 30 === 0 || index === 0) {
                                    return this.getLabelForValue(value);
                                }
                                return '';
                            }
                        },
                        grid: {
                            color: 'rgba(0, 255, 255, 0.1)',
                        }
                    },
                    y: {
                        type: 'linear',
                        display: true,
                        title: {
                            display: true,
                            text: 'Задержка (мс)',
                            color: '#8fb3d1',
                            font: {
                                family: 'Rajdhani, sans-serif',
                                size: 12,
                                weight: '600'
                            }
                        },
                        ticks: {
                            color: '#8fb3d1',
                            font: {
                                family: 'Rajdhani, sans-serif',
                                size: 11
                            }
                        },
                        grid: {
                            color: 'rgba(0, 255, 255, 0.1)',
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
            network: 'rgba(255, 0, 85, 0.8)',     // Neon red - affects rating
            idle: 'rgba(255, 170, 0, 0.8)',       // Neon yellow - expected behavior
            requested: 'rgba(0, 128, 255, 0.8)',  // Neon blue - planned reconnect
        };

        // Emoji labels for disconnect types
        const labels = {
            network: '🔴 Ошибка сети',
            idle: '🟡 Пул неактивен',
            requested: '🔵 Запрос пула',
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
     * Mark reconnection event on graph
     * Green vertical line indicating successful reconnection
     *
     * @param {number} elapsedSecs - When reconnection occurred
     */
    markReconnection(elapsedSecs) {
        if (!this.chart) return;

        const minutes = Math.floor(elapsedSecs / 60);
        const seconds = elapsedSecs % 60;
        const timeLabel = `${String(minutes).padStart(2, '0')}:${String(seconds).padStart(2, '0')}`;

        const annotationId = `reconnect_${elapsedSecs}`;

        // Add green vertical line for reconnection
        this.chart.options.plugins.annotation.annotations[annotationId] = {
            type: 'line',
            xMin: timeLabel,
            xMax: timeLabel,
            borderColor: 'rgba(34, 197, 94, 0.8)', // Green (#22c55e)
            borderWidth: 2,
            borderDash: [5, 5],
            label: {
                display: true,
                content: '🟢 Переподключено',
                position: 'start',
                backgroundColor: 'rgba(34, 197, 94, 0.8)',
                color: '#f8fafc',
                font: {
                    size: 10,
                    weight: 'bold',
                },
                padding: 4,
                rotation: -90,
            }
        };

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

        // Clear disconnect and reconnect markers, preserve threshold lines
        const annotations = this.chart.options.plugins.annotation.annotations;
        Object.keys(annotations).forEach(key => {
            if (key.startsWith('disconnect_') || key.startsWith('reconnect_')) {
                delete annotations[key];
            }
        });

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
