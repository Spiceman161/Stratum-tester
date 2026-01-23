# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [PolyForm Noncommercial 1.0.0](https://polyformproject.org/licenses/noncommercial/1.0.0).

## [Unreleased]

## [1.0.0] - 2026-01-22

### 🎉 First Public Release

Initial release of StratumTester - professional desktop tool for diagnosing mining pool connection quality.

### Added
- **Latency Graph**: Added visual graph to HTML/PDF reports showing ICMP and Stratum latency over time.
- **Vertical Disconnect Lines**: Latency graph now marks disconnection events with red vertical dashed lines.
- **Server Assessment**: Added detection of server capabilities (e.g., `mining.suggest_difficulty`, `client.get_version`) and server software identification.
- **Report Metrics**:
    - Added Min/Max values for ICMP and Stratum latency.
    - Added "Jobs Per Minute" metric.
    - Added "Server Processing Time" calculation (Stratum Latency - ICMP Latency).
- **Disconnection Log**: Added detailed log of disconnection events with classification (Network Error, Pool Idle Timeout, Pool Requested).

### Changed
- **Renaming**: Project standardized to "StratumTester" (crates, files, docs).
- **Refactoring**: `StratumV1Client` refactored for thread-safety using `Arc<Atomic*>` and `Arc<Mutex>`.
- **Testing**:
    - Integration tests refactored to verify Report generation (HTML, PDF).
    - Fixed race conditions in test suite by using unique temporary directories.
- **UI/Report**: Updated HTML report template for specialized "Dark Mode" aesthetic and better readability.

### Fixed
- Fixed compilation errors in `StratumV1Client` related to thread safety.
- Fixed race conditions in integration tests.
- Fixed incorrect calculation of "Server Processing Time".
- Resolved issue where Disconnection Log section was missing in report.
