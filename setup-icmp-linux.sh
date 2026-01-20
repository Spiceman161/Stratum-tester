#!/bin/bash
# Setup ICMP capabilities for StratumTester on Linux
# This script grants CAP_NET_RAW capability to the compiled binary,
# allowing ICMP ping without running as root.
#
# Usage:
#   sudo ./setup-icmp-linux.sh [release|debug|both]
#
# Examples:
#   sudo ./setup-icmp-linux.sh          # Auto-detect and apply
#   sudo ./setup-icmp-linux.sh both     # Apply to both release and debug
#   sudo ./setup-icmp-linux.sh debug    # Only debug binary
#
# Note: You need to re-run this script after every rebuild!

set -e

MODE="${1:-auto}"

echo "🔧 Setting up ICMP capabilities for StratumTester on Linux"
echo ""

# Check if running with sudo
if [ "$EUID" -ne 0 ]; then
    echo "❌ Error: This script must be run with sudo"
    echo "   Usage: sudo ./setup-icmp-linux.sh [release|debug|both]"
    exit 1
fi

# Check if setcap is available
if ! command -v setcap &> /dev/null; then
    echo "❌ Error: 'setcap' command not found"
    echo "   Install it with: sudo apt install libcap2-bin"
    exit 1
fi

# Function to apply capabilities
apply_caps() {
    local binary_path="$1"
    local binary_type="$2"

    if [ -f "$binary_path" ]; then
        echo "$binary_type Found: $binary_path"
        echo "🔑 Granting CAP_NET_RAW capability..."
        setcap cap_net_raw+ep "$binary_path"
        echo "✅ Verified: $(getcap $binary_path)"
        echo ""
        return 0
    else
        echo "$binary_type Not found: $binary_path"
        echo ""
        return 1
    fi
}

# Apply based on mode
APPLIED=0

if [ "$MODE" == "both" ]; then
    # Apply to both
    apply_caps "src-tauri/target/release/stratum-tester" "📦 Release binary:" && APPLIED=$((APPLIED+1))
    apply_caps "src-tauri/target/debug/stratum-tester" "🐛 Debug binary:" && APPLIED=$((APPLIED+1))

elif [ "$MODE" == "release" ]; then
    # Release only
    apply_caps "src-tauri/target/release/stratum-tester" "📦 Release binary:" && APPLIED=$((APPLIED+1))

elif [ "$MODE" == "debug" ]; then
    # Debug only
    apply_caps "src-tauri/target/debug/stratum-tester" "🐛 Debug binary:" && APPLIED=$((APPLIED+1))

else
    # Auto-detect: prefer release, fallback to debug
    if ! apply_caps "src-tauri/target/release/stratum-tester" "📦 Release binary:"; then
        if ! apply_caps "src-tauri/target/debug/stratum-tester" "🐛 Debug binary:"; then
            echo "❌ Error: No binaries found!"
            echo "   Please build the project first:"
            echo "   cd src-tauri && cargo build --release   # for release"
            echo "   cd src-tauri && cargo build              # for debug"
            exit 1
        else
            APPLIED=1
        fi
    else
        APPLIED=1
    fi
fi

if [ $APPLIED -eq 0 ]; then
    echo "❌ No binaries were found or configured"
    exit 1
fi

echo "✅ ICMP capabilities successfully configured for $APPLIED binary(ies)!"
echo ""
echo "ℹ️  Important notes:"
echo "   • This setting persists until you rebuild the binary"
echo "   • Re-run this script after 'cargo build' or 'cargo build --release'"
echo "   • The application will now use ICMP ping instead of TCP fallback"
echo ""
echo "🚀 You can now run the app normally:"
echo "   ./dev.sh                                    # Development (uses debug binary)"
echo "   ./src-tauri/target/release/stratum-tester  # Release mode"
echo ""
echo "💡 To check current status: ./check-icmp.sh"
echo ""
