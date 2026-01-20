# Linux Setup Guide for StratumTest

## Overview

This document describes Linux-specific setup and features for StratumTest.

**Status:** ✅ **All critical issues resolved** (2026-01-20)
- ICMP fallback now works correctly (TCP-based)
- No more startup panics
- Automated development workflow

## Previous Critical Issues (RESOLVED)

### 1. ICMP Permissions ✅ RESOLVED

**Status:** ✅ **FIXED** - Application now works without ICMP privileges

**What Was Fixed:**
- ✅ `SharedIcmpPinger` made optional in `MultiTestManager`
- ✅ Removed `.expect()` panic in `main.rs`
- ✅ Implemented TCP-based ping fallback (`tcp_ping()`)
- ✅ Graceful degradation when ICMP unavailable

**How It Works Now:**
```rust
// src-tauri/src/multi/manager.rs
let shared_pinger = match SharedIcmpPinger::new().await {
    Ok(pinger) => {
        tracing::info!("✅ ICMP pinger initialized successfully");
        Some(Arc::new(pinger))
    }
    Err(e) => {
        tracing::warn!("⚠️ ICMP unavailable, will use TCP fallback: {}", e);
        None
    }
};
```

**Fallback Behavior:**
- When ICMP unavailable: Uses TCP connect time to measure latency
- Less accurate but requires no special privileges
- Automatically switches - no user configuration needed

**Optional: Enable ICMP for Better Accuracy**
```bash
# Optional - for more accurate latency measurements
sudo sysctl -w net.ipv4.ping_group_range="0 2147483647"

# Make permanent (survives reboot)
echo "net.ipv4.ping_group_range = 0 2147483647" | sudo tee -a /etc/sysctl.conf
```

**Note:** ICMP is recommended but not required. TCP fallback provides reasonable latency estimates.

### 2. Dev Mode HTTP Server ✅ RESOLVED

**Status:** ✅ **AUTOMATED** - Dev scripts now handle HTTP server automatically

**What Was Fixed:**
- ✅ Updated `dev.sh` to automatically start HTTP server
- ✅ Updated `run-dev.sh` for direct binary execution
- ✅ Automatic cleanup on exit (kills HTTP server)

**How It Works Now:**
Simply run the provided script:
```bash
# Option 1: Using Tauri CLI (hot reload)
./dev.sh

# Option 2: Direct binary execution
./run-dev.sh
```

Both scripts:
1. Start HTTP server on :1420 automatically
2. Launch the application
3. Clean up HTTP server on exit (Ctrl+C)

**Manual Method (if needed):**
```bash
# Terminal 1: Start HTTP server
cd src && python3 -m http.server 1420

# Terminal 2: Build and run
cargo tauri dev
```

### 3. Capabilities Reset on Recompilation ✅ NO LONGER NEEDED

**Status:** ✅ **OBSOLETE** - No longer needed with TCP fallback

**Previous Issue:**
`setcap` capabilities were lost after every recompilation, requiring manual re-application.

**Current Solution:**
With TCP fallback implemented, no special capabilities are required.
- App works out of the box on any Linux system
- No sudo required for development
- No per-binary configuration needed

## Complete Development Setup (Linux)

### One-Time Setup

1. **Install Rust:**
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
```

2. **Install Node.js:**
```bash
curl -fsSL https://deb.nodesource.com/setup_lts.x | sudo -E bash -
sudo apt-get install -y nodejs
```

3. **Install Tauri Dependencies:**
```bash
sudo apt-get update
sudo apt-get install -y libwebkit2gtk-4.1-dev libappindicator3-dev \
    librsvg2-dev patchelf libssl-dev build-essential
```

4. **Install Tauri CLI:**
```bash
npm install --save-dev @tauri-apps/cli
```

5. **Optional: Enable ICMP for Better Accuracy:**
```bash
# Optional - for more accurate latency measurements
sudo sysctl -w net.ipv4.ping_group_range="0 2147483647"

# Make permanent (survives reboot)
echo "net.ipv4.ping_group_range = 0 2147483647" | sudo tee -a /etc/sysctl.conf
```

**Note:** This step is optional. The app works without ICMP using TCP fallback.

### Daily Development Workflow

**Recommended: Use provided scripts**
```bash
# Option 1: Tauri dev mode (with hot reload)
./dev.sh

