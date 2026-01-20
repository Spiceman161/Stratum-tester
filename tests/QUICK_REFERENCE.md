# I18n Testing Quick Reference

## Quick Setup (3 Steps)

```bash
# 1. Install dependencies
npm install --save-dev vitest jsdom @vitest/ui @vitest/coverage-v8

# 2. Add scripts to package.json (see package.json.example)

# 3. Run tests
npm test
```

## Common Commands

```bash
# Development
npm test                    # Run tests in watch mode
npm test -- tests/i18n.test.js  # Run specific file

# CI/CD
npm run test:run           # Run once and exit
npm run test:coverage      # Generate coverage report

# Debugging
npm test -- --reporter=verbose  # Detailed output
npm run test:ui            # Visual test runner
npm test -- -t "language"  # Run tests matching pattern
```

## Test File Overview

| File | Purpose | Tests |
|------|---------|-------|
| `i18n.test.js` | Core functionality | 37 |
| `i18n.integration.test.js` | User workflows | 20 |
| `i18n.validation.test.js` | Data integrity | 16 |
| `i18n.dom.test.js` | DOM manipulation | 30 |
| **Total** | | **103** |

## What's Tested

### ✅ Core Features
- [x] Language initialization & loading
- [x] Translation key lookups (t method)
- [x] Language switching
- [x] Parameter interpolation
- [x] localStorage persistence
- [x] Language change listeners

### ✅ DOM Integration
- [x] data-i18n (text content)
- [x] data-i18n-placeholder
- [x] data-i18n-aria
- [x] data-i18n-title
- [x] data-i18n-value
- [x] Automatic updates

### ✅ Data Validation
- [x] Translation completeness
- [x] Structure consistency
- [x] HTML attribute coverage
- [x] No missing translations
- [x] No empty values

### ✅ Edge Cases
- [x] Missing keys
- [x] Invalid languages
- [x] Corrupted localStorage
- [x] Rapid switching
- [x] Large element counts
- [x] Error recovery

## Test Structure

```javascript
describe('Feature name', () => {
  let i18n;

  beforeEach(() => {
    // Setup - runs before each test
    localStorage.clear();
    i18n = new TestI18nManager();
  });

  it('should do something specific', () => {
    // Arrange - set up test data
    const input = 'test.key';

    // Act - perform the action
    const result = i18n.t(input);

    // Assert - verify the result
    expect(result).toBe('Expected Value');
  });
});
```

## Adding New Tests

### 1. Choose the right file
- **Unit test** → `i18n.test.js`
- **User workflow** → `i18n.integration.test.js`
- **Data validation** → `i18n.validation.test.js`
- **DOM feature** → `i18n.dom.test.js`

### 2. Write the test

```javascript
it('should handle new feature', () => {
  // Arrange
  const i18n = new TestI18nManager();

  // Act
  const result = i18n.newMethod();

  // Assert
  expect(result).toBe(expected);
});
```

### 3. Run the test

```bash
npm test -- -t "handle new feature"
```

## Common Assertions

```javascript
// Equality
expect(value).toBe(expected);
expect(value).toEqual(expected);

// Truthiness
expect(value).toBeTruthy();
expect(value).toBeFalsy();
expect(value).toBeNull();
expect(value).toBeUndefined();

// Numbers
expect(value).toBeGreaterThan(10);
expect(value).toBeLessThan(100);

// Strings
expect(string).toContain('substring');
expect(string).toMatch(/regex/);

// Arrays
expect(array).toHaveLength(3);
expect(array).toContain(item);

// Objects
expect(object).toHaveProperty('key');
expect(object).toMatchObject({ key: 'value' });

// Functions
expect(fn).toThrow();
expect(fn).toHaveBeenCalled();
expect(fn).toHaveBeenCalledWith('arg');
```

## Debugging Tests

### Run specific test
```bash
npm test -- tests/i18n.test.js -t "should translate simple keys"
```

### Use console.log
```javascript
it('debug test', () => {
  console.log('Debug value:', result);
  expect(result).toBe(expected);
});
```

