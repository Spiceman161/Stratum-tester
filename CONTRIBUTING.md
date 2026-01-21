# Contributing to StratumTester

First off, thank you for considering contributing to StratumTester! It's people like you that make StratumTester a great tool for the mining community.

[🇬🇧 English](#english) | [🇷🇺 Русский](#russian)

---

## English

### Code of Conduct

By participating in this project, you are expected to uphold our commitment to providing a welcoming and inspiring community for all. Please be respectful and constructive in all interactions.

### How Can I Contribute?

#### Reporting Bugs

Before creating bug reports, please check the [existing issues](https://github.com/Spiceman161/Stratum-tester/issues) to avoid duplicates.

When creating a bug report, please include:

- **Clear title and description**
- **Steps to reproduce** the behavior
- **Expected behavior** vs **actual behavior**
- **Screenshots** if applicable
- **System information**:
  - OS version (Windows 10/11, Linux distro, macOS version)
  - StratumTester version
  - Rust version (if building from source)
- **Log files** (if available)

#### Suggesting Enhancements

Enhancement suggestions are tracked as GitHub issues. When creating an enhancement suggestion:

- **Use a clear and descriptive title**
- **Provide a detailed description** of the suggested enhancement
- **Explain why this enhancement would be useful** to most users
- **List any alternative solutions** you've considered

#### Pull Requests

1. **Fork the repository** and create your branch from `main`
2. **Follow the project structure** described in [CLAUDE.md](CLAUDE.md)
3. **Add tests** for new functionality
4. **Ensure tests pass**: `cargo test`
5. **Run linter**: `cargo clippy`
6. **Format code**: `cargo fmt`
7. **Update documentation** if needed
8. **Write clear commit messages**
9. **Reference issues** in PR description

### Development Setup

See the detailed setup instructions in [README.md](README.md) for:
- Windows setup
- Linux setup
- macOS setup

For contributors, also read:
- [CLAUDE.md](CLAUDE.md) - Project guide and architecture
- [docs/PRD.md](docs/PRD.md) - Product requirements
- [docs/WORKFLOW.md](docs/WORKFLOW.md) - Development workflow

### Coding Standards

**Rust Code:**
- Follow [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/)
- Use `cargo fmt` for formatting
- Use `cargo clippy` for linting
- Add doc comments (`///`) for public APIs
- Use `Result<T, E>` for fallible operations
- Never use `unwrap()` in production code

**JavaScript Code:**
- Use modern ES6+ syntax
- Keep functions small and focused
- Add JSDoc comments for complex functions
- Follow existing code style

**Commit Messages:**
- Use present tense ("Add feature" not "Added feature")
- Use imperative mood ("Move cursor to..." not "Moves cursor to...")
- Limit first line to 72 characters
- Reference issues and PRs liberally

**Example:**
```
Add TCP ping fallback for Linux systems

Implements automatic TCP-based ping when ICMP is unavailable.
This allows running without sudo on Linux systems.

Fixes #123
```

### Testing

- Write unit tests for new functionality
- Write integration tests for complex features
- Ensure 70%+ code coverage for new code
- Test on multiple platforms if possible

### Documentation

- Update README.md if adding user-facing features
- Add module documentation in `docs/modules/`
- Update [docs/API-INDEX.md](docs/API-INDEX.md) for new modules
- Keep [CHANGELOG.md](CHANGELOG.md) up to date

### Review Process

1. Maintainers will review your PR
2. Address any feedback or requested changes
3. Once approved, a maintainer will merge your PR
4. Your contribution will be acknowledged in release notes

---

## Russian

### Кодекс поведения

Участвуя в этом проекте, вы обязуетесь поддерживать дружелюбное и вдохновляющее сообщество. Пожалуйста, будьте уважительны и конструктивны во всех взаимодействиях.

### Как я могу внести вклад?

#### Сообщение об ошибках

Перед созданием отчета об ошибке проверьте [существующие issues](https://github.com/Spiceman161/Stratum-tester/issues), чтобы избежать дублирования.

При создании отчета об ошибке, пожалуйста, включите:

- **Четкий заголовок и описание**
- **Шаги для воспроизведения** поведения
- **Ожидаемое поведение** vs **фактическое поведение**
- **Скриншоты**, если применимо
- **Информация о системе**:
  - Версия ОС (Windows 10/11, дистрибутив Linux, версия macOS)
  - Версия StratumTester
  - Версия Rust (если собираете из исходников)
- **Лог-файлы** (если доступны)

#### Предложение улучшений

Предложения по улучшению отслеживаются как GitHub issues. При создании предложения:

- **Используйте четкий и описательный заголовок**
- **Предоставьте детальное описание** предлагаемого улучшения
- **Объясните, почему это улучшение будет полезно** большинству пользователей
- **Перечислите альтернативные решения**, которые вы рассматривали

#### Pull Requests

1. **Сделайте fork репозитория** и создайте ветку от `main`
2. **Следуйте структуре проекта**, описанной в [CLAUDE.md](CLAUDE.md)
3. **Добавьте тесты** для новой функциональности
4. **Убедитесь, что тесты проходят**: `cargo test`
5. **Запустите линтер**: `cargo clippy`
6. **Отформатируйте код**: `cargo fmt`
7. **Обновите документацию** при необходимости
8. **Пишите четкие commit messages**
9. **Ссылайтесь на issues** в описании PR

### Настройка окружения разработки

См. детальные инструкции по настройке в [README.md](README.md) для:
- Настройка Windows
- Настройка Linux
- Настройка macOS

Для контрибьюторов также прочитайте:
- [CLAUDE.md](CLAUDE.md) - Руководство по проекту и архитектура
- [docs/PRD.md](docs/PRD.md) - Требования к продукту
- [docs/WORKFLOW.md](docs/WORKFLOW.md) - Процесс разработки

### Стандарты кодирования

**Rust код:**
- Следуйте [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/)
- Используйте `cargo fmt` для форматирования
- Используйте `cargo clippy` для линтинга
- Добавляйте doc комментарии (`///`) для публичных API
- Используйте `Result<T, E>` для fallible операций
- Никогда не используйте `unwrap()` в production коде

**JavaScript код:**
- Используйте современный синтаксис ES6+
- Держите функции маленькими и фокусированными
- Добавляйте JSDoc комментарии для сложных функций
- Следуйте существующему стилю кода

**Commit messages:**
- Используйте настоящее время ("Add feature" не "Added feature")
- Используйте повелительное наклонение
- Ограничьте первую строку 72 символами
- Щедро ссылайтесь на issues и PRs

**Пример:**
```
Add TCP ping fallback for Linux systems

Implements automatic TCP-based ping when ICMP is unavailable.
This allows running without sudo on Linux systems.

Fixes #123
```

### Тестирование

- Пишите unit тесты для новой функциональности
- Пишите integration тесты для сложных функций
- Обеспечьте 70%+ покрытие кода для нового кода
- Тестируйте на нескольких платформах, если возможно

### Документация

- Обновляйте README.md при добавлении пользовательских функций
- Добавляйте документацию модулей в `docs/modules/`
- Обновляйте [docs/API-INDEX.md](docs/API-INDEX.md) для новых модулей
- Поддерживайте [CHANGELOG.md](CHANGELOG.md) актуальным

### Процесс ревью

1. Мейнтейнеры проверят ваш PR
2. Исправьте любые замечания или запрошенные изменения
3. После одобрения мейнтейнер сольет ваш PR
4. Ваш вклад будет отмечен в release notes

---

## Questions?

Feel free to open an issue with the `question` label or reach out to the maintainers.

Thank you for contributing! 🎉