# Option 2: Direct binary execution
./run-dev.sh
```

Both scripts automatically:
- Start HTTP server on :1420
- Launch application
- Clean up on exit

**Manual Method (if needed)**
```bash
# Terminal 1: Start HTTP server
cd src && python3 -m http.server 1420

# Terminal 2: Build and run
cd src-tauri
cargo build
cd ..
./src-tauri/target/debug/stratum-tester
```

**Production Build**
```bash
export PATH="$HOME/.cargo/bin:$PATH"
cd src-tauri
cargo build --release
cd ..
./src-tauri/target/release/stratum-tester
```

## What Changed for Linux Support

### Files Modified

**Core Changes:**
- [`src-tauri/src/multi/tcp_ping.rs`](src-tauri/src/multi/tcp_ping.rs) - NEW: TCP-based ping fallback
- [`src-tauri/src/multi/manager.rs`](src-tauri/src/multi/manager.rs) - Made ICMP optional, added TCP fallback
- [`src-tauri/src/multi/mod.rs`](src-tauri/src/multi/mod.rs) - Exported `tcp_ping` function
- [`src-tauri/src/main.rs`](src-tauri/src/main.rs) - Removed `.expect()` panic

**Dev Scripts:**
- [`dev.sh`](dev.sh) - Updated: Auto-start HTTP server, no ICMP required
- [`run-dev.sh`](run-dev.sh) - Updated: Direct binary execution with HTTP server

**Documentation:**
- [`LINUX_SETUP.md`](LINUX_SETUP.md) - This file: Updated with resolution status
- [`NEW_CHAT_CONTEXT.md`](NEW_CHAT_CONTEXT.md) - Context for new sessions

### Recommended: CI/CD for Cross-Platform Testing

**Future improvement:** Add GitHub Actions workflow to test on:
- ✅ Linux (Ubuntu 22.04 LTS) - primary target
- ⏳ Windows 10/11 - verify no regression
- ⏳ macOS (if supported)

## Current Limitations

1. ✅ ~~ICMP requires sysctl change~~ - **RESOLVED**: TCP fallback works without privileges
2. ✅ ~~Dev server manual~~ - **RESOLVED**: Automated via dev scripts
3. ⚠️ **No hot-reload for frontend** - Frontend changes require app restart
4. ⚠️ **TCP ping less accurate** - Recommend enabling ICMP for production use (optional)

## Verification Checklist

After setup, verify:
- [x] `cargo check` passes
- [x] `cargo build --release` succeeds
- [x] App starts without panic (no .expect() crash)
- [x] TCP fallback works when ICMP unavailable
- [ ] Run `./dev.sh` - app starts and loads UI
- [ ] HTTP server on :1420 serves `src/index.html`
- [ ] App window opens without "Connection refused" error
- [ ] UI loads with proper styling and i18n
- [ ] Can switch between English/Russian languages
- [ ] Console shows "ICMP pinger initialized" OR "will use TCP fallback"

## Troubleshooting

**Q: "Connection refused" in app window**
- Check HTTP server: `curl http://localhost:1420/`
- Restart app after starting server
- Verify `tauri.conf.json` has `devUrl` set

**Q: App crashes with "ICMP unavailable"**
- Run: `sudo sysctl -w net.ipv4.ping_group_range="0 2147483647"`
- Check: `cat /proc/sys/net/ipv4/ping_group_range`

**Q: "cargo: command not found"**
- Run: `source $HOME/.cargo/env`
- Add to `~/.bashrc` for persistence

**Q: Capabilities lost after recompile**
- Use sysctl approach instead of setcap
- Or: Add post-build hook in Tauri config

## Future Improvements

1. **Code-level fixes:**
   - Implement proper ICMP fallback to TCP
   - Add platform detection for privilege requirements
   - Create automated setup script for Linux

2. **Development experience:**
   - Add hot-reload for frontend changes
   - Integrate HTTP server into `beforeDevCommand`
   - Add Linux-specific documentation to CLAUDE.md

3. **Distribution:**
   - Create `.deb` package with proper capabilities
   - Add AppImage support (portable)
   - Document installation for other distros

## Contact

For issues specific to Linux support, tag commits with `[linux]` and document in this file.

---

**Last Updated:** 2026-01-20
**Tested On:** Linux Mint 22.3 (Ubuntu 24.04 base), Kernel 6.14.0-37-generic
