/**
 * EventLogger - Real-time log display for StratumTester
 *
 * Listens to backend log events and displays them in a scrollable panel.
 * Implements circular buffer (max 500 entries) with auto-scroll.
 */

// Use Tauri global API (no npm package needed)
const { listen } = window.__TAURI__.event;

export class EventLogger {
    /**
     * Create a new EventLogger
     * @param {string} panelId - DOM ID of the log panel container
     */
    constructor(panelId) {
        this.panelId = panelId;
        this.panel = null;
        this.maxEntries = 500;
        this.unlisten = null;
    }

    /**
     * Initialize the logger and start listening for events
     */
    async listen() {
        this.panel = document.getElementById(this.panelId);
        if (!this.panel) {
            console.error(`Log panel with ID "${this.panelId}" not found`);
            return;
        }

        // Listen for log events from backend
        this.unlisten = await listen('app-log-event', (event) => {
            this.addLog(event.payload);
        });

        console.log('EventLogger: Listening for app-log-event');
    }

    /**
     * Add a log entry to the panel
     * @param {Object} logData - Log data from backend
     * @param {string} logData.timestamp - HH:MM:SS format
     * @param {string} logData.level - info, warn, error
     * @param {string} logData.message - Log message
     */
    addLog({ timestamp, level, message }) {
        if (!this.panel) return;

        // Create log entry element
        const entry = document.createElement('div');
        entry.className = `log-entry log-${level}`;

        // Timestamp
        const timeSpan = document.createElement('span');
        timeSpan.className = 'log-time';
        timeSpan.textContent = timestamp;

        // Level badge
        const levelSpan = document.createElement('span');
        levelSpan.className = 'log-level';
        levelSpan.textContent = level.toUpperCase();

        // Message
        const messageSpan = document.createElement('span');
        messageSpan.className = 'log-message';
        messageSpan.textContent = message;

        // Assemble entry
        entry.appendChild(timeSpan);
        entry.appendChild(levelSpan);
        entry.appendChild(messageSpan);

        // Add to panel
        this.panel.appendChild(entry);

        // Implement circular buffer (remove oldest if > maxEntries)
        while (this.panel.children.length > this.maxEntries) {
            this.panel.removeChild(this.panel.firstChild);
        }

        // Auto-scroll to bottom
        this.panel.scrollTop = this.panel.scrollHeight;
    }

    /**
     * Clear all log entries
     */
    clear() {
        if (this.panel) {
            this.panel.innerHTML = '';
        }
    }

    /**
     * Stop listening for events and cleanup
     */
    destroy() {
        if (this.unlisten) {
            this.unlisten();
            this.unlisten = null;
        }
    }
}
