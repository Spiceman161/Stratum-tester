/**
 * Validation Tests for I18n System
 * Ensures translation completeness and consistency
 */

import { describe, it, expect } from 'vitest';
import { readFileSync } from 'fs';
import { join } from 'path';

// Read actual translation files
const readTranslationFile = (filename) => {
  try {
    const filePath = join(process.cwd(), 'src', 'i18n', filename);
    const content = readFileSync(filePath, 'utf-8');

    // Extract the exported object using a simple regex
    // This matches: export const en = { ... };
    const match = content.match(/export\s+const\s+\w+\s*=\s*(\{[\s\S]*\});?\s*$/m);
    if (!match) {
      throw new Error(`Could not parse ${filename}`);
    }

    // Use Function constructor to safely evaluate the object literal
    // This is safer than eval and works for object literals
    const objectString = match[1];
    const translationObject = new Function(`return ${objectString}`)();

    return translationObject;
  } catch (error) {
    console.error(`Error reading ${filename}:`, error);
    return null;
  }
};

describe('I18n Validation Tests', () => {
  let ruTranslations;
  let enTranslations;

  // Load translations before running tests
  beforeAll(() => {
    ruTranslations = readTranslationFile('ru.js');
    enTranslations = readTranslationFile('en.js');
  });

  describe('Translation file loading', () => {
    it('should successfully load Russian translations', () => {
      expect(ruTranslations).not.toBeNull();
      expect(typeof ruTranslations).toBe('object');
    });

    it('should successfully load English translations', () => {
      expect(enTranslations).not.toBeNull();
      expect(typeof enTranslations).toBe('object');
    });
  });

  describe('Structure consistency', () => {
    it('should have same top-level keys in both languages', () => {
      if (!ruTranslations || !enTranslations) {
        console.warn('Skipping test: translations not loaded');
        return;
      }

      const ruKeys = Object.keys(ruTranslations).sort();
      const enKeys = Object.keys(enTranslations).sort();

      expect(enKeys).toEqual(ruKeys);
    });

    it('should have matching nested structure', () => {
      if (!ruTranslations || !enTranslations) {
        console.warn('Skipping test: translations not loaded');
        return;
      }

      const compareStructure = (obj1, obj2, path = '') => {
        const keys1 = Object.keys(obj1 || {}).sort();
        const keys2 = Object.keys(obj2 || {}).sort();

        // Check if keys match
        expect(keys2).toEqual(keys1);

        // Recursively check nested objects
        keys1.forEach(key => {
          const newPath = path ? `${path}.${key}` : key;
          const val1 = obj1[key];
          const val2 = obj2[key];

          if (typeof val1 === 'object' && val1 !== null) {
            expect(typeof val2).toBe('object');
            compareStructure(val1, val2, newPath);
          } else {
            expect(typeof val2).toBe(typeof val1);
          }
        });
      };

      compareStructure(ruTranslations, enTranslations);
    });
  });

  describe('Translation completeness', () => {
    const getAllKeys = (obj, prefix = '') => {
      let keys = [];
      for (const [key, value] of Object.entries(obj)) {
        const fullKey = prefix ? `${prefix}.${key}` : key;
        if (typeof value === 'object' && value !== null) {
          keys = keys.concat(getAllKeys(value, fullKey));
        } else {
          keys.push(fullKey);
        }
      }
      return keys;
    };

    it('should have all Russian keys in English', () => {
      if (!ruTranslations || !enTranslations) {
        console.warn('Skipping test: translations not loaded');
        return;
      }

      const ruKeys = getAllKeys(ruTranslations);
      const enKeys = getAllKeys(enTranslations);

      ruKeys.forEach(key => {
        expect(enKeys).toContain(key);
      });
    });

    it('should have all English keys in Russian', () => {
      if (!ruTranslations || !enTranslations) {
        console.warn('Skipping test: translations not loaded');
        return;
      }

      const ruKeys = getAllKeys(ruTranslations);
      const enKeys = getAllKeys(enTranslations);

      enKeys.forEach(key => {
        expect(ruKeys).toContain(key);
      });
    });

    it('should not have any empty string translations', () => {
      if (!ruTranslations || !enTranslations) {
        console.warn('Skipping test: translations not loaded');
        return;
      }

      const checkForEmptyStrings = (obj, lang, path = '') => {
        for (const [key, value] of Object.entries(obj)) {
          const fullKey = path ? `${path}.${key}` : key;
          if (typeof value === 'object' && value !== null) {
            checkForEmptyStrings(value, lang, fullKey);
          } else if (typeof value === 'string') {
            expect(value.trim()).not.toBe('');
          }
        }
      };

      checkForEmptyStrings(ruTranslations, 'ru');
      checkForEmptyStrings(enTranslations, 'en');
    });

    it('should not have any null or undefined translations', () => {
      if (!ruTranslations || !enTranslations) {
        console.warn('Skipping test: translations not loaded');
        return;
      }

      const checkForNullUndefined = (obj, lang, path = '') => {
        for (const [key, value] of Object.entries(obj)) {
          const fullKey = path ? `${path}.${key}` : key;
          if (typeof value === 'object' && value !== null) {
            checkForNullUndefined(value, lang, fullKey);
          } else {
            expect(value).not.toBeNull();
            expect(value).not.toBeUndefined();
          }
        }
      };

      checkForNullUndefined(ruTranslations, 'ru');
      checkForNullUndefined(enTranslations, 'en');
    });
  });

  describe('HTML coverage validation', () => {
    let htmlContent;

    beforeAll(() => {
      try {
        const htmlPath = join(process.cwd(), 'src', 'index.html');
        htmlContent = readFileSync(htmlPath, 'utf-8');
      } catch (error) {
        console.error('Error reading index.html:', error);
        htmlContent = '';
      }
    });

    it('should load HTML file', () => {
      expect(htmlContent).not.toBe('');
    });

    const extractDataI18nAttributes = (html) => {
      const attributes = {
        'data-i18n': [],
        'data-i18n-placeholder': [],
        'data-i18n-aria': [],
        'data-i18n-title': [],
        'data-i18n-value': [],
      };

      const patterns = {
        'data-i18n': /data-i18n="([^"]+)"/g,
        'data-i18n-placeholder': /data-i18n-placeholder="([^"]+)"/g,
        'data-i18n-aria': /data-i18n-aria="([^"]+)"/g,
        'data-i18n-title': /data-i18n-title="([^"]+)"/g,
        'data-i18n-value': /data-i18n-value="([^"]+)"/g,
      };

      for (const [attr, pattern] of Object.entries(patterns)) {
        let match;
        while ((match = pattern.exec(html)) !== null) {
          attributes[attr].push(match[1]);
        }
      }

      return attributes;
    };

    it('should have translations for all data-i18n attributes in HTML', () => {
      if (!ruTranslations || !enTranslations || !htmlContent) {
        console.warn('Skipping test: required files not loaded');
        return;
      }

      const attributes = extractDataI18nAttributes(htmlContent);
      const allKeys = [...new Set([
        ...attributes['data-i18n'],
        ...attributes['data-i18n-placeholder'],
        ...attributes['data-i18n-aria'],
        ...attributes['data-i18n-title'],
        ...attributes['data-i18n-value'],
      ])];

      const getValue = (obj, path) => {
        const keys = path.split('.');
        let value = obj;
        for (const key of keys) {
          if (value && typeof value === 'object' && key in value) {
            value = value[key];
          } else {
            return undefined;
          }
        }
        return value;
      };

      const missingInRu = [];
      const missingInEn = [];

      allKeys.forEach(key => {
        const ruValue = getValue(ruTranslations, key);
        const enValue = getValue(enTranslations, key);

        if (ruValue === undefined) {
          missingInRu.push(key);
        }
        if (enValue === undefined) {
          missingInEn.push(key);
        }
      });

      if (missingInRu.length > 0) {
        console.error('Missing Russian translations:', missingInRu);
      }
      if (missingInEn.length > 0) {
        console.error('Missing English translations:', missingInEn);
      }

      expect(missingInRu).toEqual([]);
      expect(missingInEn).toEqual([]);
    });

    it('should find data-i18n attributes in HTML', () => {
      if (!htmlContent) {
        console.warn('Skipping test: HTML not loaded');
        return;
      }

      const attributes = extractDataI18nAttributes(htmlContent);
      const totalAttributes = Object.values(attributes).flat().length;

      // The HTML should have at least some i18n attributes
      expect(totalAttributes).toBeGreaterThan(0);
    });
  });

  describe('Translation quality', () => {
    it('should not have obvious translation placeholders', () => {
      if (!ruTranslations || !enTranslations) {
        console.warn('Skipping test: translations not loaded');
        return;
      }

      const placeholders = ['TODO', 'FIXME', 'XXX', 'PLACEHOLDER', 'TRANSLATE'];

      const checkForPlaceholders = (obj, lang, path = '') => {
        for (const [key, value] of Object.entries(obj)) {
          const fullKey = path ? `${path}.${key}` : key;
          if (typeof value === 'object' && value !== null) {
            checkForPlaceholders(value, lang, fullKey);
          } else if (typeof value === 'string') {
            placeholders.forEach(placeholder => {
              expect(value.toUpperCase()).not.toContain(placeholder);
            });
          }
        }
      };

      checkForPlaceholders(ruTranslations, 'ru');
      checkForPlaceholders(enTranslations, 'en');
    });

    it('should have different translations between languages (not just copied)', () => {
      if (!ruTranslations || !enTranslations) {
        console.warn('Skipping test: translations not loaded');
        return;
      }

      // Count how many translations are identical
      let identicalCount = 0;
      let totalCount = 0;

      const compareValues = (obj1, obj2, path = '') => {
        for (const key of Object.keys(obj1)) {
          const val1 = obj1[key];
          const val2 = obj2[key];
          const fullKey = path ? `${path}.${key}` : key;

          if (typeof val1 === 'object' && val1 !== null) {
            compareValues(val1, val2, fullKey);
          } else if (typeof val1 === 'string') {
            totalCount++;
            // Skip technical terms that should be the same (e.g., "Stratum V1")
            const technicalTerms = ['STRATUM-TESTER', 'Stratum V1', 'Stratum V2', 'ICMP', 'JSON-RPC'];
            if (!technicalTerms.some(term => val1.includes(term))) {
              if (val1 === val2) {
                identicalCount++;
              }
            }
          }
        }
      };

      compareValues(ruTranslations, enTranslations);

      // Most translations should be different (less than 20% identical)
      const identicalPercentage = (identicalCount / totalCount) * 100;
      expect(identicalPercentage).toBeLessThan(20);
    });
  });

  describe('Required sections', () => {
    it('should have all required top-level sections', () => {
      if (!ruTranslations || !enTranslations) {
        console.warn('Skipping test: translations not loaded');
        return;
      }

      const requiredSections = [
        'common',
        'config',
        'dashboard',
        'report',
        'multi',
        'ratings',
        'messages',
        'time',
        'banner',
        'language',
      ];

      requiredSections.forEach(section => {
        expect(ruTranslations).toHaveProperty(section);
        expect(enTranslations).toHaveProperty(section);
      });
    });

    it('should have required rating translations', () => {
      if (!ruTranslations || !enTranslations) {
        console.warn('Skipping test: translations not loaded');
        return;
      }

      const requiredRatings = ['excellent', 'good', 'acceptable', 'poor'];

      requiredRatings.forEach(rating => {
        expect(ruTranslations.ratings).toHaveProperty(rating);
        expect(enTranslations.ratings).toHaveProperty(rating);
        expect(typeof ruTranslations.ratings[rating]).toBe('string');
        expect(typeof enTranslations.ratings[rating]).toBe('string');
      });
    });

    it('should have time unit translations', () => {
      if (!ruTranslations || !enTranslations) {
        console.warn('Skipping test: translations not loaded');
        return;
      }

      const timeUnits = ['hours', 'minutes', 'seconds'];

      timeUnits.forEach(unit => {
        expect(ruTranslations.time).toHaveProperty(unit);
        expect(enTranslations.time).toHaveProperty(unit);
      });
    });
  });
});
