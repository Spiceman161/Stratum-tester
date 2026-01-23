# StratumTester v1.0.0 - First Public Release 🎉

**Release Date**: 2026-01-22

We're excited to announce the first public release of **StratumTester** - a professional desktop application for diagnosing mining pool connection quality without GPU load!

---

## 🌟 What is StratumTester?

StratumTester emulates Stratum V1/V2 mining clients to measure real connection quality to mining pools. Unlike simple ping tools, it provides comprehensive diagnostics including:

- **Dual latency monitoring** (ICMP + Stratum protocol)
- **Intelligent disconnection classification** (distinguishes pool timeouts from real network issues)
- **Server performance assessment** (independent of your network quality)
- **Multi-pool comparison** (test up to 10 pools simultaneously)
- **Professional color-coded reports** (PDF/PNG/HTML export)

Perfect for miners who want to optimize their pool selection before committing hashrate.

---

## ✨ Key Features

### 🔌 Protocol Support
- ✅ **Stratum V1** - Full JSON-RPC implementation with mining.subscribe, mining.authorize, mining.notify
- ✅ **Stratum V2** - Binary protocol support with frame parsing (Noise encryption: planned)
- ✅ **Auto-reconnection** - Intelligent reconnection with exponential backoff
- ✅ **Keep-alive** - Automatic session maintenance

### 📊 Monitoring & Metrics
- ✅ **ICMP Ping** - Network layer latency (every 1 second)
- ✅ **TCP Ping Fallback** - Works without admin rights on Linux (~2-5ms accuracy difference)
- ✅ **Stratum Latency** - Application-level response time
- ✅ **Server Processing Time** - Calculated as (Stratum - ICMP) to assess pool performance
- ✅ **Packet Loss Tracking** - Monitors connection stability
- ✅ **Jitter Calculation** - Measures latency variance

### 🎯 Intelligent Classification
- 🔴 **Network Errors** - Real connection problems (affects rating)
- 🟡 **Pool Idle Timeout** - Expected behavior when not submitting shares (neutral)
- 🔵 **Pool Requested** - Planned reconnections by pool (neutral)

This prevents false negatives - idle timeouts don't lower your connection quality score!

### 📈 Real-time Dashboard
- Live connection status indicator
- Dual-line latency graph (Chart.js)
- Job counter and disconnection tracking
- Session uptime percentage
- Test timer (elapsed/remaining)
- Stop button for early termination

### 📑 Professional Reports
- **Color-coded quality ratings** (Excellent/Good/Acceptable/Poor)
- **Overall connection score** (0-100)
- **Detailed metrics breakdown**:
  - Network quality (ping, packet loss, jitter)
  - Server performance (processing time, capabilities)
  - Connection stability (uptime, classified disconnections)
- **Visual latency graph** with disconnection markers
- **Disconnection log** with timestamps and classification
- **Export formats**: PDF, PNG, HTML

### 🔄 Multi-Pool Testing
- Test up to 10 pools simultaneously
- Real-time comparison table
- Shared ICMP pinger (efficient resource usage)
- Adaptive memory management for 24-hour tests
- Comparative report with rankings

### 🎨 User Experience
- Simple configuration interface
- 8 preset test durations (1 min to 24 hours) + custom
- Input validation with clear error messages
- Responsive UI with 500ms batching for smooth updates
- Bilingual documentation (English + Russian)

---

## 🖥️ Platform Support

### ✅ Windows 10/11 (64-bit)
- **Ready-made builds** available in releases
- Requires administrator rights for ICMP ping
- Graceful degradation if ICMP unavailable

### ✅ Linux (Ubuntu 22.04+)
- **Automated builds** via GitHub Actions
- Works **without sudo** (TCP ping fallback)
- Optional ICMP via capabilities setup script
- Supports .deb and AppImage formats

### ✅ macOS 10.15+
- Manual build required (5-10 minutes)
- Detailed build instructions in README
- No code signing required (self-build)

---

## 📦 Installation

### Windows
1. Download `StratumTester-v1.0.0-Windows-x64.exe` from releases
2. Run as Administrator (for ICMP support)
3. Configure your pool and start testing!

### Linux
1. Download `.deb` or `.AppImage` from releases
2. For .deb: `sudo dpkg -i StratumTester-v1.0.0-Linux-x64.deb`
3. For AppImage: `chmod +x StratumTester-*.AppImage && ./StratumTester-*.AppImage`
4. No sudo needed - TCP fallback works out of the box

