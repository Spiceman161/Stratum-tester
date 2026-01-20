#!/bin/bash
# Check ICMP capabilities status for StratumTester binaries
# Shows which ping method (ICMP or TCP) will be used

echo "🔍 Checking ICMP capabilities status..."
echo ""

# Check release binary
if [ -f "src-tauri/target/release/stratum-tester" ]; then
    echo "📦 Release binary (src-tauri/target/release/stratum-tester):"
    caps=$(getcap src-tauri/target/release/stratum-tester 2>/dev/null)
    if [ -n "$caps" ]; then
        echo "   ✅ ICMP ENABLED: $caps"
        echo "   → Will use ICMP ping (most accurate)"
    else
        echo "   ⚠️  ICMP DISABLED: No capabilities set"
        echo "   → Will use TCP ping fallback (+2-5ms)"
        echo "   💡 To enable: sudo ./setup-icmp-linux.sh"
    fi
else
    echo "📦 Release binary: NOT FOUND"
    echo "   Build with: cd src-tauri && cargo build --release"
fi

echo ""

# Check debug binary
if [ -f "src-tauri/target/debug/stratum-tester" ]; then
    echo "🐛 Debug binary (src-tauri/target/debug/stratum-tester):"
    caps=$(getcap src-tauri/target/debug/stratum-tester 2>/dev/null)
    if [ -n "$caps" ]; then
        echo "   ✅ ICMP ENABLED: $caps"
        echo "   → Will use ICMP ping (most accurate)"
    else
        echo "   ⚠️  ICMP DISABLED: No capabilities set"
        echo "   → Will use TCP ping fallback (+2-5ms)"
        echo "   💡 To enable: sudo setcap cap_net_raw+ep src-tauri/target/debug/stratum-tester"
    fi
else
    echo "🐛 Debug binary: NOT FOUND"
    echo "   Build with: cargo build (or run ./dev.sh)"
fi

echo ""
echo "════════════════════════════════════════════════════════"
echo ""
echo "ℹ️  How to interpret:"
echo "   • ICMP ping: Most accurate, requires capabilities"
echo "   • TCP ping:  Good enough (~2-5ms overhead), no setup needed"
echo ""
echo "🚀 To run with current settings:"
echo "   ./dev.sh                                    # Debug mode"
echo "   ./src-tauri/target/release/stratum-tester  # Release mode"
echo ""
