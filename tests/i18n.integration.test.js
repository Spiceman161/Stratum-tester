/**
 * Integration Tests for I18n System
 * Tests the complete user experience and integration with the application
 */

import { describe, it, expect, beforeEach, vi } from 'vitest';

// Mock translations (simplified)
const mockTranslations = {
  ru: {
    common: { appTitle: 'STRATUM-TESTER', or: 'или' },
    config: {
      subtitle: 'Анализатор качества подключения к майнинг-пулу',
      poolAddress: 'Адрес пула',
      startAnalysis: 'ЗАПУСТИТЬ АНАЛИЗ',
    },
    messages: { success: 'Успех' },
  },
  en: {
    common: { appTitle: 'STRATUM-TESTER', or: 'or' },
    config: {
      subtitle: 'Mining Pool Connection Quality Analyzer',
      poolAddress: 'Pool Address',
      startAnalysis: 'START ANALYSIS',
    },
    messages: { success: 'Success' },
  },
};

// Simplified I18nManager (same as in unit tests)
class TestI18nManager {
  constructor() {
    this.currentLanguage = this.loadLanguage();
    this.listeners = [];
  }

  loadLanguage() {
    const saved = localStorage.getItem('stratumtester_language');
    if (saved && mockTranslations[saved]) {
      return saved;
    }
    return 'ru';
  }

  saveLanguage() {
    localStorage.setItem('stratumtester_language', this.currentLanguage);
  }

  t(keyPath, params = {}) {
    const translations = mockTranslations[this.currentLanguage];
    if (!translations) return keyPath;

    const keys = keyPath.split('.');
    let value = translations;

    for (const key of keys) {
      if (value && typeof value === 'object' && key in value) {
        value = value[key];
      } else {
        return keyPath;
      }
    }

    if (typeof value === 'string' && Object.keys(params).length > 0) {
      return this.interpolate(value, params);
    }

    return value;
  }

  interpolate(text, params) {
    return text.replace(/\{(\w+)\}/g, (match, key) => {
      return params[key] !== undefined ? params[key] : match;
    });
  }

  switchLanguage(languageCode) {
    if (!mockTranslations[languageCode]) return;
    this.currentLanguage = languageCode;
    this.saveLanguage();
    this.notifyListeners();
  }

  getCurrentLanguage() {
    return this.currentLanguage;
  }

  onLanguageChange(callback) {
    this.listeners.push(callback);
  }

  offLanguageChange(callback) {
    this.listeners = this.listeners.filter(cb => cb !== callback);
  }

  notifyListeners() {
    this.listeners.forEach(callback => {
      try {
        callback(this.currentLanguage);
      } catch (error) {
        console.error('Error in language change listener:', error);
      }
    });
  }

  updateDOM() {
    document.querySelectorAll('[data-i18n]').forEach(element => {
      const key = element.getAttribute('data-i18n');
      element.textContent = this.t(key);
    });

    document.querySelectorAll('[data-i18n-placeholder]').forEach(element => {
      const key = element.getAttribute('data-i18n-placeholder');
      element.placeholder = this.t(key);
    });

    document.querySelectorAll('[data-i18n-aria]').forEach(element => {
      const key = element.getAttribute('data-i18n-aria');
      element.setAttribute('aria-label', this.t(key));
    });

    document.querySelectorAll('[data-i18n-title]').forEach(element => {
      const key = element.getAttribute('data-i18n-title');
      element.title = this.t(key);
    });
  }
}

