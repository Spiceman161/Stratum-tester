# StratumTest Project Guide for Claude

> **Quick Start:** Read this file first in every new chat session. It contains all essential context for working on StratumTest.

## Project Overview

**StratumTest** is a desktop diagnostic tool for Windows that tests mining pool connection quality without GPU load. It emulates Stratum V1/V2 clients, measures network and application-level latency, and generates detailed color-coded reports.

**Tech Stack:**
- **Framework:** Tauri 2.x (Rust backend + HTML/CSS/JS frontend)
- **Backend:** Rust with async Tokio runtime
- **Protocols:** Stratum V1 (JSON-RPC), Stratum V2 (binary + Noise encryption)
- **Metrics:** ICMP ping + Stratum response time measurement
- **Export:** PDF (printpdf), PNG (html2canvas), HTML

## Architecture Summary

```
┌─────────────────────────────────────────────────────────────┐
│                        TAURI APP                             │
├──────────────────────────┬──────────────────────────────────┤
│      Frontend (WebView)  │         Backend (Rust)           │
│  ┌────────────────────┐  │  ┌────────────────────────────┐  │
│  │   UI Components    │  │  │    Connection Manager      │  │
│  │  ├─ ConfigForm     │  │  │  ├─ StratumV1Client        │  │
│  │  ├─ Dashboard      │◄─┼──┼─►├─ StratumV2Client        │  │
│  │  ├─ ReportView     │  │  │  └─ ReconnectHandler       │  │
│  │  └─ ExportButtons  │  │  ├────────────────────────────┤  │
│  ├────────────────────┤  │  │    Metrics Collector       │  │
│  │   Chart.js Graph   │  │  │  ├─ IcmpPinger             │  │
│  │   Real-time updates│◄─┼──┼─►├─ LatencyTracker         │  │
│  └────────────────────┘  │  │  └─ EventLogger            │  │
│                          │  ├────────────────────────────┤  │
│  Tauri Commands ◄────────┼──┼─► Report Generator         │  │
│  (invoke/listen)         │  │  ├─ HtmlReport             │  │
│                          │  │  ├─ PdfExporter            │  │
│                          │  │  └─ PngExporter            │  │
└──────────────────────────┴──────────────────────────────────┘
```

## Key Documents (Read in Order)

1. **[docs/PRD.md](docs/PRD.md)** - Complete product requirements and specifications
2. **[docs/WORKFLOW.md](docs/WORKFLOW.md)** - Full development workflow (9 stages)
3. **[docs/optimization-principles.md](docs/optimization-principles.md)** - LEVER framework and code quality
4. **[docs/TESTING-GUIDE.md](docs/TESTING-GUIDE.md)** - Test results and coverage (created during development)
5. **[docs/API-INDEX.md](docs/API-INDEX.md)** - Documentation navigation (created during development)

## Development Workflow (9 Stages)

Follow this **exact sequence** for every feature iteration:

### 1. Planning Phase
- Read relevant PRD sections
- Create TodoWrite with tasks (content + activeForm + status)
- Apply optimization-principles.md (LEVER framework)

