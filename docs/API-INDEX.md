# StratumTest Documentation Index

Navigation guide for StratumTest documentation. Use this index to find relevant modules and architecture documentation.

## Core Implementation (Iteration 1 - Complete)

### Data Models & Architecture
- [**01 - Core Data Models**](modules/01-core-data-models.md)
  - ConnectionConfig (pool settings, validation)
  - ProtocolVersion (V1 vs V2)
  - TestSession (lifecycle, state machine)
  - LatencyMeasurement (network + Stratum latency)
  - ConnectionEvent / EventType (state changes)
  - DisconnectType & DisconnectStats (classification algorithm)
  - Rating (5-point quality scale with all thresholds)
  - TestReport (aggregated statistics)
  - **PRD Sections:** 3.1, 3.2, 3.3, 3.5, 3.6, 3.7, Section 5

### IPC & Architecture
- [**Tauri IPC Interface**](architecture/tauri-ipc-interface.md)
  - 5 Tauri commands (start_test, stop_test, get_current_metrics, get_report, export_report)
  - AppState management
  - Frontend ↔ Backend communication patterns
  - Error handling & serialization
  - Thread safety & concurrency model
  - **PRD Sections:** 5.1, UI/UX Design patterns

## Stratum Protocol Implementation (Iterations 2 & 7)

### Stratum V1 (Iteration 2)
- **10 - Stratum V1 Client** (PENDING)
  - TCP connection lifecycle
  - JSON-RPC message format
  - mining.subscribe (HELLO)
  - mining.authorize (AUTH)
  - mining.notify (JOBS)
  - client.reconnect handling
  - Idle timeout logic
  - **PRD Section:** 3.1, 3.6

### Stratum V2 (Iteration 7)
- **11 - Stratum V2 Client** (PENDING)
  - Binary protocol parsing
  - Noise Protocol encryption
  - Frame format
  - Capability negotiation
  - Job request/response
  - **PRD Section:** 3.1

## Metrics & Monitoring (Iteration 3)

### Latency Measurement
- **20 - Metrics Collection** (PENDING)
  - ICMP ping implementation
  - TCP ping fallback
  - Stratum latency measurement
  - 1-second measurement interval
  - Jitter calculation
  - Packet loss tracking
  - **PRD Section:** 3.2, 3.7

### Server Assessment
- [**25 - Server Assessment**](modules/25-server-assessment.md) (COMPLETE)
  - Server processing time calculation (Stratum response - ICMP RTT)
  - Protocol capability detection (Stratum V1 extensions, V2 sub-protocols)
  - Server software identification
  - Rating system (Excellent < 20ms, Good 20-50ms, Acceptable 50-100ms, Poor > 100ms)
  - Integration with TestSession for dynamic capability observation
  - Integration with TestReport for overall score weighting
  - Jitter calculation (server processing time variability)
  - **PRD Sections:** 3.7, 5.1

## Disconnection Handling & Reconnection (Iteration 4)

### Reconnection Logic
- **21 - Disconnection & Reconnection** (PENDING)
  - Automatic reconnection logic
  - Exponential backoff
  - Classification of disconnect types
  - Pool idle timeout handling
  - Event logging
  - **PRD Section:** 3.6

## Dashboard & Real-Time UI (Iteration 5)

### Frontend Components
- **22 - Dashboard UI** (PENDING)
  - Real-time latency graph
  - Connection status indicator
  - Metrics display
  - Event log view
  - Timer displays
  - **PRD Section:** 6

## Report Generation & Export (Iteration 6)

### Report Output
- **30 - Report Generation** (PENDING)
  - HTML report template
  - PDF export (printpdf)
  - PNG export (html2canvas)
  - Color-coded thresholds
  - Chart generation
  - **PRD Section:** 3.5

## Quick Reference

### By PRD Section
| Section | Module | Iteration |
|---------|--------|-----------|
| 3.1 (Stratum Clients) | 10-Stratum V1, 11-Stratum V2 | 2, 7 |
| 3.2 (Dual Latency) | 01-Core Models, 20-Metrics | 1, 3 |
| 3.3 (Configuration) | 01-Core Models | 1 |
| 3.5 (Report Generation) | 30-Report Generation | 6 |
| 3.6 (Disconnection) | 01-Core Models, 21-Disconnection | 1, 4 |
| 3.7 (Server Processing) | 25-Server Assessment, 20-Metrics | 3, 3 |
| Section 5 (Data Model) | 01-Core Models, 25-Server Assessment | 1, 3 |
| Section 6 (UI/UX) | 22-Dashboard, Tauri IPC | 1, 5 |

