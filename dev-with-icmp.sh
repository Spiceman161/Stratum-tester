#!/bin/bash
# Development script for Linux with automatic ICMP setup
# Automatically applies capabilities after each build

set -e

# Change to project root
cd "$(dirname "$0")"

# Ensure PATH includes cargo
export PATH="$HOME/.cargo/bin:$PATH"

echo "🚀 Starting StratumTester development environment (with ICMP)..."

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

# Custom build hook to apply capabilities after compilation
echo "🦀 Starting Tauri dev server with ICMP capabilities..."
echo "💡 Capabilities will be applied automatically after each rebuild"

# Create a wrapper that applies capabilities after build
cd src-tauri

# Start Tauri dev with a hook
cargo watch -x 'build' -s 'sudo setcap cap_net_raw+ep target/debug/stratum-tester 2>/dev/null || true' &
CARGO_WATCH_PID=$!

# Wait a bit for initial build
sleep 3

# Apply capabilities to initial build
if [ -f "target/debug/stratum-tester" ]; then
    echo "🔑 Applying ICMP capabilities to debug binary..."
    sudo setcap cap_net_raw+ep target/debug/stratum-tester 2>/dev/null && \
        echo "✅ ICMP enabled for this session" || \
        echo "⚠️  Could not enable ICMP, using TCP fallback"
fi

# Run the application
cargo run --no-default-features

# Cleanup will be called automatically on exit