### 2. Implementation
- Write Rust/JavaScript code according to PRD
- Use proper async/await (Tokio)
- Add doc comments (///) for public APIs
- **DO NOT write tests directly** - delegate to test-builder agent

### 3. Test Generation (test-builder agent)
```
Use the test-builder agent to create tests for [module].
Files: [list]
PRD: [section numbers]
```
Agent creates unit + integration tests + updates TESTING-GUIDE.md

### 4. Documentation (doc-writer agent)
```
Use the doc-writer agent to document [module].
Files: [list]
PRD: [section numbers]
```
Agent creates docs/modules/XX-name.md + updates API-INDEX.md

### 5. Code Review (code-reviewer agent)
```
Use the code-reviewer agent to review iteration [N].
Files: [list]
Tests: [test files]
Docs: [doc files]
```
Agent performs 5D review: Functionality, Quality, Security, Testing, Architecture

### 6a/6b. Fix Cycle or User Decision
- Critical issues: Fix and re-review
- Warnings: User decides (accept risk or fix)

### 7. Fixes Report
Document what was fixed and validation steps

### 8. Validation
- `cargo test` - all tests pass
- `cargo clippy` - no warnings
- Manual testing with real pool

### 9. Commit
Structured commit message with PRD references

## Critical Architecture Concepts

### Disconnection Classification (PRD Section 3.6)

**IMPORTANT:** StratumTest doesn't submit shares, so pools disconnect after ~10 minutes of idle time. This is **expected behavior** and must be classified correctly:

```rust
enum DisconnectType {
    NetworkError,       // 🔴 Problem - affects rating
    PoolIdleTimeout,    // 🟡 Expected - does NOT affect rating
    PoolRequested,      // 🔵 Planned - does NOT affect rating
}
```

**Classification Algorithm:**
1. If `client.reconnect` received → PoolRequested
2. If time since last `mining.notify` ≥ 8 minutes → PoolIdleTimeout
3. If TCP error → NetworkError
4. Default → NetworkError (Unknown)

### Server Processing Time (PRD Section 3.7)

```
Server Processing Time = Stratum Response Time − ICMP RTT

Example:
ICMP: 45ms → Stratum: 78ms → Server: 33ms
```

Thresholds:
- < 20ms: Excellent
- 20-50ms: Good
- 50-100ms: Acceptable
- > 100ms: Poor

### Dual Latency Monitoring (PRD Section 3.2)

Measure **both** simultaneously:
- **ICMP ping:** Network round-trip (fallback to TCP ping if blocked)
- **Stratum latency:** Application-level response time

Calculate: min/avg/max/jitter/packet loss

### Threshold Values (PRD Section 3.2)

| Metric      | Excellent | Good    | Acceptable | Poor    |
|-------------|-----------|---------|------------|---------|
| Latency     | < 50ms    | 50-100ms| 100-200ms  | > 200ms |
| Packet Loss | 0%        | < 0.5%  | 0.5-1%     | > 1%    |
| Jitter      | < 10ms    | 10-20ms | 20-50ms    | > 50ms  |
| Uptime      | > 99.9%   | 99-99.9%| 95-99%     | < 95%   |

## Specialized Agents

### code-reviewer (`.claude/agents/code-reviewer.md`)
**When:** After implementation, tests, and docs are complete
**Checks:**
- PRD compliance
- Rust quality (clippy, fmt)
- Security (credentials, input validation)
- Test coverage
- Tauri architecture compliance

### doc-writer (`.claude/agents/doc-writer.md`)
**When:** After tests are created
**Creates:**
- `docs/modules/XX-module-name.md` (determines XX from API-INDEX)
- Updates `docs/API-INDEX.md`
- Architecture docs if needed

**IMPORTANT:** NEVER create summary files in root or .txt files!

### test-builder (`.claude/agents/test-builder.md`)
**When:** After implementation is complete
**Creates:**
- Unit tests (in module or tests/)
- Integration tests (tests/)
- Updates `docs/TESTING-GUIDE.md`

**Coverage targets:** 70% unit, 90% critical paths

## Code Quality Standards

### Rust Best Practices

```rust
// ✅ Good
pub async fn connect_to_pool(config: &ConnectionConfig) -> Result<Connection, PoolError> {
    let stream = TcpStream::connect(&config.pool_address).await
        .map_err(|e| PoolError::ConnectionFailed(e.to_string()))?;
    Ok(Connection::new(stream))
}

// ❌ Bad
pub async fn connect_to_pool(config: &ConnectionConfig) -> Connection {
    let stream = TcpStream::connect(&config.pool_address).await.unwrap(); // Never unwrap!
    Connection::new(stream)
}
```

**Always:**
- Use `Result<T, E>` for fallible operations
- Proper error propagation (`?` operator)
- Doc comments (`///`) for public APIs
- Async/await with Tokio
- No `unwrap()` in production code

### Optimization Principles (LEVER Framework)

1. **L**everage existing patterns - use what's already there
2. **E**xtend before creating - add to existing code first
3. **V**erify through testing - comprehensive test coverage
4. **E**liminate duplication - DRY principle
5. **R**educe complexity - simple solutions preferred

## Common Commands

### Development
```bash
# Run in development mode
cd src-tauri
cargo tauri dev

# Build release
cargo tauri build

# Run tests
cargo test
cargo test -- --nocapture  # With output

# Linting
cargo clippy
cargo fmt --check

# Coverage (requires tarpaulin)
cargo tarpaulin --out Html
```

### Testing
```bash
# All tests
cargo test

# Specific test
cargo test test_connect_to_pool

# Integration only
cargo test --test stratum_integration
```

## File Structure

```
Stratum-tester/
├── .claude/
│   └── agents/              # Agent instructions
│       ├── code-reviewer.md
│       ├── doc-writer.md
│       └── test-builder.md
├── docs/
│   ├── PRD.md              # Product requirements
│   ├── WORKFLOW.md         # Development workflow
│   ├── optimization-principles.md
│   ├── TESTING-GUIDE.md    # Created during dev
│   ├── API-INDEX.md        # Created during dev
│   ├── modules/            # Module docs
│   └── architecture/       # Architecture patterns
├── src-tauri/
│   ├── src/
│   │   ├── main.rs
│   │   ├── stratum/        # V1/V2 clients
│   │   ├── metrics/        # Latency, jitter, etc.
│   │   ├── report/         # PDF/PNG/HTML export
│   │   └── models/         # Data structures
│   ├── Cargo.toml
│   └── tauri.conf.json
├── src/                    # Frontend
│   ├── index.html
│   ├── styles/
│   ├── scripts/
│   └── components/
├── tests/                  # Integration tests
├── CLAUDE.md              # This file
└── README.md
```

## Security Checklist

- [ ] No hardcoded credentials (pool addresses, worker passwords)
- [ ] Worker passwords only in memory during session
- [ ] Stratum V2 uses Noise Protocol encryption
- [ ] Input validation (pool address, port, worker name)
- [ ] Credentials not logged or in error messages
- [ ] Proper bounds checking in protocol parsing
- [ ] Connection timeouts and retry limits
- [ ] ICMP privilege handling with fallback

## When Things Go Wrong

### Tests Failing
```bash
cargo test -- --nocapture
cargo test --test specific_test
```

### Build Errors
```bash
cargo clean
cargo build
cargo check
```

### Clippy Warnings
```bash
cargo clippy -- -D warnings
# Fix or add #[allow(clippy::...)] with justification
```

### Tauri Not Starting
```bash
cd src-tauri
cargo tauri dev
# Check console logs
```

## Phase 1 MVP - Iteration Breakdown

1. **Project Setup** (2-3h): Tauri init, data models
2. **Stratum V1** (3-4h): TCP, JSON-RPC, subscribe/authorize
3. **Metrics** (3-4h): ICMP ping, Stratum latency, aggregation
4. **Dashboard** (4-5h): UI, real-time graph, status indicators
5. **Disconnection** (3-4h): Classification logic, auto-reconnect
6. **Reports** (4-5h): Color-coded output, PDF/PNG/HTML export
7. **Stratum V2** (4-5h): Binary protocol, Noise encryption

## Important Reminders

1. **Always read PRD first** - it's the single source of truth
2. **Follow the 9-stage workflow** - don't skip stages
3. **Use agents for tests/docs/review** - don't write them directly in main flow
4. **Pool Idle Timeouts are normal** - classify them correctly
5. **Server Processing Time** must be calculated as (Stratum - ICMP)
6. **No unwrap() in production** - always use Result/Option properly
7. **Update TodoWrite** - mark completed immediately after each task
8. **Color-code thresholds** - follow PRD section 3.2 table exactly

## Questions to Ask

If unclear about implementation:
- Which PRD section defines this requirement?
- What are the acceptance criteria?
- Is there existing code to extend?
- Which agent should handle this (test-builder/doc-writer/code-reviewer)?
- Does this introduce new complexity or leverage existing patterns?

---

**Remember:** This file is your starting point. Read it fully before starting any work. When in doubt, consult docs/PRD.md and docs/WORKFLOW.md.
