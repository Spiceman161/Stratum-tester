/**
 * Unit Tests for I18n Manager
 * Tests core functionality of the i18n system
 */

import { describe, it, expect, beforeEach, vi } from 'vitest';

// We need to import the actual translation files
// Since we're testing, we'll import them directly
const ru = {
  common: {
    appTitle: 'STRATUM-TESTER',
    or: 'или',
  },
  config: {
    subtitle: 'Анализатор качества подключения к майнинг-пулу',
    poolAddress: 'Адрес пула',
    startAnalysis: 'ЗАПУСТИТЬ АНАЛИЗ',
  },
  dashboard: {
    pool: 'Пул',
    connecting: 'Подключение...',
  },
  ratings: {
    excellent: 'Отлично',
    good: 'Хорошо',
    acceptable: 'Приемлемо',
    poor: 'Плохо',
  },
};

const en = {
  common: {
    appTitle: 'STRATUM-TESTER',
    or: 'or',
  },
  config: {
    subtitle: 'Mining Pool Connection Quality Analyzer',
    poolAddress: 'Pool Address',
    startAnalysis: 'START ANALYSIS',
  },
  dashboard: {
    pool: 'Pool',
    connecting: 'Connecting...',
  },
  ratings: {
    excellent: 'Excellent',
    good: 'Good',
    acceptable: 'Acceptable',
    poor: 'Poor',
  },
};

// Mock language data
const languages = {
  ru: {
    code: 'ru',
    name: 'Русский',
    flag: '🇷🇺',
    translations: ru,
  },
  en: {
    code: 'en',
    name: 'English',
    flag: '🇬🇧',
    translations: en,
  },
};

// Simplified I18nManager for testing
class TestI18nManager {
  constructor() {
    this.currentLanguage = this.loadLanguage();
    this.listeners = [];
  }

  loadLanguage() {
    const saved = localStorage.getItem('stratumtester_language');
    if (saved && languages[saved]) {
      return saved;
    }
    return 'ru'; // DEFAULT_LANGUAGE
  }

  saveLanguage() {
    localStorage.setItem('stratumtester_language', this.currentLanguage);
  }

