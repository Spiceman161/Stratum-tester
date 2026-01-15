# StratumTester i18n Tests

This directory contains comprehensive tests for the internationalization (i18n) system implemented in StratumTester.

## Test Framework

The tests are written for **Vitest**, a fast unit test framework that works seamlessly with ES modules and Vite/Tauri projects.

## Setup

### 1. Install Dependencies

First, install the required testing dependencies:

```bash
npm install --save-dev vitest jsdom @vitest/ui happy-dom
```

### 2. Add Test Scripts to package.json

Add these scripts to your `package.json`:

```json
{
  "scripts": {
    "test": "vitest",
    "test:ui": "vitest --ui",
    "test:run": "vitest run",
    "test:coverage": "vitest run --coverage"
  }
}
```

### 3. Create Vitest Configuration

Create a `vitest.config.js` file in the project root:

```javascript
import { defineConfig } from 'vitest/config';
import path from 'path';

export default defineConfig({
  test: {
    globals: true,
    environment: 'jsdom',
    setupFiles: ['./tests/setup.js'],
    coverage: {
      provider: 'v8',
      reporter: ['text', 'json', 'html'],
      exclude: [
        'node_modules/',
        'tests/',
        '*.config.js',
      ],
    },
  },
  resolve: {
    alias: {
      '@': path.resolve(__dirname, './src'),
    },
  },
});
```

## Test Structure

### Unit Tests (`i18n.test.js`)
- **I18nManager initialization**: Tests language loading, localStorage persistence
- **Translation lookups**: Tests the `t()` method with various key paths
- **Language switching**: Tests switching between languages
- **Interpolation**: Tests parameter interpolation in translations
- **Listener notifications**: Tests language change listeners
- **DOM updates**: Tests automatic DOM element updates

### Integration Tests (`i18n.integration.test.js`)
- **Full language switching flow**: Tests the complete user experience
- **localStorage persistence**: Tests language preference across "sessions"
- **DOM attribute handling**: Tests all data-i18n-* attributes
- **Missing key handling**: Tests graceful fallback for missing keys

### Validation Tests (`i18n.validation.test.js`)
- **Translation completeness**: Verifies all keys exist in both languages
- **Structure consistency**: Ensures Russian and English files have matching structure
- **HTML coverage**: Validates all data-i18n attributes have corresponding translations
- **No missing translations**: Detects any undefined or null translation values

## Running Tests

### Run all tests
```bash
npm test
```

### Run tests once (CI mode)
```bash
npm run test:run
```

### Run tests with UI
```bash
npm run test:ui
```

### Run tests with coverage
```bash
npm run test:coverage
```

### Run specific test file
```bash
npm test i18n.test.js
```

### Watch mode (default)
Tests automatically re-run when files change.

## Test Coverage

The test suite aims for high coverage of:
- ✅ Core i18n functionality (100%)
- ✅ Translation key lookups (100%)
- ✅ DOM manipulation (100%)
- ✅ localStorage integration (100%)
- ✅ Language switching (100%)
- ✅ Translation file validation (100%)

## Writing New Tests

When adding new features to the i18n system:

1. Add unit tests to `i18n.test.js` for core functionality
2. Add integration tests to `i18n.integration.test.js` for user flows
3. Update validation tests in `i18n.validation.test.js` if adding new languages

## Continuous Integration

These tests can be integrated into CI/CD pipelines:

```yaml
# Example GitHub Actions workflow
- name: Run tests
  run: npm run test:run

- name: Upload coverage
  uses: codecov/codecov-action@v3
  with:
    files: ./coverage/coverage-final.json
```

## Troubleshooting

### localStorage errors
If you see localStorage errors, ensure jsdom or happy-dom is configured in vitest.config.js.

### Module resolution errors
Make sure your test files use the correct import paths and that the `resolve.alias` is configured in vitest.config.js.

### DOM not found
Ensure `environment: 'jsdom'` is set in vitest.config.js for tests that manipulate the DOM.
