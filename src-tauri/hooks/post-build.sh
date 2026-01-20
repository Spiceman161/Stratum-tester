#!/bin/bash
# Post-build hook: Set ICMP capabilities on Linux

if [[ "$OSTYPE" == "linux-gnu"* ]]; then
    BINARY="$1"
    echo "Setting ICMP capabilities on $BINARY..."
    sudo setcap cap_net_raw+ep "$BINARY" || echo "Warning: Could not set capabilities (sudo required)"
fi
