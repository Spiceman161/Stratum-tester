# StratumTest

<div align="center">

**A desktop diagnostic tool for testing mining pool connection quality without GPU load**

[![License: PolyForm Noncommercial](https://img.shields.io/badge/License-PolyForm%20Noncommercial-blue.svg)](LICENSE)
[![Tauri](https://img.shields.io/badge/Tauri-2.0-blue.svg)](https://tauri.app/)
[![Rust](https://img.shields.io/badge/Rust-2021-orange.svg)](https://www.rust-lang.org/)

[Features](#features) • [Installation](#installation) • [Usage](#usage) • [Documentation](#documentation) • [FAQ](#faq)

</div>

---

## Overview

**StratumTest** is a Windows desktop application designed to diagnose mining pool connection quality without placing load on your GPU. It emulates Stratum V1/V2 clients, measures network and application-level latency, and generates detailed color-coded reports to help you identify connectivity issues before they affect your mining operation.

### Why StratumTest?

Miners often face problems with stale shares and lost profitability due to unstable pool connections. Traditional diagnostics are difficult because:

- Standard ICMP ping doesn't reflect real Stratum protocol latency
- Testing requires running an actual miner with hardware load
- No simple tool exists for long-term connection stability monitoring

**StratumTest solves these problems** by providing:

- ✅ Stratum V1/V2 client emulation without computational load
- ✅ Dual monitoring: network ping + application-level latency
- ✅ Long-duration testing (up to 24 hours) with detailed logging
- ✅ Visual reports with quality ratings and recommendations
- ✅ Multi-pool comparison (test up to 10 pools simultaneously)

---

## Features

### 🔌 Core Features

#### 1. **Stratum Client Emulation**
- Full Stratum V1 protocol support (mining.subscribe, mining.authorize, mining.notify)
- Stratum V2 protocol support with binary framing
- Automatic keep-alive to maintain session
- Intelligent auto-reconnect with exponential backoff
- Comprehensive connection event logging

#### 2. **Dual Latency Monitoring**
- **ICMP Ping**: Network-level round-trip time (every 1 second)
- **Stratum Latency**: Application-level response time measurement
- Real-time calculation of min/avg/max/jitter for both metrics
- Packet loss tracking
- TCP ping fallback when ICMP is blocked (planned)

#### 3. **Test Configuration**
- Easy pool configuration (address, port, worker name, password)
- Protocol selection (Stratum V1 / V2)
- Flexible test duration (1 minute to 24 hours)
- 8 preset durations + custom option
- Input validation with clear error messages

#### 4. **Real-time Dashboard**
- Live connection status indicator
- Current ICMP ping and Stratum latency display
- Test timer (elapsed / remaining)
- Job counter (tasks received from pool)
- Disconnect counter with classification
- Session uptime percentage
- **Live latency graph** (Chart.js) with dual lines
- Stop test button for early termination

#### 5. **Intelligent Disconnection Classification** ⭐
Distinguishes between different types of connection drops:
- 🔴 **Network Errors** - Real connectivity problems (affects rating)
- 🟡 **Pool Idle Timeouts** - Expected behavior when not submitting shares (neutral)
- 🔵 **Pool Requested** - Planned reconnections initiated by pool (neutral)

This ensures diagnostic accuracy - idle timeouts don't incorrectly penalize connection quality.

#### 6. **Pool Server Assessment** ⭐
- **Server Processing Time** calculation (Stratum response - ICMP RTT)
- Protocol capability detection (mining extensions, vardiff, etc.)
- Server software identification
- Performance rating independent of your network quality

#### 7. **Comprehensive Test Reports**
- Color-coded quality ratings (Excellent/Good/Acceptable/Poor)
- Overall connection score (0-100)
- Detailed metrics breakdown:
  - Network Quality (ICMP ping, packet loss, jitter)
  - Server Performance (processing time, protocol capabilities)
  - Connection Stability (uptime, classified disconnections)
- Full-duration latency graph with disconnect markers
- Detailed disconnection log with timestamps and classifications
- Export formats: **PDF**, **PNG**, **HTML**

#### 8. **Multi-Pool Testing** ⭐
- Test up to 10 pools simultaneously
- Real-time comparison table
- Shared ICMP pinger (efficient resource usage)
- UI update batching (500ms) for smooth performance
- Adaptive memory management for 24-hour tests
- **Comparative Report** with pool ranking and recommendations

---

## Screenshots

### Dashboard
![Dashboard](docs/screenshots/dashboard.png)
*Real-time metrics monitoring with dual-latency graph*

### Test Report
![Report](docs/screenshots/report.png)
*Comprehensive color-coded quality report*

### Multi-Pool Comparison
![Multi-Pool](docs/screenshots/multi-pool.png)
*Compare up to 10 pools side-by-side*

---

## Installation

### System Requirements

- **OS**: Windows 10/11 (64-bit)
- **RAM**: 256 MB minimum, 512 MB recommended for multi-pool tests
- **Disk**: 50 MB free space
- **Network**: Active internet connection
- **Privileges**: Administrator rights (required for ICMP ping)

### Download

1. Download the latest release from [Releases](https://github.com/Spiceman161/Stratum-tester/releases)
2. Extract `StratumTest.exe` to any folder
3. Run as Administrator (right-click → "Run as administrator")

### Building from Source

Requirements:
- Rust 1.70+ ([rustup.rs](https://rustup.rs/))
- Node.js 18+ (for frontend dependencies)
- Tauri CLI

```bash
# Clone repository
git clone https://github.com/Spiceman161/Stratum-tester.git
cd Stratum-tester

# Build Tauri app
cd src-tauri
cargo tauri build

# Executable will be in: src-tauri/target/release/
```

---

## Usage

### Quick Start

1. **Launch Application**
   - Run `StratumTest.exe` as Administrator

2. **Configure Test**
   - **Pool Address**: Enter pool hostname or IP (e.g., `eu.stratum.slushpool.com`)
   - **Port**: Pool port (default: 3333 for V1, 3336 for V2)
   - **Worker**: Your worker name (format: `wallet.worker` or `username.worker`)
   - **Password**: Usually "x" (optional, default provided)
   - **Protocol**: Select Stratum V1 or V2
   - **Duration**: Choose from 1 min to 24 hours

3. **Start Test**
   - Click "Start Test"
   - Monitor real-time metrics in dashboard
   - Graph shows ICMP (blue) and Stratum (red) latency
   - Disconnect events marked with vertical red lines

4. **View Report**
   - Test completes automatically or click "Stop Test"
   - Review color-coded report with quality ratings
   - Export to PDF/PNG/HTML for sharing

### Multi-Pool Testing

1. Switch to "Multi-Pool" tab
2. Add up to 10 pool configurations
3. Click "Start All" to test simultaneously
4. Compare results in real-time table
5. Generate Comparative Report with pool ranking

### Recommended Pools for Testing

| Pool | Stratum V1 | Stratum V2 |
|------|-----------|-----------|
| Braiins Pool | `stratum+tcp://stratum.braiins.com:3333` | `stratum+tcp://stratum.braiins.com:3336` |
| ViaBTC | `stratum+tcp://btc.viabtc.com:3333` | N/A |
| F2Pool | `stratum+tcp://btc.f2pool.com:3333` | N/A |
| Antpool | `stratum+tcp://stratum.antpool.com:3333` | N/A |

---

## Understanding Results

### Latency Ratings

| Metric | Excellent | Good | Acceptable | Poor |
|--------|-----------|------|------------|------|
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

- 🔴 **Network Error**: Real connectivity problem - investigate your internet/ISP
- 🟡 **Pool Idle Timeout**: Expected - pool disconnects miners not submitting shares
- 🔵 **Pool Requested**: Planned reconnection - pool maintenance or load balancing

**Note**: Only Network Errors affect your stability rating.

---

## Documentation

Comprehensive documentation is available in the `docs/` directory:

- **[PRD.md](docs/PRD.md)** - Complete product requirements
- **[WORKFLOW.md](docs/WORKFLOW.md)** - Development workflow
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

**A:** This is expected behavior. Since StratumTest doesn't submit shares (results of mining calculations), most pools disconnect idle workers after ~600 seconds (10 minutes) to save resources. These are classified as **Pool Idle Timeouts** (🟡 yellow) and do NOT affect your connection quality rating.

### Q: Do I need to enter a real wallet address?

**A:** No. You can use any valid worker name format (e.g., `test.worker1`). StratumTest doesn't submit shares, so the wallet address doesn't matter for diagnostics.

### Q: Why run as Administrator?

**A:** Administrator privileges are required to create raw ICMP sockets for ping functionality. Without admin rights, ICMP ping will fail (graceful degradation - Stratum latency monitoring still works).

### Q: Can I test multiple pools at once?

**A:** Yes! Use the Multi-Pool tab to test up to 10 pools simultaneously. The app uses shared resources efficiently (single ICMP socket, batched UI updates) to keep CPU and memory usage low.

### Q: Is my password safe?

**A:** Yes. Passwords are:
- Only stored in memory during the test session
- Never written to disk
- Redacted in log output (shown as `[REDACTED]`)
- Only transmitted to the pool you configure

### Q: What's the difference between ICMP ping and Stratum latency?

**A:**
- **ICMP Ping**: Network-level round-trip time (layer 3)
- **Stratum Latency**: Application-level response time including pool server processing

The difference between them reveals **Server Processing Time**.

### Q: Does this work with ASIC miners or GPUs?

**A:** StratumTest is a **diagnostic tool only**. It doesn't perform actual mining or control hardware. Use it to test pool quality before configuring your miners.

---

## Troubleshooting

### Issue: "ICMP ping failed"

**Causes**:
1. Not running as Administrator
2. ICMP blocked by firewall or pool

**Solutions**:
- Run as Administrator
- Check Windows Firewall settings
- If pool blocks ICMP, Stratum latency monitoring still works

### Issue: "Connection timeout"

**Causes**:
1. Incorrect pool address/port
2. Pool is down or unreachable
3. Firewall blocking outbound connections

**Solutions**:
- Verify pool address and port are correct
- Test pool is online (check pool website)
- Temporarily disable firewall to test

### Issue: "Authorization failed"

**Causes**:
1. Invalid worker name format
2. Pool requires specific worker format

**Solutions**:
- Check pool documentation for worker name format
- Try format: `username.worker` or `wallet.worker`
- Ensure password is correct (usually "x")

### Issue: High memory usage during 24-hour tests

**Expected Behavior**: StratumTest uses adaptive downsampling:
- 0-1 hour: 1-second intervals
- 1-6 hours: 10-second intervals
- 6-24 hours: 60-second intervals

Memory limit: 512 MB total. If exceeded, you'll see a warning.

---

## Known Limitations

1. **Stratum V2 Noise Encryption**: Currently stubbed (plaintext mode). Full Noise Protocol encryption planned for future release.
2. **TCP Ping Fallback**: Not yet implemented. If ICMP is blocked, only Stratum latency is measured.
3. **Pool Presets**: Manual entry required. Built-in pool list planned for v1.1.
4. **Platform**: Windows only (Linux/macOS support planned for v2.0+).

---

## Contributing

Contributions are welcome! Please:

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'Add amazing feature'`)
4. Push to branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

See [WORKFLOW.md](docs/WORKFLOW.md) for development guidelines.

---

## Related Projects

### 🤖 Whatsminer Manager Bot

**Manage your Whatsminer ASICs remotely via Telegram**

The bot that inspired this project! Get pool diagnostics, hashrate monitoring, and remote control of your miners through a simple Telegram interface.

👉 **[t.me/whatsminer_manager_bot](https://t.me/whatsminer_manager_bot)**

Features:
- Real-time hashrate monitoring
- Pool failover management
- Temperature and error alerts
- Remote reboot and configuration
- Multi-miner dashboard

---

## License

This project is licensed under the **PolyForm Noncommercial 1.0.0** license.

### Что это означает простыми словами?

✅ **Вы можете:**
- Свободно использовать программу для личных целей
- Изучать и модифицировать исходный код
- Делиться программой с друзьями и коллегами
- Использовать для тестирования и диагностики ваших майнинг-ферм
- Создавать производные работы для некоммерческих целей
- Использовать в образовательных и исследовательских целях

❌ **Вы НЕ можете:**
- Продавать программу или её модификации
- Использовать в коммерческих сервисах без разрешения
- Включать в платные продукты
- Предоставлять как коммерческую услугу (SaaS)

**Для коммерческого использования** свяжитесь с автором для получения отдельной лицензии.

Полный текст лицензии: [LICENSE](LICENSE) | [PolyForm Project](https://polyformproject.org/licenses/noncommercial/1.0.0)

---

## Credits

**StratumTest** is developed and maintained by the StratumTest Team.

- **Architecture & Design**: Based on Bitcoin Stratum V1/V2 specifications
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

Star ⭐ this repo if StratumTest helped you optimize your mining setup!

</div>