### By Iteration
| Iteration | Modules | Status |
|-----------|---------|--------|
| 1 (Setup) | 01-Core Data Models, Tauri IPC | COMPLETE |
| 2 (Stratum V1) | 10-Stratum V1 Client | PENDING |
| 3 (Metrics) | 20-Metrics Collection | PENDING |
| 4 (Disconnection) | 21-Disconnection & Reconnection | PENDING |
| 5 (Dashboard) | 22-Dashboard UI | PENDING |
| 6 (Reports) | 30-Report Generation | PENDING |
| 7 (Stratum V2) | 11-Stratum V2 Client | PENDING |

---

## Code File Structure

```
src-tauri/src/
├── main.rs                 # Tauri entry point, IPC command definitions
├── lib.rs                  # Library root exports
│
├── models/                 # Iteration 1 (COMPLETE) + Iteration 3 (Server Assessment)
│   ├── mod.rs             # Module exports & error types
│   ├── config.rs          # ConnectionConfig, ProtocolVersion
│   ├── session.rs         # TestSession, SessionStatus, CurrentMetrics
│   ├── measurement.rs     # LatencyMeasurement
│   ├── event.rs           # ConnectionEvent, EventType, DisconnectType, DisconnectStats
│   ├── rating.rs          # Rating enum with threshold functions
│   ├── server.rs          # ServerAssessment, ProtocolCapabilities, StratumV1Capabilities, StratumV2Capabilities
│   ├── report.rs          # TestReport, ExportFormat
│   └── tests.rs           # Comprehensive unit tests (includes 64 server assessment tests)
│
├── stratum/               # Iterations 2 & 7
│   ├── mod.rs            # StratumClient trait, factory function
│   ├── v1.rs             # StratumV1Client implementation
│   └── v2.rs             # StratumV2Client implementation
│
├── metrics/              # Iteration 3
│   ├── mod.rs           # ping_host, calculate_jitter, calculate_packet_loss
│   ├── icmp.rs          # IcmpPinger struct
│   └── tracker.rs       # LatencyTracker struct
│
└── report/              # Iteration 6
    ├── mod.rs          # export function
    ├── html.rs         # HTML export
    └── pdf.rs          # PDF export
```

---

## Getting Started

**For Understanding Architecture:**
1. Start with [CLAUDE.md](../CLAUDE.md) for project overview
2. Read [docs/PRD.md](../PRD.md) for complete requirements
3. Review [Core Data Models](modules/01-core-data-models.md) for domain concepts
4. Study [Tauri IPC Interface](architecture/tauri-ipc-interface.md) for communication layer

**For Implementing New Iteration:**
1. Check PRD section(s) for requirements
2. Review related module docs
3. Check TESTING-GUIDE.md for test patterns
4. Follow WORKFLOW.md for 9-stage implementation

**For Modifying Existing Code:**
1. Find module in this index
2. Read module documentation
3. Check cross-references to related modules
4. Update TESTING-GUIDE.md if behavior changes

---

## Testing & Quality

- **TESTING-GUIDE.md** - Unit test results and coverage metrics (created during Iteration 1, maintained throughout)
- **Code Review** - Use code-reviewer agent for quality checks
- **Test Generation** - Use test-builder agent for test creation

---

## Development Workflow

Follow the 9-stage workflow in [docs/WORKFLOW.md](../WORKFLOW.md):

1. **Planning** - Read PRD, create TodoWrite
2. **Implementation** - Write code per specification
3. **Test Generation** - test-builder agent creates tests
4. **Documentation** - doc-writer agent creates/updates docs
5. **Code Review** - code-reviewer agent validates
6. **Fix Cycle** - Address issues
7. **Fixes Report** - Document what was fixed
8. **Validation** - Run tests, clippy, manual testing
9. **Commit** - Submit structured git commit

---

## Document Conventions

### Code Examples
- Rust examples use `///` doc comments where shown
- JavaScript examples show typical React/Svelte patterns
- SQL examples (if needed) follow standard conventions

### Cross-References
- Module links use relative paths: `[Name](../modules/XX-name.md)`
- PRD section references: `Section X.Y`
- File paths shown as absolute: `src-tauri/src/module/file.rs`

### Status Badges
- **COMPLETE** - Implemented and documented
- **PENDING** - Scheduled for future iteration
- **DEPRECATED** - No longer used

---

## Contact & Support

For questions about documentation:
- Review CLAUDE.md for architecture context
- Check related module docs for patterns
- Consult PRD.md for requirement clarification

For bugs or missing documentation:
- Create issue with module name and section
- Include PRD reference if applicable

---

**Last Updated:** Iteration 3 - Server Assessment Implementation
**Next Review:** After Iteration 4 (Disconnection & Reconnection Implementation)