### macOS
See detailed build instructions in [README.md](https://github.com/Spiceman161/Stratum-tester#-for-macos-users)

---

## 🚀 Quick Start

1. Launch StratumTester
2. Enter pool details:
   - Address: `stratum.braiins.com`
   - Port: `3333`
   - Worker: `test.worker1`
   - Password: `x`
3. Select test duration (5 minutes recommended for first test)
4. Click "Start Test"
5. Monitor real-time metrics
6. Export detailed report when complete

---

## 📊 Test Results Interpretation

### Latency Thresholds
| Metric | Excellent | Good | Acceptable | Poor |
|--------|----------|------|-----------|------|
| Latency | < 50ms | 50-100ms | 100-200ms | > 200ms |
| Packet Loss | 0% | < 0.5% | 0.5-1% | > 1% |
| Jitter | < 10ms | 10-20ms | 20-50ms | > 50ms |
| Uptime | > 99.9% | 99-99.9% | 95-99% | < 95% |

### Server Processing Time
- **< 20ms** (Excellent) - Fast server, low load
- **20-50ms** (Good) - Normal operation
- **50-100ms** (Acceptable) - Server under load
- **> 100ms** (Poor) - Overloaded or slow server

---

## 🔒 Security & Privacy

- ✅ **Open source** - Full code transparency
- ✅ **No telemetry** - Zero data collection
- ✅ **Password safety** - Only stored in memory during session
- ✅ **Clean builds** - 3/72 detection rate on VirusTotal (excellent for mining-related software)
- ✅ **GitHub Actions** - Reproducible builds
- ✅ **Dependabot** - Automated security updates

---

## 🏗️ Technical Stack

- **Frontend**: HTML5 + Vanilla JavaScript + Chart.js 4.4.0
- **Backend**: Rust with Tokio async runtime
- **Framework**: Tauri 2.0 (secure, lightweight desktop apps)
- **Protocols**: Stratum V1 (JSON-RPC), Stratum V2 (binary framing)
- **Testing**: 658+ unit and integration tests (92%+ coverage)
- **Platforms**: Windows, Linux, macOS

---

## 📚 Documentation

- [**README.md**](https://github.com/Spiceman161/Stratum-tester/blob/main/README.md) - Complete user guide (Russian)
- [**README_EN.md**](https://github.com/Spiceman161/Stratum-tester/blob/main/README_EN.md) - Complete user guide (English)
- [**CONTRIBUTING.md**](https://github.com/Spiceman161/Stratum-tester/blob/main/CONTRIBUTING.md) - Contribution guidelines
- [**SECURITY.md**](https://github.com/Spiceman161/Stratum-tester/blob/main/SECURITY.md) - Security policy
- [**docs/**](https://github.com/Spiceman161/Stratum-tester/tree/main/docs) - Technical documentation

---

## ⚠️ Known Limitations

1. **Stratum V2 Noise Encryption**: Currently stubbed (plaintext mode). Full encryption planned for v1.1
2. **Pool Presets**: Manual entry required. Built-in pool list planned for v1.1
3. **ICMP on Windows**: Requires administrator rights (by design for raw sockets)

---

## 🐛 Known Issues

- None reported yet! Please report any issues on [GitHub Issues](https://github.com/Spiceman161/Stratum-tester/issues)

---

## 🛣️ Roadmap

### v1.1 (Planned)
- Full Stratum V2 Noise Protocol encryption
- Built-in pool presets database
- Historical test results comparison
- CSV export format
- Enhanced multi-language support

### v1.2+ (Future)
- Real-time pool status monitoring
- Email/Telegram notifications
- Custom threshold configuration
- Advanced analytics dashboard

---

## 🤝 Contributing

Contributions are welcome! Please see [CONTRIBUTING.md](https://github.com/Spiceman161/Stratum-tester/blob/main/CONTRIBUTING.md) for guidelines.

### How to Help
- 🐛 Report bugs
- 💡 Suggest features
- 📝 Improve documentation
- 🌍 Add translations
- 🧪 Write tests
- 💻 Submit code

---

## 📜 License

**PolyForm Noncommercial 1.0.0**

- ✅ Free for personal use
- ✅ Open source code
- ✅ Modify and share
- ❌ No commercial use without permission

See [LICENSE](https://github.com/Spiceman161/Stratum-tester/blob/main/LICENSE) for details.

---

## 🙏 Acknowledgments

- Inspired by [2miners/stratum-ping](https://github.com/2miners/stratum-ping)
- Built with [Tauri](https://tauri.app/), [Rust](https://www.rust-lang.org/), [Chart.js](https://www.chartjs.org/)
- Special thanks to the Bitcoin mining community for feedback and testing

---

## 🔗 Related Projects

### 🤖 [WhatsminerManager Bot](https://t.me/WhatsminerManagerBot)
Manage your ASIC Whatsminer remotely via Telegram. The bot that inspired this project!

---

## 💬 Support

- **Issues**: [GitHub Issues](https://github.com/Spiceman161/Stratum-tester/issues)
- **Discussions**: [GitHub Discussions](https://github.com/Spiceman161/Stratum-tester/discussions)
- **Documentation**: [docs/](https://github.com/Spiceman161/Stratum-tester/tree/main/docs)

---

## 📝 Checksums

**Windows x64**:
```
SHA256: [будет добавлено автоматически GitHub Actions]
```

**Linux .deb**:
```
SHA256: [будет добавлено автоматически GitHub Actions]
```

**Linux AppImage**:
```
SHA256: [будет добавлено автоматически GitHub Actions]
```

---

<div align="center">

**Made with ❤️ for the Bitcoin mining community**

If StratumTester helped you optimize your mining setup, please ⭐ star the repository!

[Download](https://github.com/Spiceman161/Stratum-tester/releases/tag/v1.0.0) • [Documentation](https://github.com/Spiceman161/Stratum-tester#readme) • [Report Issue](https://github.com/Spiceman161/Stratum-tester/issues)

</div>
