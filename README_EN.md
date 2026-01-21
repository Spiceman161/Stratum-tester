# StratumTester

<div align="center">

**Desktop application for diagnosing mining pool connection quality without GPU load**

🇬🇧 English | [🇷🇺 Русский](README.md)

[![License: PolyForm Noncommercial](https://img.shields.io/badge/License-PolyForm%20Noncommercial-blue.svg)](LICENSE)
[![GitHub Release](https://img.shields.io/github/v/release/Spiceman161/Stratum-tester?include_prereleases)](https://github.com/Spiceman161/Stratum-tester/releases)
[![Build Status](https://github.com/Spiceman161/Stratum-tester/workflows/Build%20and%20Security%20Check/badge.svg)](https://github.com/Spiceman161/Stratum-tester/actions)
[![Tests](https://github.com/Spiceman161/Stratum-tester/workflows/Tests%20and%20Quality%20Checks/badge.svg)](https://github.com/Spiceman161/Stratum-tester/actions)

[![Tauri](https://img.shields.io/badge/Tauri-2.0-blue.svg)](https://tauri.app/)
[![Rust](https://img.shields.io/badge/Rust-2021-orange.svg)](https://www.rust-lang.org/)
[![Platform](https://img.shields.io/badge/Platform-Windows%20%7C%20Linux%20%7C%20macOS-lightgrey)](https://github.com/Spiceman161/Stratum-tester#installation)

[Features](#features) • [Installation](#installation) • [Usage](#usage) • [Documentation](#documentation) • [FAQ](#faq)

</div>

---

## Overview

**StratumTester** is a desktop application for Windows, Linux, and macOS designed to diagnose mining pool connection quality without GPU load. The application emulates Stratum V1/V2 clients, measures network and application-level latency, and generates detailed color-coded reports to help identify connection issues before they affect your mining farm.

### Why StratumTester?

Miners often face stale share problems and profitability loss due to unstable pool connections. Traditional diagnostics are extremely difficult because:

- **ICMP ping inaccuracy**: Standard ICMP ping often doesn't reflect real Stratum protocol latency and doesn't show application-level issues.
- **DPI and blocking**: Modern networks increasingly experience issues caused by DPI (Deep Packet Inspection) systems and "whitelists". These restrictions can selectively affect Stratum traffic, which is impossible to detect with regular tools.
- **Hidden problems**: Many network anomalies are intermittent and only revealed by continuous long-term testing (from several hours to a day).
- **Test complexity**: Full testing usually requires running miners with full hardware load, which is inconvenient for quick diagnostics.

**StratumTester allows you not only to choose the optimal server, but also objectively compare different connection routes and blocking bypass methods (VPN, proxy, etc.), finding the most stable option for your farm.**

**To solve these problems, StratumTester provides:**

- ✅ Stratum V1/V2 client emulation without computational load
- ✅ Dual monitoring: network ping + application-level latency
- ✅ Long-term testing (up to 24 hours) with detailed logging
- ✅ Visual reports with quality ratings and recommendations
- ✅ Multi-pool comparison (test up to 10 pools simultaneously)

---

## Features

### 🔌 Core Functionality

#### 1. **Stratum Client Emulation**
- Full Stratum V1 protocol support (mining.subscribe, mining.authorize, mining.notify)
- Stratum V2 protocol support with binary framing
- Automatic keep-alive for session maintenance
- Intelligent auto-reconnection with exponential backoff
- Comprehensive connection event logging

#### 2. **Dual Latency Monitoring**
- **ICMP Ping**: Network round-trip time (every 1 second)
- **Stratum Latency**: Application-level response time measurement
- Real-time min/avg/max/jitter calculation for both metrics
- Packet loss tracking
- **TCP Ping**: Fallback monitoring method when ICMP is blocked

#### 3. **Test Configuration**
- Simple pool setup (address, port, worker name, password)
- Protocol selection (Stratum V1 / V2)
- Flexible test duration (from 1 minute to 24 hours)
- 8 preset durations + custom option
- Input validation with clear error messages

#### 4. **Real-time Dashboard**
- Real-time connection status indicator
- Current ICMP ping and Stratum latency display
- Test timer (elapsed / remaining)
- Job counter (received from pool)
- Disconnection counter with classification
- Session uptime percentage
- **Live latency graph** (Chart.js) with dual lines
- Stop test button for early termination

#### 5. **Intelligent Disconnection Classification** ⭐
Distinguishes between different types of disconnections:
- 🔴 **Network Errors** - Real connection problems (affects rating)
- 🟡 **Pool Idle Timeout** - Expected behavior when not submitting shares (neutral)
- 🔵 **Pool Requested** - Planned reconnections initiated by pool (neutral)

This ensures diagnostic accuracy - idle timeouts don't lower connection quality rating.

#### 6. **Pool Server Assessment** ⭐
- **Server processing time** calculation (Stratum response - ICMP RTT)
- Protocol capability detection (mining extensions, vardiff, etc.)
- Server software identification
- Performance evaluation independent of your network quality

#### 7. **Detailed Test Reports**
- Color-coded quality ratings (Excellent/Good/Acceptable/Poor)
- Overall connection score (0-100)
- Detailed metrics breakdown:
  - Network quality (ICMP ping, packet loss, jitter)
  - Server performance (processing time, protocol capabilities)
  - Connection stability (uptime, classified disconnections)
- Full-period latency graph with disconnection markers
- Detailed disconnection log with timestamps and classification
- Export formats: **PDF**, **PNG**, **HTML**

#### 8. **Multi-Pool Testing** ⭐
- Test up to 10 pools simultaneously
- Real-time comparison table
- Shared ICMP pinger (efficient resource usage)
- UI update batching (500ms) for smooth operation
- Adaptive memory management for 24-hour tests
- **Comparative report** with pool ranking and recommendations

---

## Screenshots

### Main Screen
![Main Screen](docs/screenshots/screen_main.png)
*Test configuration and pool selection interface*

### Latency Graph
![Latency Graph](docs/screenshots/screen_graf.png)
*Real-time metrics monitoring with dual latency graph (ICMP and Stratum)*

### Test Report
![Test Report](docs/screenshots/report.png)
*Detailed color-coded connection quality report with ratings*

### Multi-Pool Testing
![Multi-Pool Testing](docs/screenshots/screen_multitest.png)
*Simultaneous testing of multiple pools with comparison table*

---

## Installation

### System Requirements

- **OS**: Windows 10/11 (64-bit), Linux (Ubuntu 22.04+), macOS 10.15+
- **RAM**: 256 MB minimum, 512 MB recommended for multi-pool tests
- **Disk**: 50 MB free space
- **Network**: Active internet connection
- **Privileges**:
  - Windows: Administrator rights (for ICMP ping)
  - Linux: Not required (automatic TCP fallback), optionally CAP_NET_RAW for ICMP
  - macOS: sudo for ICMP or automatic TCP fallback

### Download

1. Download the latest release from [Releases](https://github.com/Spiceman161/Stratum-tester/releases)
2. Extract `StratumTester.exe` to any folder
3. Run as administrator (Right-click → "Run as administrator")

### 🍎 For macOS Users

Due to Apple security requirements (mandatory paid code signing), we don't provide automatic macOS builds in releases. However, you can easily and freely build the application yourself on your Mac.

#### 1. System Preparation
You'll need standard developer tools:

1. **Xcode Command Line Tools**:
   Open the "Terminal" app and enter:
   ```bash
   xcode-select --install
   ```
   Follow the instructions in the window that appears.

2. **Rust** (programming language):
   Enter in Terminal:
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

3. **Node.js** (for interface):
   Download and install the **LTS** version from [nodejs.org](https://nodejs.org/).

#### 2. Building the Application
Execute these commands in Terminal (copy one at a time):

```bash
# 1. Download the code
git clone https://github.com/Spiceman161/Stratum-tester.git
cd Stratum-tester

# 2. Install dependencies
npm install

# 3. Run the build
npm run tauri build
```

☕ Building will take 5-10 minutes.

#### 3. Launch
After build completion, your application will be at:
`src-tauri/target/release/bundle/macos/StratumTester.app`

You can drag this file to the Applications folder.

**⚠️ Important on first launch:**
Since you built the app yourself rather than downloading from App Store, macOS may request confirmation.
1. Find `StratumTester` in Applications folder.
2. Click the icon with the **RIGHT** mouse button (or Ctrl+click).
3. Select **Open** from context menu.
4. In the window that appears, click **Open** again.
This only needs to be done once. The app will open normally afterwards.

---

### 🐧 For Linux Users

Official support provided for Ubuntu 22.04 LTS and newer.

#### Quick Start (no sudo!)

StratumTester automatically uses **TCP ping fallback** if ICMP is unavailable. This means you can run the application **without administrator rights**:

```bash
# 1. Clone repository
git clone https://github.com/Spiceman161/Stratum-tester.git
cd Stratum-tester

# 2. Install dependencies (one time)
sudo apt-get update
sudo apt-get install -y libwebkit2gtk-4.1-dev build-essential \
    curl wget file libssl-dev libgtk-3-dev \
    libayatana-appindicator3-dev librsvg2-dev

# 3. Run dev server (WITHOUT sudo!)
./dev.sh
```

**Note:** TCP ping measures TCP connection time instead of ICMP Echo. The difference is ~2-5ms, which is negligible for pool diagnostics.

#### Enable ICMP (optional)

For more accurate measurements via ICMP, use the capability setup script:

```bash
# 1. Build the project
cd src-tauri
cargo build --release
cd ..

# 2. Set capabilities (requires sudo ONCE)
sudo ./setup-icmp-linux.sh

# 3. Run WITHOUT sudo
./dev.sh
```

**⚠️ Important:** Capabilities are reset on rebuild! After each `cargo build`, you need to re-run `setup-icmp-linux.sh`.

#### Build Release Version

```bash
# Build .deb and AppImage
npm run tauri build

# Ready files in:
# src-tauri/target/release/bundle/deb/
# src-tauri/target/release/bundle/appimage/
```

📚 **Full documentation:** [docs/LINUX-SETUP.md](docs/LINUX-SETUP.md) - troubleshooting, ICMP/TCP differences, setup for other distributions.

---

## Usage

### Quick Start

1. **Launch the application**
   - Run `StratumTester.exe` as administrator

2. **Configure the test**
   - **Pool address**: Enter hostname or pool IP (e.g., `eu.stratum.slushpool.com`)
   - **Port**: Pool port (default: 3333 for V1, 3336 for V2)
   - **Worker**: Your worker name (format: `wallet.worker` or `username.worker`)
   - **Password**: Usually "x" (optional, default value provided)
   - **Protocol**: Select Stratum V1 or V2
   - **Duration**: Choose from 1 min to 24 hours

3. **Start the test**
   - Click "Start Test"
   - Monitor real-time metrics on dashboard
   - Graph shows ICMP (blue) and Stratum (red) latency
   - Disconnection events marked with red vertical lines

4. **View report**
   - Test completes automatically or click "Stop Test"
   - Review color-coded report with quality ratings
   - Export to PDF/PNG/HTML for sharing

### Multi-Pool Testing

1. Switch to "Multi-Pool" tab
2. Add up to 10 pool configurations
3. Click "Start All" for simultaneous testing
4. Compare results in real-time table
5. Generate comparative report with pool rankings

### Recommended Pools for Testing

| Pool | Stratum V1 | Stratum V2 |
|------|-----------|-----------|
| Braiins Pool | `stratum+tcp://stratum.braiins.com:3333` | `stratum+tcp://stratum.braiins.com:3336` |
| ViaBTC | `stratum+tcp://btc.viabtc.com:3333` | N/A |
| F2Pool | `stratum+tcp://btc.f2pool.com:3333` | N/A |
| Antpool | `stratum+tcp://stratum.antpool.com:3333` | N/A |

---

## Interpreting Results

### Latency Ratings

| Metric | Excellent | Good | Acceptable | Poor |
|--------|----------|------|-----------|------|
| **Latency** | < 50ms | 50-100ms | 100-200ms | > 200ms |
| **Packet Loss** | 0% | < 0.5% | 0.5-1% | > 1% |
| **Jitter** | < 10ms | 10-20ms | 20-50ms | > 50ms |
| **Uptime** | > 99.9% | 99-99.9% | 95-99% | < 95% |

### Server Processing Time

This metric shows how fast the pool server responds, independent of your network quality:

- **< 20ms** (Excellent): Fast server, low load
- **20-50ms** (Good): Normal operation
- **50-100ms** (Acceptable): Server under load
- **> 100ms** (Poor): Overloaded or slow server

### Disconnection Types

- 🔴 **Network Error**: Real connection problem - check your internet/provider
- 🟡 **Pool Idle Timeout**: Expected - pool disconnects miners not submitting shares
- 🔵 **Pool Requested**: Planned reconnection - pool maintenance or load balancing

**Note**: Only network errors affect stability rating.

---

## Documentation

Detailed documentation available in `docs/` directory:

- **[PRD.md](docs/PRD.md)** - Complete product requirements
- **[TESTING-GUIDE.md](docs/TESTING-GUIDE.md)** - Test coverage and results
- **[API-INDEX.md](docs/API-INDEX.md)** - Module documentation index
- **[modules/](docs/modules/)** - Detailed module documentation

### Architecture Highlights

- **Frontend**: HTML5 + Vanilla JavaScript + Chart.js 4.4.0
- **Backend**: Rust with Tokio async runtime
- **Framework**: Tauri 2.0 (secure, lightweight desktop apps)
- **Protocols**: Stratum V1 (JSON-RPC), Stratum V2 (binary + Noise encryption)
- **Testing**: 658+ unit and integration tests (92%+ coverage)

---

## FAQ

### Q: Why does the pool disconnect after ~10 minutes?

**A:** This is expected behavior. Since StratumTester doesn't submit shares (mining computation results), most pools disconnect idle workers after ~600 seconds (10 minutes) to save resources. This is classified as **Pool Idle Timeout** (🟡 yellow) and does NOT affect your connection quality rating.

### Q: Do I need to enter a real wallet address?

**A:** No. You can use any valid worker name (e.g., `test.worker1`). StratumTester doesn't submit shares, so the wallet address doesn't matter for diagnostics.

### Q: Why run as administrator?

**A (Windows):** Administrator rights are required to create raw ICMP sockets for ping functionality. Without admin rights, ICMP ping won't work (graceful degradation - Stratum latency monitoring still works).

**A (Linux):** On Linux you can run **without sudo**! The application automatically uses TCP ping fallback, which doesn't require special rights. To enable ICMP, use the `setup-icmp-linux.sh` script (see [docs/LINUX-SETUP.md](docs/LINUX-SETUP.md)).

### Q: Can I test multiple pools simultaneously?

**A:** Yes! Use the Multi-Pool tab to test up to 10 pools simultaneously. The application efficiently shares resources (single ICMP socket, UI update batching) for low CPU and memory consumption.

### Q: Is my password safe?

**A:** Yes. Passwords are:
- Stored only in memory during test session
- Never written to disk
- Hidden in logs (shown as `[REDACTED]`)
- Only transmitted to the pool you configured

### Q: What's the difference between ICMP ping and Stratum latency?

**A:**
- **ICMP Ping**: Network round-trip time (layer 3) - most accurate method
- **TCP Ping** (fallback): TCP connection establishment time - adds ~2-5ms to measurement
- **Stratum Latency**: Application-level response time, including pool server processing

The difference between ping (ICMP or TCP) and Stratum shows **server processing time**.

**Linux:** TCP ping is used by default (no rights required). ICMP can be enabled via capabilities.

### Q: Does this work with ASIC miners or GPUs?

**A:** StratumTester is a **diagnostic tool only**. It doesn't perform actual mining and doesn't control hardware. Use it to test pool quality before configuring your miners.

---

## Troubleshooting

### Problem: "ICMP ping failed"

**Causes**:
1. Not running as administrator
2. ICMP blocked by firewall or pool

**Solutions**:
- Run as administrator
- Check Windows Firewall settings
- If pool blocks ICMP, Stratum latency monitoring still works

### Problem: "Connection timeout"

**Causes**:
1. Incorrect pool address/port
2. Pool unavailable or down
3. Firewall blocking outgoing connections

**Solutions**:
- Verify pool address and port are correct
- Ensure pool is online (check pool website)
- Temporarily disable firewall for testing

### Problem: "Authorization failed"

**Causes**:
1. Incorrect worker name format
2. Pool requires specific worker format

**Solutions**:
- Check pool documentation for worker name format
- Try format: `username.worker` or `wallet.worker`
- Ensure password is correct (usually "x")

### Problem: High memory consumption during 24-hour tests

**Expected behavior**: StratumTester uses adaptive thinning:
- 0-1 hour: 1 second intervals
- 1-6 hours: 10 second intervals
- 6-24 hours: 60 second intervals

Memory limit: 512 MB total. If exceeded, you'll see a warning.

---

## Known Limitations

1. **Stratum V2 Noise encryption**: Currently stubbed (plaintext mode). Full Noise Protocol encryption planned for future release.
2. **Pool presets**: Manual entry required. Built-in pool list planned for v1.1.
3. **Platform**:
   - Windows 10/11: Fully supported, ready-made builds available in releases
   - Linux (Ubuntu 22.04+): Supported, automatic builds via GitHub Actions
   - macOS: Supported, manual build required (see instructions in README)

---

## Security

StratumTester security is ensured by several key factors:

- **Open source**: You download the application directly from GitHub. All code is transparent, and any user can verify the absence of trojans, backdoors, or other vulnerabilities.
- **No "junkware"**: Unlike many free mining utilities, StratumTester contains no intrusive ads, hidden installers, or third-party add-ons. You don't need to verify checksums if you take binaries from official repository releases.
- **Community and LLM verification**: If you don't have deep technical knowledge, you can analyze this repository's source code using modern LLMs (e.g., Claude or ChatGPT) to verify its safety.
- **VirusTotal**: We monitor compiled version scan results. Currently, the application is flagged as "suspicious" by only 3 out of 72 antiviruses on [virustotal.com](https://www.virustotal.com/). For software emulating miner operation (which often triggers false positives), this is an excellent indicator of code cleanliness.

---

## Contributing

Contributions are welcome! Please:

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'Add amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

See [PRD.md](docs/PRD.md) to understand project architecture.

---

## Related Projects

### 🤖 WhatsminerManager

**Manage your ASIC Whatsminer remotely via Telegram**

The bot that inspired this project! Get pool diagnostics, hashrate monitoring, and remote control of your miners through a simple Telegram interface.

👉 **[t.me/WhatsminerManagerBot](https://t.me/WhatsminerManagerBot)**

Features:
- Real-time hashrate monitoring
- Backup pool management
- Temperature and error alerts
- Remote reboot and configuration
- Multi-miner dashboard

---

## License

This project is licensed under **PolyForm Noncommercial 1.0.0**.

### What does this mean in simple terms?

✅ **You can:**
- Freely use the program for personal purposes
- Study and modify the source code
- Share the program with friends and colleagues
- Use for testing and diagnostics of your mining farms
- Create derivative works for non-commercial purposes
- Use for educational and research purposes

❌ **You cannot:**
- Sell the program or its modifications
- Use in commercial services without permission
- Include in paid products
- Provide as a commercial service (SaaS)

**For commercial use**, contact the author for a separate license.

Full license text: [LICENSE](LICENSE) | [PolyForm Project](https://polyformproject.org/licenses/noncommercial/1.0.0)

---

## Acknowledgments

**StratumTester** is developed and maintained by the StratumTester team.

- **Architecture and design**: Based on Bitcoin Stratum V1/V2 specifications
- **Inspired by**: [2miners/stratum-ping](https://github.com/2miners/stratum-ping)
- **Built with**: [Tauri](https://tauri.app/), [Rust](https://www.rust-lang.org/), [Chart.js](https://www.chartjs.org/)

Special thanks to the mining community for feedback and testing.

---

## Support

- **Issues**: [GitHub Issues](https://github.com/Spiceman161/Stratum-tester/issues)
- **Documentation**: [docs/](docs/)
- **Community**: Join mining forums and share your experience

---

<div align="center">

**Made with ❤️ for the Bitcoin mining community**

Star ⭐ this repository if StratumTester helped you optimize your mining farm!

</div>