### Use test.only
```javascript
it.only('focus on this test', () => {
  // Only this test will run
});
```

### Use test.skip
```javascript
it.skip('skip this test', () => {
  // This test will be skipped
});
```

## Troubleshooting

### ❌ "Cannot find module 'vitest'"
```bash
npm install --save-dev vitest
```

### ❌ "localStorage is not defined"
Check `vitest.config.js`:
```javascript
{
  test: {
    environment: 'jsdom'
  }
}
```

### ❌ Tests timing out
Increase timeout in test:
```javascript
it('slow test', () => {
  // test code
}, 10000); // 10 second timeout
```

### ❌ Tests failing randomly
- Ensure tests are independent
- Clear state in beforeEach
- Check for async operations

## Coverage Goals

| Metric | Target | Command |
|--------|--------|---------|
| Statements | 90% | `npm run test:coverage` |
| Branches | 85% | `npm run test:coverage` |
| Functions | 90% | `npm run test:coverage` |
| Lines | 90% | `npm run test:coverage` |

View coverage:
```bash
npm run test:coverage
open coverage/index.html
```

## CI/CD Integration

### GitHub Actions
```yaml
- name: Run tests
  run: npm run test:run

- name: Coverage
  run: npm run test:coverage
```

### GitLab CI
```yaml
test:
  script:
    - npm ci
    - npm run test:run
```

## File Locations

```
/home/user/Stratum-tester/
├── vitest.config.js           # Vitest configuration
├── tests/
│   ├── setup.js              # Test setup
│   ├── i18n.test.js          # Unit tests
│   ├── i18n.integration.test.js  # Integration
│   ├── i18n.validation.test.js   # Validation
│   ├── i18n.dom.test.js      # DOM tests
│   ├── README.md             # Full docs
│   ├── SETUP_INSTRUCTIONS.md # Setup guide
│   ├── TEST_COVERAGE_REPORT.md   # Coverage
│   ├── IMPLEMENTATION_SUMMARY.md # Summary
│   ├── QUICK_REFERENCE.md    # This file
│   └── package.json.example  # Example config
└── src/
    ├── i18n/
    │   ├── i18n.js          # Main implementation
    │   ├── ru.js            # Russian translations
    │   └── en.js            # English translations
    └── index.html           # HTML with data-i18n
```

## Best Practices

### ✅ DO
- Write descriptive test names
- Test one thing per test
- Use arrange-act-assert pattern
- Clean up after tests
- Run tests before committing

### ❌ DON'T
- Share state between tests
- Use random data without seed
- Test implementation details
- Ignore failing tests
- Skip writing tests

## Resources

- **Vitest Docs**: https://vitest.dev/
- **Setup Guide**: `tests/SETUP_INSTRUCTIONS.md`
- **Full Documentation**: `tests/README.md`
- **Coverage Report**: `tests/TEST_COVERAGE_REPORT.md`
- **Implementation**: `tests/IMPLEMENTATION_SUMMARY.md`

## Getting Help

1. Read error message carefully
2. Check test file for similar examples
3. Read documentation files
4. Check Vitest documentation
5. Run with verbose output: `--reporter=verbose`

## Example Test Session

```bash
$ npm test

 ✓ tests/i18n.test.js (37)
 ✓ tests/i18n.integration.test.js (20)
 ✓ tests/i18n.validation.test.js (16)
 ✓ tests/i18n.dom.test.js (30)

Test Files  4 passed (4)
     Tests  103 passed (103)
  Duration  1.23s
```

## Quick Checklist

Before committing:
- [ ] All tests pass: `npm run test:run`
- [ ] Coverage meets targets: `npm run test:coverage`
- [ ] No console errors
- [ ] Tests are descriptive
- [ ] Edge cases covered

When adding feature:
- [ ] Write test first (TDD)
- [ ] Implement feature
- [ ] Verify test passes
- [ ] Check coverage
- [ ] Update docs if needed

---

**Need more details?** See `tests/README.md` and `tests/SETUP_INSTRUCTIONS.md`
