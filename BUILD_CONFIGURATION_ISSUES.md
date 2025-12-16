# Build Configuration Issues and Recommendations

**Date**: 2025-12-16
**Status**: Phase 5 Compliance Review
**Priority**: High

---

## Summary

During Phase 5 completion (Polish & Release), several configuration issues were identified that may affect build success and feature functionality. This document outlines the issues and provides recommended fixes.

---

## 🔴 CRITICAL ISSUES

### 1. Missing Critical Dependencies in Cargo.toml

**Severity**: CRITICAL
**Impact**: Multi-Pool Testing (Phase 4) will not compile
**Affected Feature**: Section 3.8 Multi-Pool Testing (PRD p.677-967)

**Problem**:
The `Cargo.toml` is missing two essential dependencies required for Multi-Pool Testing:

```toml
# MISSING from src-tauri/Cargo.toml:
dashmap = "5"           # Required for SharedIcmpPinger
parking_lot = "0.12"    # Required for UiBatcher
```

**Details**:
- **dashmap**: Used in `src/multi/pinger.rs` for concurrent HashMap in SharedIcmpPinger
  - `DashMap<(IpAddr, u16), oneshot::Sender<Duration>>` for ICMP request multiplexing
  - Critical for testing up to 10 pools simultaneously without socket conflicts

- **parking_lot**: Used in `src/multi/batcher.rs` for fast mutexes in UiBatcher
  - `Mutex<HashMap<Uuid, TestMetrics>>` for batching UI updates
  - Performance optimization to prevent UI overload (2 events/sec instead of 10)

**Evidence from PRD**:
- PRD Section 4.2 (p.1008-1012): Lists both dependencies as required
- Architecture documentation references these in multi-pool data flow

**Recommended Fix**:
```toml
[dependencies]
# ... existing dependencies ...

# Multi-pool support (Section 3.8)
dashmap = "5"
parking_lot = "0.12"
```

**Validation**:
```bash
cd src-tauri
cargo check --all-features
cargo test --all-features
```

---

## ⚠️ HIGH PRIORITY ISSUES

### 2. Bundle Generation Disabled in tauri.conf.json

**Severity**: HIGH
**Impact**: GitHub Actions release workflow will fail for MSI uploads
**Affected**: Release automation, user installation experience

**Problem**:
The `tauri.conf.json` has bundling disabled:

```json
{
  "bundle": {
    "active": false
  }
}
```

This means:
- No MSI installer will be generated during `cargo tauri build`
- GitHub Actions workflow expects MSI file: `src-tauri/target/release/bundle/msi/*.msi`
- Users will only get a standalone `.exe` without proper Windows integration

**Recommended Fix**:
```json
{
  "bundle": {
    "active": true,
    "targets": ["msi"],
    "windows": {
      "wix": {
        "language": ["en-US"]
      }
    },
    "icon": [
      "icons/32x32.png",
      "icons/128x128.png",
      "icons/128x128@2x.png",
      "icons/icon.icns",
      "icons/icon.ico"
    ],
    "resources": [],
    "copyright": "Copyright © 2025 StratumTest Team",
    "category": "Utility",
    "shortDescription": "Mining pool connection quality diagnostic tool",
    "longDescription": "A desktop diagnostic tool for testing mining pool connection quality without GPU load. Supports Stratum V1/V2 protocols."
  }
}
```

**Additional Requirements**:
- Create `src-tauri/icons/` directory with required icon files
- Or disable MSI upload in GitHub Actions if bundling is intentionally disabled

**Alternative (if keeping bundle disabled)**:
Modify `.github/workflows/release.yml` to remove MSI upload steps:

```yaml
# Comment out or remove these sections:
# - Upload MSI installer (if exists)
# - asset_path: StratumTest-v${{ needs.create-release.outputs.version }}-Windows-x64.msi
```

---

## ⚠️ MEDIUM PRIORITY ISSUES

### 3. Binary Name Inconsistency

**Severity**: MEDIUM
**Impact**: Potential confusion in documentation and workflows

**Problem**:
- `Cargo.toml` defines binary name as `stratum-test` (line 13)
- GitHub Actions expects `stratum-tester.exe`
- Documentation refers to `StratumTest.exe`

**Current state**:
```toml
[[bin]]
name = "stratum-test"    # Produces: stratum-test.exe
path = "src/main.rs"
```

**GitHub Actions expects**:
```yaml
asset_path: src-tauri/target/release/stratum-tester.exe
```

**Recommended Fix (Option 1 - Update Cargo.toml)**:
```toml
[[bin]]
name = "stratum-tester"
path = "src/main.rs"
```

**Recommended Fix (Option 2 - Update GitHub Actions)**:
```yaml
# In .github/workflows/build.yml and release.yml
asset_path: src-tauri/target/release/stratum-test.exe
```

