/**
 * Vitest Setup File
 * Runs before each test suite to set up the testing environment
 */

import { beforeEach, afterEach, vi } from 'vitest';

// Mock localStorage for testing
const localStorageMock = (() => {
  let store = {};

  return {
    getItem: (key) => store[key] || null,
    setItem: (key, value) => {
      store[key] = value.toString();
    },
    removeItem: (key) => {
      delete store[key];
    },
    clear: () => {
      store = {};
    },
    get length() {
      return Object.keys(store).length;
    },
    key: (index) => {
      const keys = Object.keys(store);
      return keys[index] || null;
    },
  };
})();

// Set up global mocks before each test
beforeEach(() => {
  // Reset localStorage before each test
  localStorageMock.clear();
  global.localStorage = localStorageMock;

  // Mock console methods to keep test output clean
  // You can remove these if you want to see console output during tests
  vi.spyOn(console, 'error').mockImplementation(() => {});
  vi.spyOn(console, 'warn').mockImplementation(() => {});
  vi.spyOn(console, 'log').mockImplementation(() => {});
});

// Clean up after each test
afterEach(() => {
  // Restore console methods
  vi.restoreAllMocks();

  // Clear localStorage
  localStorageMock.clear();
});

// Mock document.querySelectorAll for DOM tests
global.document = global.document || {
  querySelectorAll: () => [],
};
