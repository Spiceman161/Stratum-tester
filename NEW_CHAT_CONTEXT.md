# Context for New Chat: Linux Migration Issues

## Quick Summary

StratumTest project was recently migrated from Windows to Linux Mint 22.3. Several critical issues were discovered and temporarily resolved. This document provides context for continuing work.

## Current Status

✅ **Working:**
- Development environment fully set up (Rust, Node.js, Tauri CLI)
- Application compiles and runs successfully
- UI translation system (English/Russian) implemented and visible
- HTTP dev server workaround in place

❌ **Broken (Needs Code Fixes):**
- ICMP ping requires system-wide sysctl change (not portable)
- Application panics on startup if ICMP unavailable (no actual TCP fallback despite message)
- Dev mode requires manual HTTP server

## Critical Issues Discovered

### Issue #1: ICMP Fallback is Fake (PRIORITY: CRITICAL)

**Location:** `src-tauri/src/multi/manager.rs:71-74`

**Problem:**
```rust
let shared_pinger = SharedIcmpPinger::new().await.map_err(|e| {
    eprintln!("ICMP pinger unavailable (will use TCP fallback): {}", e);
    format!("ICMP unavailable: {}", e)
})?;  // ❌ This ? operator causes panic!
```

The code prints "will use TCP fallback" but actually crashes with `?` operator. The panic happens at `main.rs:314` where `MultiTestManager::default().await.expect()` is called.

**Impact:** App won't start on fresh Linux systems without manual sysctl configuration.

**Current Workaround:**
```bash
sudo sysctl -w net.ipv4.ping_group_range="0 2147483647"
```

**Proper Fix Needed:**
1. Make `SharedIcmpPinger` optional in `MultiTestManager` struct
2. Change `main.rs:314` from `.expect()` to proper error handling
3. Implement actual TCP-based ping fallback when ICMP fails
4. Update all ping call sites to handle optional ICMP

### Issue #2: Dev Server Configuration

**Location:** `src-tauri/tauri.conf.json`

**Current Config:**
```json
{
  "build": {
    "devUrl": "http://localhost:1420",
    "frontendDist": "../src"
  }
}
```

**Problem:** Frontend is static HTML/JS but `devUrl` requires external HTTP server.

**Current Workaround:**
```bash
cd src && python3 -m http.server 1420 &
```

**Proper Fix Options:**
1. Add `beforeDevCommand: "python3 -m http.server 1420 --directory ../src"` to config
2. OR: Use release build mode which uses `frontendDist` directly
3. OR: Set up proper dev bundler (Vite/Webpack) if future features need it

### Issue #3: No Cross-Platform Testing

**Problem:** Code was developed on Windows, untested on Linux until now.

**Fix Needed:**
- Add CI/CD pipeline (GitHub Actions) for Linux builds
- Document Windows-specific vs Linux-specific behavior
- Test ICMP fallback on both platforms

## Quick Start Commands (Linux)

**First Time Setup:**
```bash
# Enable ICMP (one-time, survives reboot)
echo "net.ipv4.ping_group_range = 0 2147483647" | sudo tee -a /etc/sysctl.conf
sudo sysctl -p

# Verify Rust/Node installed (see LINUX_SETUP.md if not)
rustc --version
node --version
```

**Daily Development:**
```bash
# Terminal 1: Start HTTP server for frontend
cd src && python3 -m http.server 1420

# Terminal 2: Build and run app
cd src-tauri && cargo build && cd .. && ./src-tauri/target/debug/stratum-tester
```

## Files Changed During Linux Migration

- `src-tauri/tauri.conf.json` - Added `devUrl` for dev mode
- `LINUX_SETUP.md` - Created (detailed guide)
- System config: `/etc/sysctl.conf` - Added ICMP permission

## Recommended Next Steps

**For Code Quality:**
1. Fix ICMP fallback (Priority: CRITICAL)
   - Read `LINUX_SETUP.md` section "Priority 1: Fix ICMP Fallback"
   - Refactor `MultiTestManager::new()` to handle ICMP failure gracefully
   - Add tests for ICMP unavailable scenario

2. Improve dev experience
   - Automate HTTP server startup in `beforeDevCommand`
   - Add hot-reload for frontend changes

3. Add CI/CD for Linux
   - Test builds on Ubuntu 22.04 in GitHub Actions
   - Verify ICMP fallback works without sysctl

**For Documentation:**
1. Update `CLAUDE.md` with Linux-specific notes
2. Add "Linux Support" section to README
3. Create issue templates for platform-specific bugs

## Current Git Branch

Branch: `claude/add-ui-translation-TzlZa`

Recent commits:
- c95a321 - Fix i18n Russian translations and add tests + documentation
- b17b5df - Add UI translation system with English language support

## How to Use This Context

**When starting new chat, provide this prompt:**

```
I'm working on StratumTest, a Tauri desktop app that was recently migrated from Windows to Linux.

Current Status:
- App runs but has CRITICAL bug: ICMP fallback is fake - code panics instead of falling back to TCP
- Using temporary sysctl workaround: net.ipv4.ping_group_range = 0 2147483647
- Dev mode requires manual HTTP server on :1420

Key Files:
- src-tauri/src/multi/manager.rs:71-74 - Fake fallback location
- src-tauri/src/main.rs:314 - Panic point
- LINUX_SETUP.md - Full context document

I need help with: [describe your task]

Read LINUX_SETUP.md first for full context.
```

## Important Notes

- ⚠️ Don't commit `tauri.conf.json` changes without documenting dev server requirement
- ⚠️ Test all ICMP-related changes on system WITHOUT sysctl modification
- ⚠️ Document any new Linux-specific requirements in LINUX_SETUP.md
- ✅ Use `cargo check` before committing (verified working)
- ✅ i18n system is working - English/Russian translations load correctly

## System Info (for reproducibility)

```
OS: Linux Mint 22.3 (Ubuntu 24.04 base)
Kernel: 6.14.0-37-generic
Rust: 1.92.0
Node: v18.19.1
Tauri CLI: 2.9.6
```

---

**Created:** 2026-01-20
**Purpose:** Provide context for new chat sessions after Linux migration
**See Also:** LINUX_SETUP.md (detailed guide), CLAUDE.md (project guide)