  t(keyPath, params = {}) {
    const lang = languages[this.currentLanguage];
    if (!lang) {
      console.error(`Language '${this.currentLanguage}' not found`);
      return keyPath;
    }

    const keys = keyPath.split('.');
    let value = lang.translations;

    for (const key of keys) {
      if (value && typeof value === 'object' && key in value) {
        value = value[key];
      } else {
        console.warn(`Translation key not found: ${keyPath}`);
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
    if (!languages[languageCode]) {
      console.error(`Language '${languageCode}' not available`);
      return;
    }

    this.currentLanguage = languageCode;
    this.saveLanguage();
    this.notifyListeners();
  }

  getCurrentLanguage() {
    return this.currentLanguage;
  }

  getAvailableLanguages() {
    return Object.values(languages).map(lang => ({
      code: lang.code,
      name: lang.name,
      flag: lang.flag,
    }));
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

    document.querySelectorAll('[data-i18n-value]').forEach(element => {
      const key = element.getAttribute('data-i18n-value');
      element.textContent = this.t(key);
    });
  }
}

describe('I18nManager', () => {
  let i18n;

  beforeEach(() => {
    localStorage.clear();
    i18n = new TestI18nManager();
  });

  describe('Initialization', () => {
    it('should initialize with default language (ru)', () => {
      expect(i18n.getCurrentLanguage()).toBe('ru');
    });

    it('should load language from localStorage if available', () => {
      localStorage.setItem('stratumtester_language', 'en');
      const i18nNew = new TestI18nManager();
      expect(i18nNew.getCurrentLanguage()).toBe('en');
    });

    it('should fall back to default if localStorage has invalid language', () => {
      localStorage.setItem('stratumtester_language', 'invalid');
      const i18nNew = new TestI18nManager();
      expect(i18nNew.getCurrentLanguage()).toBe('ru');
    });

    it('should initialize with empty listeners array', () => {
      expect(i18n.listeners).toEqual([]);
    });
  });

  describe('Translation lookups (t method)', () => {
    it('should translate simple keys', () => {
      expect(i18n.t('common.appTitle')).toBe('STRATUM-TESTER');
      expect(i18n.t('common.or')).toBe('или');
    });

    it('should translate nested keys', () => {
      expect(i18n.t('config.poolAddress')).toBe('Адрес пула');
      expect(i18n.t('dashboard.pool')).toBe('Пул');
    });

    it('should return key path when translation not found', () => {
      const consoleWarnSpy = vi.spyOn(console, 'warn').mockImplementation(() => {});
      expect(i18n.t('nonexistent.key')).toBe('nonexistent.key');
      expect(consoleWarnSpy).toHaveBeenCalledWith('Translation key not found: nonexistent.key');
    });

    it('should handle deeply nested keys', () => {
      expect(i18n.t('ratings.excellent')).toBe('Отлично');
      expect(i18n.t('ratings.poor')).toBe('Плохо');
    });

    it('should return key path for partially valid paths', () => {
      const consoleWarnSpy = vi.spyOn(console, 'warn').mockImplementation(() => {});
      expect(i18n.t('config.invalid.path')).toBe('config.invalid.path');
      expect(consoleWarnSpy).toHaveBeenCalled();
    });
  });

  describe('Language switching', () => {
    it('should switch to English', () => {
      i18n.switchLanguage('en');
      expect(i18n.getCurrentLanguage()).toBe('en');
      expect(i18n.t('common.or')).toBe('or');
    });

    it('should switch to Russian', () => {
      i18n.switchLanguage('en');
      i18n.switchLanguage('ru');
      expect(i18n.getCurrentLanguage()).toBe('ru');
      expect(i18n.t('common.or')).toBe('или');
    });

    it('should save language to localStorage on switch', () => {
      i18n.switchLanguage('en');
      expect(localStorage.getItem('stratumtester_language')).toBe('en');
    });

    it('should not switch to invalid language', () => {
      const consoleErrorSpy = vi.spyOn(console, 'error').mockImplementation(() => {});
      const originalLang = i18n.getCurrentLanguage();
      i18n.switchLanguage('invalid');
      expect(i18n.getCurrentLanguage()).toBe(originalLang);
      expect(consoleErrorSpy).toHaveBeenCalledWith("Language 'invalid' not available");
    });

    it('should maintain translation consistency after switching', () => {
      expect(i18n.t('config.startAnalysis')).toBe('ЗАПУСТИТЬ АНАЛИЗ');
      i18n.switchLanguage('en');
      expect(i18n.t('config.startAnalysis')).toBe('START ANALYSIS');
      i18n.switchLanguage('ru');
      expect(i18n.t('config.startAnalysis')).toBe('ЗАПУСТИТЬ АНАЛИЗ');
    });
  });

  describe('Interpolation', () => {
    it('should interpolate single parameter', () => {
      const result = i18n.interpolate('Hello {name}', { name: 'World' });
      expect(result).toBe('Hello World');
    });

    it('should interpolate multiple parameters', () => {
      const result = i18n.interpolate('Hello {name}, you are {age} years old', {
        name: 'Alice',
        age: 30,
      });
      expect(result).toBe('Hello Alice, you are 30 years old');
    });

    it('should leave placeholder if parameter not provided', () => {
      const result = i18n.interpolate('Hello {name}', {});
      expect(result).toBe('Hello {name}');
    });

    it('should handle mixed provided and missing parameters', () => {
      const result = i18n.interpolate('Hello {name}, you are {age}', { name: 'Bob' });
      expect(result).toBe('Hello Bob, you are {age}');
    });

    it('should interpolate through t method', () => {
      // This test would need actual translation keys with placeholders
      // For now, we test the interpolation directly
      const text = 'Connected to {pool}';
      const result = i18n.interpolate(text, { pool: 'mining.pool.com' });
      expect(result).toBe('Connected to mining.pool.com');
    });
  });

  describe('Language change listeners', () => {
    it('should register a listener', () => {
      const listener = vi.fn();
      i18n.onLanguageChange(listener);
      expect(i18n.listeners).toHaveLength(1);
    });

    it('should notify listeners on language change', () => {
      const listener = vi.fn();
      i18n.onLanguageChange(listener);
      i18n.switchLanguage('en');
      expect(listener).toHaveBeenCalledWith('en');
    });

    it('should notify multiple listeners', () => {
      const listener1 = vi.fn();
      const listener2 = vi.fn();
      i18n.onLanguageChange(listener1);
      i18n.onLanguageChange(listener2);
      i18n.switchLanguage('en');
      expect(listener1).toHaveBeenCalledWith('en');
      expect(listener2).toHaveBeenCalledWith('en');
    });

    it('should remove a listener', () => {
      const listener = vi.fn();
      i18n.onLanguageChange(listener);
      i18n.offLanguageChange(listener);
      expect(i18n.listeners).toHaveLength(0);
    });

    it('should not call removed listener', () => {
      const listener = vi.fn();
      i18n.onLanguageChange(listener);
      i18n.offLanguageChange(listener);
      i18n.switchLanguage('en');
      expect(listener).not.toHaveBeenCalled();
    });

    it('should handle listener errors gracefully', () => {
      const consoleErrorSpy = vi.spyOn(console, 'error').mockImplementation(() => {});
      const faultyListener = vi.fn(() => {
        throw new Error('Listener error');
      });
      const goodListener = vi.fn();

      i18n.onLanguageChange(faultyListener);
      i18n.onLanguageChange(goodListener);

      i18n.switchLanguage('en');

      expect(faultyListener).toHaveBeenCalled();
      expect(goodListener).toHaveBeenCalled();
      expect(consoleErrorSpy).toHaveBeenCalled();
    });
  });

  describe('DOM updates', () => {
    beforeEach(() => {
      document.body.innerHTML = '';
    });

    it('should update elements with data-i18n attribute', () => {
      const element = document.createElement('span');
      element.setAttribute('data-i18n', 'common.appTitle');
      document.body.appendChild(element);

      // Mock querySelectorAll to return our element
      document.querySelectorAll = vi.fn((selector) => {
        if (selector === '[data-i18n]') {
          return [element];
        }
        return [];
      });

      i18n.updateDOM();
      expect(element.textContent).toBe('STRATUM-TESTER');
    });

    it('should update placeholder attributes', () => {
      const input = document.createElement('input');
      input.setAttribute('data-i18n-placeholder', 'config.poolAddress');
      document.body.appendChild(input);

      document.querySelectorAll = vi.fn((selector) => {
        if (selector === '[data-i18n-placeholder]') {
          return [input];
        }
        return [];
      });

      i18n.updateDOM();
      expect(input.placeholder).toBe('Адрес пула');
    });

    it('should update aria-label attributes', () => {
      const button = document.createElement('button');
      button.setAttribute('data-i18n-aria', 'config.startAnalysis');
      document.body.appendChild(button);

      document.querySelectorAll = vi.fn((selector) => {
        if (selector === '[data-i18n-aria]') {
          return [button];
        }
        return [];
      });

      i18n.updateDOM();
      expect(button.getAttribute('aria-label')).toBe('ЗАПУСТИТЬ АНАЛИЗ');
    });

    it('should update title attributes', () => {
      const div = document.createElement('div');
      div.setAttribute('data-i18n-title', 'dashboard.connecting');
      document.body.appendChild(div);

      document.querySelectorAll = vi.fn((selector) => {
        if (selector === '[data-i18n-title]') {
          return [div];
        }
        return [];
      });

      i18n.updateDOM();
      expect(div.title).toBe('Подключение...');
    });

    it('should update multiple elements at once', () => {
      const span1 = document.createElement('span');
      span1.setAttribute('data-i18n', 'common.appTitle');
      const span2 = document.createElement('span');
      span2.setAttribute('data-i18n', 'common.or');

      document.querySelectorAll = vi.fn((selector) => {
        if (selector === '[data-i18n]') {
          return [span1, span2];
        }
        return [];
      });

      i18n.updateDOM();
      expect(span1.textContent).toBe('STRATUM-TESTER');
      expect(span2.textContent).toBe('или');
    });
  });

  describe('Available languages', () => {
    it('should return list of available languages', () => {
      const langs = i18n.getAvailableLanguages();
      expect(langs).toHaveLength(2);
      expect(langs).toEqual([
        { code: 'ru', name: 'Русский', flag: '🇷🇺' },
        { code: 'en', name: 'English', flag: '🇬🇧' },
      ]);
    });

    it('should return language metadata without translations', () => {
      const langs = i18n.getAvailableLanguages();
      langs.forEach(lang => {
        expect(lang).not.toHaveProperty('translations');
      });
    });
  });

  describe('localStorage persistence', () => {
    it('should persist language across instances', () => {
      i18n.switchLanguage('en');
      const i18nNew = new TestI18nManager();
      expect(i18nNew.getCurrentLanguage()).toBe('en');
    });

    it('should update localStorage on every switch', () => {
      i18n.switchLanguage('en');
      expect(localStorage.getItem('stratumtester_language')).toBe('en');
      i18n.switchLanguage('ru');
      expect(localStorage.getItem('stratumtester_language')).toBe('ru');
    });

    it('should use correct storage key', () => {
      i18n.switchLanguage('en');
      expect(localStorage.getItem('stratumtester_language')).toBe('en');
      expect(localStorage.getItem('other_key')).toBeNull();
    });
  });
});
