# I18n Test Setup Instructions

## Quick Start

Follow these steps to set up and run the i18n tests:

### Step 1: Install Node.js Dependencies

If you don't already have a `package.json` file, create one:

```bash
npm init -y
```

### Step 2: Install Testing Dependencies

Install Vitest and required testing libraries:

```bash
npm install --save-dev vitest jsdom @vitest/ui happy-dom
```

For code coverage support:

```bash
npm install --save-dev @vitest/coverage-v8
```

### Step 3: Update package.json

Add the following scripts to your `package.json`:

```json
{
  "name": "stratum-tester",
  "version": "1.0.0",
  "type": "module",
  "scripts": {
    "test": "vitest",
    "test:ui": "vitest --ui",
    "test:run": "vitest run",
    "test:coverage": "vitest run --coverage",
    "test:watch": "vitest --watch"
  },
  "devDependencies": {
    "@vitest/coverage-v8": "^1.0.0",
    "@vitest/ui": "^1.0.0",
    "happy-dom": "^12.0.0",
    "jsdom": "^23.0.0",
    "vitest": "^1.0.0"
  }
}
```

### Step 4: Verify Configuration Files

Ensure these files exist in your project root:

1. **vitest.config.js** - Already created
2. **tests/setup.js** - Already created
3. **tests/README.md** - Already created

### Step 5: Run Tests

Run all tests:
```bash
npm test
```

Run tests once (good for CI):
```bash
npm run test:run
```

Run tests with UI:
```bash
npm run test:ui
```

Run with coverage report:
```bash
npm run test:coverage
```

## Troubleshooting

### Issue: "Cannot find module 'vitest'"

**Solution:** Make sure you installed the dependencies:
```bash
npm install --save-dev vitest jsdom
```

### Issue: "localStorage is not defined"

**Solution:** Ensure `environment: 'jsdom'` is set in `vitest.config.js` and that the setup file is configured correctly.

### Issue: "Module resolution errors"

**Solution:** Check that your imports use the correct paths. For the i18n tests, the test files create mock implementations rather than importing the actual i18n.js to avoid Tauri-specific dependencies.

### Issue: Test files not found

**Solution:** Make sure your test files are in the `tests/` directory and have the `.test.js` or `.spec.js` extension.

## Alternative: Running Without Installation

If you want to verify the test structure without installing dependencies, you can read through the test files to understand what they're testing:

1. **tests/i18n.test.js** - Unit tests for core functionality
2. **tests/i18n.integration.test.js** - Integration tests for user flows
3. **tests/i18n.validation.test.js** - Validation tests for completeness
4. **tests/i18n.dom.test.js** - DOM manipulation tests

## CI/CD Integration

### GitHub Actions Example

Create `.github/workflows/test.yml`:

```yaml
name: Tests

on:
  push:
    branches: [ main, develop ]
  pull_request:
    branches: [ main, develop ]

jobs:
  test:
    runs-on: ubuntu-latest

    steps:
    - uses: actions/checkout@v3

    - name: Setup Node.js
      uses: actions/setup-node@v3
      with:
        node-version: '18'

    - name: Install dependencies
      run: npm ci

    - name: Run tests
      run: npm run test:run

    - name: Generate coverage
      run: npm run test:coverage

    - name: Upload coverage to Codecov
      uses: codecov/codecov-action@v3
      with:
        files: ./coverage/lcov.info
        flags: frontend
        name: i18n-tests
```

## VS Code Integration

For better developer experience in VS Code, install the Vitest extension:

1. Open VS Code
2. Go to Extensions (Ctrl+Shift+X)
3. Search for "Vitest"
4. Install the official Vitest extension by Anthony Fu

This will give you:
- Inline test results
- Test debugging
- Run tests from editor
- Coverage highlighting

## Writing Additional Tests

When adding new features to the i18n system:

### 1. Add Unit Tests

In `tests/i18n.test.js`, add tests for core functionality:

```javascript
it('should handle new feature', () => {
  // Test implementation
  expect(result).toBe(expected);
});
```

### 2. Add Integration Tests

In `tests/i18n.integration.test.js`, test user workflows:

```javascript
it('should complete user flow for new feature', () => {
  // Test full user experience
});
```

### 3. Add Validation Tests

In `tests/i18n.validation.test.js`, ensure data integrity:

```javascript
it('should validate new translation keys', () => {
  // Test translation completeness
});
```

## Code Coverage Goals

Aim for these coverage thresholds:

- **Statements**: 90%+
- **Branches**: 85%+
- **Functions**: 90%+
- **Lines**: 90%+

View coverage report after running:
```bash
npm run test:coverage
```

Then open `coverage/index.html` in your browser.

## Support

If you encounter issues:

1. Check the [Vitest documentation](https://vitest.dev/)
2. Review the test files for examples
3. Ensure all dependencies are installed correctly
4. Check that file paths are correct in `vitest.config.js`
