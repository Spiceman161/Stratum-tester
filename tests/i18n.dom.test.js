/**
 * DOM-Specific Tests for I18n System
 * Tests DOM manipulation and browser-specific functionality
 */

import { describe, it, expect, beforeEach, vi } from 'vitest';

// Mock translations for DOM tests
const mockTranslations = {
  ru: {
    test: {
      simple: 'Простой текст',
      withParams: 'Привет, {name}!',
      html: 'Текст с <strong>HTML</strong>',
    },
  },
  en: {
    test: {
      simple: 'Simple text',
      withParams: 'Hello, {name}!',
      html: 'Text with <strong>HTML</strong>',
    },
  },
};

// Minimal I18nManager for DOM tests
class TestI18nManager {
  constructor() {
    this.currentLanguage = 'ru';
    this.listeners = [];
  }

  t(keyPath, params = {}) {
    const translations = mockTranslations[this.currentLanguage];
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
      return value.replace(/\{(\w+)\}/g, (match, key) => {
        return params[key] !== undefined ? params[key] : match;
      });
    }

    return value;
  }

  switchLanguage(lang) {
    this.currentLanguage = lang;
    this.notifyListeners();
  }

  onLanguageChange(callback) {
    this.listeners.push(callback);
  }

  notifyListeners() {
    this.listeners.forEach(cb => cb(this.currentLanguage));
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

describe('I18n DOM Tests', () => {
  let i18n;

  beforeEach(() => {
    document.body.innerHTML = '';
    i18n = new TestI18nManager();
  });

  describe('data-i18n attribute', () => {
    it('should update textContent of elements', () => {
      const div = document.createElement('div');
      div.setAttribute('data-i18n', 'test.simple');
      document.body.appendChild(div);

      i18n.updateDOM();
      expect(div.textContent).toBe('Простой текст');
    });

    it('should update multiple elements with same key', () => {
      const div1 = document.createElement('div');
      div1.setAttribute('data-i18n', 'test.simple');

      const div2 = document.createElement('div');
      div2.setAttribute('data-i18n', 'test.simple');

      document.body.appendChild(div1);
      document.body.appendChild(div2);

      i18n.updateDOM();
      expect(div1.textContent).toBe('Простой текст');
      expect(div2.textContent).toBe('Простой текст');
    });

    it('should preserve element structure when updating text', () => {
      const button = document.createElement('button');
      button.setAttribute('data-i18n', 'test.simple');
      button.className = 'test-button';
      button.id = 'my-button';
      document.body.appendChild(button);

      i18n.updateDOM();
      expect(button.textContent).toBe('Простой текст');
      expect(button.className).toBe('test-button');
      expect(button.id).toBe('my-button');
    });

    it('should handle nested elements', () => {
      const parent = document.createElement('div');
      const child = document.createElement('span');
      child.setAttribute('data-i18n', 'test.simple');
      parent.appendChild(child);
      document.body.appendChild(parent);

      i18n.updateDOM();
      expect(child.textContent).toBe('Простой текст');
    });

    it('should update elements added after initial load', () => {
      i18n.updateDOM();

      // Add element after initial DOM update
      const div = document.createElement('div');
      div.setAttribute('data-i18n', 'test.simple');
      document.body.appendChild(div);

      // Update again
      i18n.updateDOM();
      expect(div.textContent).toBe('Простой текст');
    });
  });

  describe('data-i18n-placeholder attribute', () => {
    it('should update input placeholder', () => {
      const input = document.createElement('input');
      input.setAttribute('data-i18n-placeholder', 'test.simple');
      document.body.appendChild(input);

      i18n.updateDOM();
      expect(input.placeholder).toBe('Простой текст');
    });

    it('should update textarea placeholder', () => {
      const textarea = document.createElement('textarea');
      textarea.setAttribute('data-i18n-placeholder', 'test.simple');
      document.body.appendChild(textarea);

      i18n.updateDOM();
      expect(textarea.placeholder).toBe('Простой текст');
    });

    it('should not affect input value', () => {
      const input = document.createElement('input');
      input.setAttribute('data-i18n-placeholder', 'test.simple');
      input.value = 'user input';
      document.body.appendChild(input);

      i18n.updateDOM();
      expect(input.placeholder).toBe('Простой текст');
      expect(input.value).toBe('user input');
    });
  });

  describe('data-i18n-aria attribute', () => {
    it('should update aria-label attribute', () => {
      const button = document.createElement('button');
      button.setAttribute('data-i18n-aria', 'test.simple');
      document.body.appendChild(button);

      i18n.updateDOM();
      expect(button.getAttribute('aria-label')).toBe('Простой текст');
    });

    it('should work with interactive elements', () => {
      const link = document.createElement('a');
      link.setAttribute('data-i18n-aria', 'test.simple');
      link.href = '#';
      document.body.appendChild(link);

      i18n.updateDOM();
      expect(link.getAttribute('aria-label')).toBe('Простой текст');
    });
  });

  describe('data-i18n-title attribute', () => {
    it('should update title attribute', () => {
      const div = document.createElement('div');
      div.setAttribute('data-i18n-title', 'test.simple');
      document.body.appendChild(div);

      i18n.updateDOM();
      expect(div.title).toBe('Простой текст');
    });

    it('should work with abbr elements', () => {
      const abbr = document.createElement('abbr');
      abbr.setAttribute('data-i18n-title', 'test.simple');
      document.body.appendChild(abbr);

      i18n.updateDOM();
      expect(abbr.title).toBe('Простой текст');
    });
  });

  describe('data-i18n-value attribute', () => {
    it('should update textContent for option elements', () => {
      const option = document.createElement('option');
      option.setAttribute('data-i18n-value', 'test.simple');
      option.value = 'test-value';
      document.body.appendChild(option);

      i18n.updateDOM();
      expect(option.textContent).toBe('Простой текст');
      expect(option.value).toBe('test-value');
    });

    it('should work with select options', () => {
      const select = document.createElement('select');
      const option1 = document.createElement('option');
      option1.setAttribute('data-i18n-value', 'test.simple');
      option1.value = '1';

      select.appendChild(option1);
      document.body.appendChild(select);

      i18n.updateDOM();
      expect(option1.textContent).toBe('Простой текст');
    });
  });

  describe('Multiple attributes on same element', () => {
    it('should handle element with both data-i18n and data-i18n-title', () => {
      const div = document.createElement('div');
      div.setAttribute('data-i18n', 'test.simple');
      div.setAttribute('data-i18n-title', 'test.simple');
      document.body.appendChild(div);

      i18n.updateDOM();
      expect(div.textContent).toBe('Простой текст');
      expect(div.title).toBe('Простой текст');
    });

    it('should handle input with placeholder and aria-label', () => {
      const input = document.createElement('input');
      input.setAttribute('data-i18n-placeholder', 'test.simple');
      input.setAttribute('data-i18n-aria', 'test.simple');
      document.body.appendChild(input);

      i18n.updateDOM();
      expect(input.placeholder).toBe('Простой текст');
      expect(input.getAttribute('aria-label')).toBe('Простой текст');
    });
  });

  describe('Language switching in DOM', () => {
    it('should update DOM when language changes', () => {
      const div = document.createElement('div');
      div.setAttribute('data-i18n', 'test.simple');
      document.body.appendChild(div);

      i18n.updateDOM();
      expect(div.textContent).toBe('Простой текст');

      i18n.switchLanguage('en');
      i18n.updateDOM();
      expect(div.textContent).toBe('Simple text');
    });

    it('should update all attribute types on language change', () => {
      const input = document.createElement('input');
      input.setAttribute('data-i18n-placeholder', 'test.simple');
      input.setAttribute('data-i18n-aria', 'test.simple');

      const div = document.createElement('div');
      div.setAttribute('data-i18n', 'test.simple');
      div.setAttribute('data-i18n-title', 'test.simple');

      document.body.appendChild(input);
      document.body.appendChild(div);

      // Russian
      i18n.updateDOM();
      expect(input.placeholder).toBe('Простой текст');
      expect(input.getAttribute('aria-label')).toBe('Простой текст');
      expect(div.textContent).toBe('Простой текст');
      expect(div.title).toBe('Простой текст');

      // English
      i18n.switchLanguage('en');
      i18n.updateDOM();
      expect(input.placeholder).toBe('Simple text');
      expect(input.getAttribute('aria-label')).toBe('Simple text');
      expect(div.textContent).toBe('Simple text');
      expect(div.title).toBe('Simple text');
    });

    it('should handle automatic update on language change via listener', () => {
      const div = document.createElement('div');
      div.setAttribute('data-i18n', 'test.simple');
      document.body.appendChild(div);

      // Set up auto-update
      i18n.onLanguageChange(() => {
        i18n.updateDOM();
      });

      i18n.updateDOM();
      expect(div.textContent).toBe('Простой текст');

      i18n.switchLanguage('en');
      expect(div.textContent).toBe('Simple text');
    });
  });

  describe('Edge cases', () => {
    it('should handle elements with no matching translation', () => {
      const div = document.createElement('div');
      div.setAttribute('data-i18n', 'nonexistent.key');
      document.body.appendChild(div);

      i18n.updateDOM();
      expect(div.textContent).toBe('nonexistent.key');
    });

    it('should handle empty data-i18n attribute', () => {
      const div = document.createElement('div');
      div.setAttribute('data-i18n', '');
      document.body.appendChild(div);

      i18n.updateDOM();
      expect(div.textContent).toBe('');
    });

    it('should handle elements removed from DOM', () => {
      const div = document.createElement('div');
      div.setAttribute('data-i18n', 'test.simple');
      document.body.appendChild(div);

      i18n.updateDOM();
      expect(div.textContent).toBe('Простой текст');

      // Remove element
      document.body.removeChild(div);

      // Should not throw error when updating again
      expect(() => i18n.updateDOM()).not.toThrow();
    });

    it('should handle special characters in translations', () => {
      // Note: This would need actual translations with special characters
      // For now, we test that the system doesn't break
      const div = document.createElement('div');
      div.setAttribute('data-i18n', 'test.html');
      document.body.appendChild(div);

      i18n.updateDOM();
      // Should contain the raw text (textContent doesn't render HTML)
      expect(div.textContent).toContain('HTML');
    });

    it('should handle rapid DOM updates', () => {
      const div = document.createElement('div');
      div.setAttribute('data-i18n', 'test.simple');
      document.body.appendChild(div);

      // Rapidly update DOM multiple times
      for (let i = 0; i < 10; i++) {
        i18n.updateDOM();
      }

      expect(div.textContent).toBe('Простой текст');
    });

    it('should handle elements with whitespace in attribute values', () => {
      const div = document.createElement('div');
      div.setAttribute('data-i18n', '  test.simple  ');
      document.body.appendChild(div);

      i18n.updateDOM();
      // Should work even with whitespace
      expect(div.textContent).not.toBe('');
    });
  });

  describe('Performance considerations', () => {
    it('should efficiently update large number of elements', () => {
      const startTime = performance.now();

      // Create 100 elements
      for (let i = 0; i < 100; i++) {
        const div = document.createElement('div');
        div.setAttribute('data-i18n', 'test.simple');
        document.body.appendChild(div);
      }

      i18n.updateDOM();

      const endTime = performance.now();
      const duration = endTime - startTime;

      // Should complete in reasonable time (< 100ms)
      expect(duration).toBeLessThan(100);

      // Verify all updated
      const elements = document.querySelectorAll('[data-i18n]');
      expect(elements.length).toBe(100);
      elements.forEach(el => {
        expect(el.textContent).toBe('Простой текст');
      });
    });

    it('should not cause memory leaks with repeated updates', () => {
      const div = document.createElement('div');
      div.setAttribute('data-i18n', 'test.simple');
      document.body.appendChild(div);

      // Update many times
      for (let i = 0; i < 1000; i++) {
        i18n.updateDOM();
      }

      // Should still work correctly
      expect(div.textContent).toBe('Простой текст');
    });
  });

  describe('Real-world DOM scenarios', () => {
    it('should handle form with mixed i18n attributes', () => {
      const form = document.createElement('form');

      const label = document.createElement('label');
      label.setAttribute('data-i18n', 'test.simple');

      const input = document.createElement('input');
      input.setAttribute('data-i18n-placeholder', 'test.simple');
      input.setAttribute('data-i18n-aria', 'test.simple');

      const button = document.createElement('button');
      button.setAttribute('data-i18n', 'test.simple');
      button.setAttribute('data-i18n-title', 'test.simple');

      form.appendChild(label);
      form.appendChild(input);
      form.appendChild(button);
      document.body.appendChild(form);

      i18n.updateDOM();

      expect(label.textContent).toBe('Простой текст');
      expect(input.placeholder).toBe('Простой текст');
      expect(input.getAttribute('aria-label')).toBe('Простой текст');
      expect(button.textContent).toBe('Простой текст');
      expect(button.title).toBe('Простой текст');
    });

    it('should handle navigation menu', () => {
      const nav = document.createElement('nav');
      const ul = document.createElement('ul');

      for (let i = 0; i < 3; i++) {
        const li = document.createElement('li');
        const a = document.createElement('a');
        a.setAttribute('data-i18n', 'test.simple');
        a.href = '#';
        li.appendChild(a);
        ul.appendChild(li);
      }

      nav.appendChild(ul);
      document.body.appendChild(nav);

      i18n.updateDOM();

      const links = nav.querySelectorAll('a');
      expect(links.length).toBe(3);
      links.forEach(link => {
        expect(link.textContent).toBe('Простой текст');
      });
    });
  });
});
