#!/bin/bash
# Development script for Linux - Improved version
# No ICMP capabilities required (uses TCP fallback)
# Automatically starts HTTP server for frontend

set -e

# Change to project root
cd "$(dirname "$0")"

# Ensure PATH includes cargo
export PATH="$HOME/.cargo/bin:$PATH"

echo "🚀 Starting StratumTester development environment..."

# Start HTTP server in background
echo "📡 Starting HTTP server on :1420..."
cd src
python3 -m http.server 1420 > /dev/null 2>&1 &
HTTP_SERVER_PID=$!
cd ..

# Cleanup function
cleanup() {
    echo ""
    echo "🛑 Shutting down..."
    if [ ! -z "$HTTP_SERVER_PID" ]; then
        echo "📡 Stopping HTTP server (PID: $HTTP_SERVER_PID)..."
        kill $HTTP_SERVER_PID 2>/dev/null || true
    fi
    exit 0
}

# Register cleanup on exit
trap cleanup SIGINT SIGTERM EXIT

# Wait for HTTP server to start
sleep 1
echo "✅ HTTP server running at http://localhost:1420"

# Start Tauri dev server
echo "🦀 Starting Tauri dev server..."
echo "⚠️  ICMP may be unavailable - will use TCP fallback for latency measurement"
npx @tauri-apps/cli dev

# Cleanup will be called automatically on exit