Then rename in workflow:
```powershell
Copy-Item "src-tauri/target/release/stratum-test.exe" "StratumTest-v${{ needs.create-release.outputs.version }}-Windows-x64.exe"
```

**Recommendation**: Use Option 1 for consistency with repository name.

---

### 4. Missing Screenshot Placeholders

**Severity**: MEDIUM
**Impact**: Broken images in README.md

**Problem**:
README.md references screenshots that don't exist:
- `docs/screenshots/dashboard.png`
- `docs/screenshots/report.png`
- `docs/screenshots/multi-pool.png`

**Recommended Fix**:
1. Create `docs/screenshots/` directory
2. Either:
   - Add actual screenshots after running the app
   - Add placeholder images
   - Or comment out screenshot section in README.md until screenshots are available

```bash
mkdir -p docs/screenshots
# Add screenshots or placeholders
```

**Alternative (temporary)**:
Update README.md to remove screenshot section or add a note:
```markdown
## Screenshots

> 📸 Screenshots will be added in the next release. In the meantime, please build and run the application to see the interface.
```

---

## ℹ️ INFORMATIONAL / LOW PRIORITY

### 5. Test Coverage Tool Not Specified

**Severity**: LOW
**Impact**: GitHub Actions coverage job may fail

**Problem**:
`.github/workflows/build.yml` includes a coverage job using `cargo-tarpaulin`, but:
- cargo-tarpaulin may have issues on Windows
- PRD doesn't specify coverage tool requirements

**Recommendation**:
- Test cargo-tarpaulin on Windows before release
- Or disable coverage job for Windows and enable it only for Linux (cross-platform CI)
- Or use alternative tool like `cargo-llvm-cov`

**Alternative Fix**:
```yaml
coverage:
  name: Code Coverage
  runs-on: ubuntu-latest  # Change to Linux
  # ... rest of job
```

---

### 6. Node.js Dependencies Not Managed

**Severity**: LOW
**Impact**: Frontend dependencies are CDN-based, build works without npm

**Observation**:
- Frontend uses CDN for Chart.js and dependencies
- No `package.json` or `npm install` needed
- This is intentional per PRD (Vanilla JS approach)

**Status**: No action needed - working as designed

---

## 📋 RECOMMENDED ACTION PLAN

### Immediate Actions (Before First Release)

1. **Add missing dependencies to Cargo.toml** (CRITICAL)
   ```bash
   cd src-tauri
   # Add dashmap and parking_lot to Cargo.toml
   cargo check --all-features
   cargo test --all-features
   ```

2. **Decide on bundling strategy**:
   - Option A: Enable bundling and create icon files
   - Option B: Keep bundling disabled and update GitHub Actions

3. **Fix binary name consistency**:
   - Update `Cargo.toml` binary name to `stratum-tester`
   - Verify GitHub Actions artifact paths

4. **Test build locally**:
   ```bash
   cd src-tauri
   cargo tauri build
   # Verify output in target/release/
   ```

### Pre-Release Actions

5. **Add screenshots**:
   - Run application and capture screenshots
   - Add to `docs/screenshots/`
   - Or temporarily remove screenshot section from README

6. **Test GitHub Actions workflows**:
   - Push to a test branch
   - Verify all jobs pass
   - Fix any Windows-specific issues

7. **Create release candidate**:
   - Tag with `v1.0.0-rc1`
   - Test release workflow
   - Fix any issues before final release

---

## 🔍 VERIFICATION CHECKLIST

After applying fixes, verify:

- [ ] `cargo check --all-features` passes
- [ ] `cargo test --all-features` passes (all 658+ tests)
- [ ] `cargo clippy` shows no warnings
- [ ] `cargo tauri build` completes successfully
- [ ] Output files exist:
  - [ ] `target/release/stratum-tester.exe` (or `stratum-test.exe`)
  - [ ] `target/release/bundle/msi/*.msi` (if bundling enabled)
- [ ] GitHub Actions workflows are syntactically valid:
  - [ ] `.github/workflows/build.yml`
  - [ ] `.github/workflows/release.yml`
- [ ] README.md screenshots either exist or section is commented out
- [ ] Documentation references correct binary name

---

## 📚 RELATED DOCUMENTATION

- **PRD Section 4.2** (p.986-1012): Rust Dependencies
- **PRD Section 3.8** (p.677-967): Multi-Pool Testing
- **PRD Section 8 Phase 5** (p.1789-1807): Polish & Release requirements
- **Compliance Report** (p.1011-1027): Phase 5 status

---

## 🚀 NEXT STEPS

1. Apply CRITICAL fixes (missing dependencies)
2. Choose bundling strategy and apply
3. Test local build
4. Push fixes to branch
5. Monitor GitHub Actions
6. Create test release
7. Final release v1.0.0

---

**Document Version**: 1.0
**Last Updated**: 2025-12-16
**Reviewed By**: Claude Code (automated analysis)
**Status**: Ready for implementation
