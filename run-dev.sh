#!/bin/bash
# Direct binary runner for Linux - Improved version
# No ICMP capabilities required (uses TCP fallback)
# Automatically starts HTTP server for frontend

set -e

# Change to project root
cd "$(dirname "$0")"

# Ensure PATH includes cargo
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:/usr/local/bin:/usr/bin:/bin"

echo "🚀 Starting StratumTester (direct binary mode)..."

# Check if binary exists, compile if needed
if [ ! -f "src-tauri/target/debug/stratum-tester" ]; then
    echo "🔨 Binary not found, compiling..."
    cd src-tauri
    cargo build 2>&1 | tail -20
    cd ..
fi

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

# Run the binary
echo "🦀 Starting StratumTester..."
echo "⚠️  ICMP may be unavailable - will use TCP fallback for latency measurement"
./src-tauri/target/debug/stratum-tester

# Cleanup will be called automatically on exit
