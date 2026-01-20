/**
 * I18n Manager for StratumTester
 * Manages translations and language switching
 */

import { ru } from './ru.js';
import { en } from './en.js';

const STORAGE_KEY = 'stratumtester_language';
const DEFAULT_LANGUAGE = 'ru';

/**
 * Available languages
 * Structure: { code: string, name: string, translations: object }
 *
 * To add a new language:
 * 1. Create a new file (e.g., fr.js) with translations
 * 2. Import it at the top: import { fr } from './fr.js';
 * 3. Add it to the languages object below
 */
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
    // Add more languages here:
    // fr: {
    //     code: 'fr',
    //     name: 'Français',
    //     flag: '🇫🇷',
    //     translations: fr,
    // },
};

class I18nManager {
    constructor() {
        this.currentLanguage = this.loadLanguage();
        this.listeners = [];
    }

    /**
     * Load language from localStorage or use default
     */
    loadLanguage() {
        const saved = localStorage.getItem(STORAGE_KEY);
        if (saved && languages[saved]) {
            return saved;
        }
        return DEFAULT_LANGUAGE;
    }

    /**
     * Save current language to localStorage
     */
    saveLanguage() {
        try {
            localStorage.setItem(STORAGE_KEY, this.currentLanguage);
        } catch (error) {
            console.warn('[i18n] Failed to save language preference:', error);
            // App continues to work without persistence
        }
    }

    /**
     * Get translation by key path (e.g., 'config.poolAddress')
     * @param {string} keyPath - Dot-separated path to translation
     * @param {object} params - Optional parameters for interpolation
     * @returns {string} Translated text
     */
    t(keyPath, params = {}) {
        // Validate keyPath input
        if (typeof keyPath !== 'string' || !keyPath) {
            console.error('[i18n] Invalid keyPath:', keyPath);
            return '';
        }

        const lang = languages[this.currentLanguage];
        if (!lang) {
            console.error(`[i18n] Language '${this.currentLanguage}' not found`);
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

        // Interpolate parameters if needed
        if (typeof value === 'string' && Object.keys(params).length > 0) {
            return this.interpolate(value, params);
        }

        return value;
    }

    /**
     * Interpolate parameters into string
     * Example: interpolate('Hello {name}', { name: 'World' }) => 'Hello World'
     *
     * SECURITY WARNING: Only use params from trusted sources (code, not user input).
     * While this method doesn't render HTML, never interpolate untrusted user input
     * as it could lead to unexpected behavior.
     */
    interpolate(text, params) {
        return text.replace(/\{(\w+)\}/g, (match, key) => {
            return params[key] !== undefined ? params[key] : match;
        });
    }

    /**
     * Switch to a different language
     * @param {string} languageCode - Language code (e.g., 'en', 'ru')
     */
    switchLanguage(languageCode) {
        if (!languages[languageCode]) {
            console.error(`Language '${languageCode}' not available`);
            return;
        }

        this.currentLanguage = languageCode;
        this.saveLanguage();
        this.notifyListeners();
    }

    /**
     * Get current language code
     */
    getCurrentLanguage() {
        return this.currentLanguage;
    }

    /**
     * Get list of available languages
     * @returns {Array} Array of {code, name, flag}
     */
    getAvailableLanguages() {
        return Object.values(languages).map(lang => ({
            code: lang.code,
            name: lang.name,
            flag: lang.flag,
        }));
    }

    /**
     * Register a listener to be notified when language changes
     * @param {Function} callback - Function to call on language change
     */
    onLanguageChange(callback) {
        this.listeners.push(callback);
    }

    /**
     * Remove a language change listener
     * @param {Function} callback - Function to remove
     */
    offLanguageChange(callback) {
        this.listeners = this.listeners.filter(cb => cb !== callback);
    }

    /**
     * Notify all listeners about language change
     */
    notifyListeners() {
        this.listeners.forEach(callback => {
            try {
                callback(this.currentLanguage);
            } catch (error) {
                console.error('Error in language change listener:', error);
            }
        });
    }

    /**
     * Update all elements with data-i18n attribute
     * Usage in HTML: <span data-i18n="config.poolAddress"></span>
     * For attributes: <input data-i18n-placeholder="config.poolAddressPlaceholder">
     *
     * SECURITY: Uses textContent (not innerHTML) to prevent XSS attacks.
     * Never change to innerHTML as it would allow script injection.
     */
    updateDOM() {
        // Update text content
        // SECURITY: Use textContent, NOT innerHTML, to prevent XSS attacks
        document.querySelectorAll('[data-i18n]').forEach(element => {
            const key = element.getAttribute('data-i18n');
            element.textContent = this.t(key);
        });

        // Update placeholders
        document.querySelectorAll('[data-i18n-placeholder]').forEach(element => {
            const key = element.getAttribute('data-i18n-placeholder');
            element.placeholder = this.t(key);
        });

        // Update aria-label
        document.querySelectorAll('[data-i18n-aria]').forEach(element => {
            const key = element.getAttribute('data-i18n-aria');
            element.setAttribute('aria-label', this.t(key));
        });

        // Update title
        document.querySelectorAll('[data-i18n-title]').forEach(element => {
            const key = element.getAttribute('data-i18n-title');
            element.title = this.t(key);
        });

        // Update value for option elements
        document.querySelectorAll('[data-i18n-value]').forEach(element => {
            const key = element.getAttribute('data-i18n-value');
            element.textContent = this.t(key);
        });
    }
}

// Create and export singleton instance
const i18n = new I18nManager();

// Auto-update DOM when language changes
i18n.onLanguageChange(() => {
    i18n.updateDOM();
});

export default i18n;