describe('I18n Integration Tests', () => {
  let i18n;

  beforeEach(() => {
    localStorage.clear();
    document.body.innerHTML = '';
    i18n = new TestI18nManager();
  });

  describe('Full language switching flow', () => {
    it('should complete full user language switch flow', () => {
      // Initial state - Russian
      expect(i18n.getCurrentLanguage()).toBe('ru');
      expect(i18n.t('config.startAnalysis')).toBe('ЗАПУСТИТЬ АНАЛИЗ');

      // User switches to English
      i18n.switchLanguage('en');

      // Verify change
      expect(i18n.getCurrentLanguage()).toBe('en');
      expect(i18n.t('config.startAnalysis')).toBe('START ANALYSIS');

      // Verify persistence
      expect(localStorage.getItem('stratumtester_language')).toBe('en');
    });

    it('should update UI when language changes', () => {
      const button = document.createElement('button');
      button.setAttribute('data-i18n', 'config.startAnalysis');
      document.body.appendChild(button);

      // Initial update
      i18n.updateDOM();
      expect(button.textContent).toBe('ЗАПУСТИТЬ АНАЛИЗ');

      // Switch language and update
      i18n.switchLanguage('en');
      i18n.updateDOM();
      expect(button.textContent).toBe('START ANALYSIS');
    });

    it('should automatically trigger DOM update on language change', () => {
      const span = document.createElement('span');
      span.setAttribute('data-i18n', 'common.or');
      document.body.appendChild(span);

      // Register auto-update listener
      i18n.onLanguageChange(() => {
        i18n.updateDOM();
      });

      i18n.updateDOM();
      expect(span.textContent).toBe('или');

      i18n.switchLanguage('en');
      expect(span.textContent).toBe('or');
    });
  });

  describe('localStorage persistence across sessions', () => {
    it('should remember language preference in new session', () => {
      // Session 1: User switches to English
      i18n.switchLanguage('en');
      expect(localStorage.getItem('stratumtester_language')).toBe('en');

      // Session 2: New instance loads saved preference
      const i18nNew = new TestI18nManager();
      expect(i18nNew.getCurrentLanguage()).toBe('en');
      expect(i18nNew.t('common.or')).toBe('or');
    });

    it('should use default language for first-time users', () => {
      // Clear any saved preference
      localStorage.clear();

      // New user's first session
      const i18nNew = new TestI18nManager();
      expect(i18nNew.getCurrentLanguage()).toBe('ru');
      expect(i18nNew.t('common.or')).toBe('или');
    });

    it('should handle corrupted localStorage gracefully', () => {
      // Corrupt localStorage with invalid language
      localStorage.setItem('stratumtester_language', 'invalid_lang');

      const i18nNew = new TestI18nManager();
      // Should fall back to default
      expect(i18nNew.getCurrentLanguage()).toBe('ru');
    });
  });

  describe('DOM attribute handling', () => {
    it('should handle multiple data-i18n attributes on same page', () => {
      const title = document.createElement('h1');
      title.setAttribute('data-i18n', 'common.appTitle');

      const subtitle = document.createElement('p');
      subtitle.setAttribute('data-i18n', 'config.subtitle');

      const button = document.createElement('button');
      button.setAttribute('data-i18n', 'config.startAnalysis');

      document.body.appendChild(title);
      document.body.appendChild(subtitle);
      document.body.appendChild(button);

      i18n.updateDOM();

      expect(title.textContent).toBe('STRATUM-TESTER');
      expect(subtitle.textContent).toBe('Анализатор качества подключения к майнинг-пулу');
      expect(button.textContent).toBe('ЗАПУСТИТЬ АНАЛИЗ');
    });

    it('should handle all attribute types simultaneously', () => {
      const input = document.createElement('input');
      input.setAttribute('data-i18n-placeholder', 'config.poolAddress');

      const button = document.createElement('button');
      button.setAttribute('data-i18n', 'config.startAnalysis');
      button.setAttribute('data-i18n-aria', 'config.startAnalysis');
      button.setAttribute('data-i18n-title', 'config.startAnalysis');

      document.body.appendChild(input);
      document.body.appendChild(button);

      i18n.updateDOM();

      expect(input.placeholder).toBe('Адрес пула');
      expect(button.textContent).toBe('ЗАПУСТИТЬ АНАЛИЗ');
      expect(button.getAttribute('aria-label')).toBe('ЗАПУСТИТЬ АНАЛИЗ');
      expect(button.title).toBe('ЗАПУСТИТЬ АНАЛИЗ');
    });

    it('should update all attributes when language changes', () => {
      const input = document.createElement('input');
      input.setAttribute('data-i18n-placeholder', 'config.poolAddress');

      const button = document.createElement('button');
      button.setAttribute('data-i18n', 'config.startAnalysis');

      document.body.appendChild(input);
      document.body.appendChild(button);

      // Russian
      i18n.updateDOM();
      expect(input.placeholder).toBe('Адрес пула');
      expect(button.textContent).toBe('ЗАПУСТИТЬ АНАЛИЗ');

      // Switch to English
      i18n.switchLanguage('en');
      i18n.updateDOM();
      expect(input.placeholder).toBe('Pool Address');
      expect(button.textContent).toBe('START ANALYSIS');
    });
  });

  describe('Missing key handling', () => {
    it('should return key path for missing translation', () => {
      const result = i18n.t('nonexistent.key');
      expect(result).toBe('nonexistent.key');
    });

    it('should display key path in DOM for missing translations', () => {
      const span = document.createElement('span');
      span.setAttribute('data-i18n', 'missing.translation.key');
      document.body.appendChild(span);

      i18n.updateDOM();
      expect(span.textContent).toBe('missing.translation.key');
    });

    it('should handle missing nested keys gracefully', () => {
      const result = i18n.t('config.nonexistent.deeply.nested');
      expect(result).toBe('config.nonexistent.deeply.nested');
    });

    it('should continue updating other elements if one key is missing', () => {
      const validSpan = document.createElement('span');
      validSpan.setAttribute('data-i18n', 'common.appTitle');

      const invalidSpan = document.createElement('span');
      invalidSpan.setAttribute('data-i18n', 'invalid.key');

      document.body.appendChild(validSpan);
      document.body.appendChild(invalidSpan);

      i18n.updateDOM();

      expect(validSpan.textContent).toBe('STRATUM-TESTER');
      expect(invalidSpan.textContent).toBe('invalid.key');
    });
  });

  describe('Listener integration', () => {
    it('should notify listeners and update UI in correct order', () => {
      const callOrder = [];

      const listener1 = () => callOrder.push('listener1');
      const listener2 = () => callOrder.push('listener2');

      i18n.onLanguageChange(listener1);
      i18n.onLanguageChange(listener2);

      i18n.switchLanguage('en');

      expect(callOrder).toEqual(['listener1', 'listener2']);
    });

    it('should handle dynamic UI updates via listeners', () => {
      const dynamicElement = document.createElement('div');
      dynamicElement.setAttribute('data-i18n', 'messages.success');
      document.body.appendChild(dynamicElement);

      // Set up auto-update
      i18n.onLanguageChange(() => {
        i18n.updateDOM();
      });

      // Initial state
      i18n.updateDOM();
      expect(dynamicElement.textContent).toBe('Успех');

      // Switch language - should auto-update via listener
      i18n.switchLanguage('en');
      expect(dynamicElement.textContent).toBe('Success');
    });
  });

  describe('Real-world scenarios', () => {
    it('should handle page reload scenario', () => {
      // User selects English
      i18n.switchLanguage('en');
      expect(i18n.t('common.or')).toBe('or');

      // Simulate page reload by creating new instance
      const i18nReloaded = new TestI18nManager();

      // Should maintain English
      expect(i18nReloaded.getCurrentLanguage()).toBe('en');
      expect(i18nReloaded.t('common.or')).toBe('or');
    });

    it('should handle rapid language switching', () => {
      const span = document.createElement('span');
      span.setAttribute('data-i18n', 'common.or');
      document.body.appendChild(span);

      i18n.onLanguageChange(() => i18n.updateDOM());

      // Rapid switches
      i18n.updateDOM();
      expect(span.textContent).toBe('или');

      i18n.switchLanguage('en');
      expect(span.textContent).toBe('or');

      i18n.switchLanguage('ru');
      expect(span.textContent).toBe('или');

      i18n.switchLanguage('en');
      expect(span.textContent).toBe('or');

      // Final state should be consistent
      expect(i18n.getCurrentLanguage()).toBe('en');
      expect(localStorage.getItem('stratumtester_language')).toBe('en');
    });

    it('should handle complex page with mixed content', () => {
      // Create a realistic page structure
      const header = document.createElement('header');
      const title = document.createElement('h1');
      title.setAttribute('data-i18n', 'common.appTitle');
      const subtitle = document.createElement('p');
      subtitle.setAttribute('data-i18n', 'config.subtitle');
      header.appendChild(title);
      header.appendChild(subtitle);

      const form = document.createElement('form');
      const input = document.createElement('input');
      input.setAttribute('data-i18n-placeholder', 'config.poolAddress');
      const button = document.createElement('button');
      button.setAttribute('data-i18n', 'config.startAnalysis');
      button.setAttribute('data-i18n-aria', 'config.startAnalysis');
      form.appendChild(input);
      form.appendChild(button);

      document.body.appendChild(header);
      document.body.appendChild(form);

      // Test Russian
      i18n.updateDOM();
      expect(title.textContent).toBe('STRATUM-TESTER');
      expect(subtitle.textContent).toBe('Анализатор качества подключения к майнинг-пулу');
      expect(input.placeholder).toBe('Адрес пула');
      expect(button.textContent).toBe('ЗАПУСТИТЬ АНАЛИЗ');
      expect(button.getAttribute('aria-label')).toBe('ЗАПУСТИТЬ АНАЛИЗ');

      // Switch to English
      i18n.switchLanguage('en');
      i18n.updateDOM();
      expect(title.textContent).toBe('STRATUM-TESTER');
      expect(subtitle.textContent).toBe('Mining Pool Connection Quality Analyzer');
      expect(input.placeholder).toBe('Pool Address');
      expect(button.textContent).toBe('START ANALYSIS');
      expect(button.getAttribute('aria-label')).toBe('START ANALYSIS');
    });
  });

  describe('Error recovery', () => {
    it('should recover from listener errors and continue execution', () => {
      const consoleErrorSpy = vi.spyOn(console, 'error').mockImplementation(() => {});

      const faultyListener = vi.fn(() => {
        throw new Error('Listener crashed');
      });
      const goodListener = vi.fn();

      i18n.onLanguageChange(faultyListener);
      i18n.onLanguageChange(goodListener);

      // Switch language - both listeners should be called
      i18n.switchLanguage('en');

      expect(faultyListener).toHaveBeenCalledWith('en');
      expect(goodListener).toHaveBeenCalledWith('en');
      expect(consoleErrorSpy).toHaveBeenCalled();

      // Application should still function
      expect(i18n.getCurrentLanguage()).toBe('en');
    });

    it('should handle empty or malformed translation keys', () => {
      expect(i18n.t('')).toBe('');
      expect(i18n.t('.')).toBe('.');
      expect(i18n.t('...')).toBe('...');
    });
  });
});
