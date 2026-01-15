import { defineConfig } from 'vitest/config';
import path from 'path';

export default defineConfig({
  test: {
    // Enable global test APIs (describe, it, expect, etc.) without imports
    globals: true,

    // Use jsdom environment for DOM testing
    environment: 'jsdom',

    // Setup file to run before each test suite
    setupFiles: ['./tests/setup.js'],

    // Code coverage configuration
    coverage: {
      provider: 'v8',
      reporter: ['text', 'json', 'html', 'lcov'],
      exclude: [
        'node_modules/',
        'tests/',
        'dist/',
        'src-tauri/',
        '*.config.js',
        '*.config.ts',
      ],
      include: ['src/**/*.js'],
      // Thresholds for coverage (optional - uncomment to enforce)
      // thresholds: {
      //   lines: 80,
      //   functions: 80,
      //   branches: 80,
      //   statements: 80,
      // },
    },

    // Test timeout (5 seconds default)
    testTimeout: 5000,

    // Hook timeouts
    hookTimeout: 10000,

    // Reporter configuration
    reporters: ['verbose'],

    // Include patterns
    include: ['tests/**/*.test.js', 'tests/**/*.spec.js'],

    // Exclude patterns
    exclude: ['node_modules', 'dist', 'src-tauri'],
  },

  // Path resolution
  resolve: {
    alias: {
      '@': path.resolve(__dirname, './src'),
      '@i18n': path.resolve(__dirname, './src/i18n'),
      '@scripts': path.resolve(__dirname, './src/scripts'),
    },
  },
});
