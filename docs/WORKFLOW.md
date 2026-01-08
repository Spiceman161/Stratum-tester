# StratumTester Development Workflow

## Обзор

Этот документ описывает полный цикл разработки для проекта StratumTester - от планирования до коммита.

## Философия разработки

### Горизонтальные слои vs Вертикальные срезы

**Выбран подход: Горизонтальные слои**

**Обоснование:**
- PRD содержит полную спецификацию архитектуры
- LLM эффективнее работает с завершенными задачами
- Меньше технического долга
- Проще code review (проверка полноты относительно PRD)
- Максимальное использование контекста

### Принципы из optimization-principles.md

- **Leverage existing patterns** - использовать существующий код
- **Extend before creating** - расширять, а не создавать новое
- **Verify through testing** - проверять через тесты
- **Eliminate duplication** - устранять дублирование
- **Reduce complexity** - уменьшать сложность

## Полный цикл разработки итерации

```
┌─────────────────────────────────────────────────────────────┐
│ 1. PLANNING PHASE                                           │
│    - Выбрать связанные шаги (горизонтальный слой)          │
│    - Создать TodoWrite с задачами                           │
│    - Учесть optimization-principles.md                      │
└────────────────────┬────────────────────────────────────────┘
                     ↓
┌─────────────────────────────────────────────────────────────┐
│ 2. IMPLEMENTATION                                           │
│    - Написать код согласно PRD                              │
│    - Следовать TodoWrite checklist                          │
│    - Отмечать completed после каждого шага                  │
└────────────────────┬────────────────────────────────────────┘
                     ↓
┌─────────────────────────────────────────────────────────────┐
│ 3. TEST GENERATION (test-builder agent)                    │
│    - Input: PRD + новый код                                 │
│    - Output: unit + integration tests                       │
│    - Update: docs/TESTING-GUIDE.md                          │
└────────────────────┬────────────────────────────────────────┘
                     ↓
┌─────────────────────────────────────────────────────────────┐
│ 4. DOCUMENTATION (doc-writer agent)                        │
│    - Input: код + PRD + существующая документация           │
│    - Output: модульная LLM-оптимизированная документация    │
│    - Update: docs/modules/* + docs/API-INDEX.md             │
└────────────────────┬────────────────────────────────────────┘
                     ↓
┌─────────────────────────────────────────────────────────────┐
│ 5. CODE REVIEW (code-reviewer agent)                       │
│    - Input: PRD + TESTING-GUIDE.md + код + документация     │
│    - Checks: функциональность, типизация, security          │
│    - Runs: cargo test, cargo clippy                         │
│    - Output: Structured Report (Critical/Warning/OK)        │
└────────────────────┬────────────────────────────────────────┘
                     ↓
              ┌──────┴──────┐
              │  Критические │
              │   проблемы?  │
              └──────┬───────┘
                     │
        ┌────────────┼────────────┐
        ↓ YES                     ↓ NO/WARNINGS
┌───────────────┐         ┌──────────────────┐
│ 6a. FIX CYCLE │         │ 6b. USER DECIDES │
│ - Исправить   │         │ - Принять риск?  │
│ - Повторить   │         │ - Или исправить? │
│   шаг 5       │         └────────┬─────────┘
└───────┬───────┘                  │
        └─────────────┬────────────┘
                      ↓
        ┌─────────────────────────┐
        │ 7. FIXES REPORT         │
        │ - Что исправлено        │
        │ - Validation commands   │
        └──────────┬──────────────┘
                   ↓
        ┌─────────────────────────┐
        │ 8. VALIDATION           │
        │ - Manual testing ИЛИ    │
        │ - Final re-review       │
        └──────────┬──────────────┘
                   ↓
        ┌─────────────────────────┐
        │ 9. COMMIT               │
        │ - Suggested message     │
        │ - User commits manually │
        └─────────────────────────┘
```

## Этап 1: Planning Phase

### Входные данные
- PRD (docs/PRD.md)
- Текущее состояние кодовой базы
- optimization-principles.md

### Действия
1. Определить горизонтальный слой для реализации
2. Разбить на конкретные задачи
3. Создать TodoWrite с:
   - content: что делать (императивная форма)
   - activeForm: что делается (continuous form)
   - status: pending/in_progress/completed

### Выходные данные
- Todo list с четкими задачами
- Понимание зависимостей

## Этап 2: Implementation

### Входные данные
- Todo list
- PRD разделы для текущей итерации
- Существующий код

### Действия
1. Писать код согласно PRD спецификации
2. Следовать optimization-principles.md
3. Использовать Rust type system (Result<T, E>, Option<T>)
4. Добавлять doc comments (///) для публичных API
5. **ВАЖНО:** Отмечать каждую задачу как completed сразу после завершения

### ⚠️ КРИТИЧЕСКИ ВАЖНО: НЕ пишите тесты напрямую!

**Главный агент НЕ ДОЛЖЕН создавать тестовые файлы:**
- ❌ НЕ создавать тесты в `src-tauri/src/*/tests.rs` напрямую
- ❌ НЕ создавать integration tests в `tests/` напрямую
- ❌ НЕ создавать manual test scripts
- ✅ Вместо этого: завершить implementation и передать задачу test-builder агенту

**Единственное исключение:**
- Если нужен быстрый validation script для проверки сборки
- Такие скрипты должны быть документированы
- И **всегда** должны быть заменены cargo tests на этапе 3 (test-builder)

**Правильный workflow:**
1. Implementation: написать код (без тестов)
2. Передать test-builder: "Create tests for [module]"
3. Test-builder создаст unit + integration tests + обновит TESTING-GUIDE.md

### Качественные критерии
- Полное соответствие PRD acceptance criteria
- Rust type system для всех функций/методов
- Async/await где применимо (Tokio runtime)
- Doc comments (///) в Rustdoc формате
- Никаких hardcoded credentials
- Proper error handling (Result, не unwrap в production)

### Выходные данные
- Рабочий код в `src-tauri/src/`
- Завершенный todo list

## Этап 3: Test Generation (test-builder agent)

**Детальный системный промпт:** `.claude/agents/test-builder.md`

### Как использовать

После завершения implementation, запустите агент:

```
Use the test-builder agent to create tests for [module name].
Code files: [list files]
PRD section: [relevant section number]
```

### Что агент сделает

1. **Прочитает** PRD секцию для понимания acceptance criteria
2. **Создаст** unit tests (в модулях или tests/) с мокированием зависимостей
3. **Создаст** integration tests (tests/) для полных флоу
4. **Обновит** `docs/TESTING-GUIDE.md` с coverage results
5. **Предложит** команду для запуска: `cd src-tauri && cargo test`

### Критерии качества

- Unit tests: 70%+ coverage
- Integration tests: 90%+ critical paths
- Все PRD acceptance criteria покрыты тестами

### После завершения агента

1. Просмотреть сгенерированные тесты
2. Запустить локально: `cd src-tauri && cargo test`
3. Проверить coverage report (tarpaulin)
4. Зафиксировать тесты вместе с кодом

## Этап 4: Documentation (doc-writer agent)

**Детальный системный промпт:** `.claude/agents/doc-writer.md`

### Как использовать

После test generation, запустите агент:

```
Use the doc-writer agent to document [module name].
Code files: [list files]
PRD sections: [relevant sections]
```

### Что агент сделает

1. **Прочитает** `docs/API-INDEX.md` для определения следующего module number
2. **Создаст** документацию в `docs/modules/XX-name.md` (one file = one concept)
3. **Обновит** `docs/API-INDEX.md` с навигационными ссылками
4. **Добавит** architecture docs если паттерн сложный

### LLM-оптимизация

- **Navigation-first**: API-INDEX.md как entry point
- **Code examples**: Практические примеры для каждой функции
- **Cross-references**: Ссылки на related modules
- **PRD traceability**: Привязка к requirements

### После завершения агента

1. Проверить точность документации
2. Протестировать code examples (они должны компилироваться)
3. Убедиться в правильной нумерации модулей
4. **Проверить отсутствие артефактов:**
   - ❌ Никаких summary файлов в корне проекта
   - ❌ Никаких .txt summary файлов в docs/modules/
   - ✅ Только .md файлы в правильных директориях
5. Зафиксировать документацию вместе с кодом

### Quality Checks

**Файловая структура:**
```bash
# Правильно:
docs/modules/XX-module-name.md
docs/API-INDEX.md (updated)

# Неправильно:
StratumTester_DOCUMENTATION_SUMMARY.md  # ❌ Не в корне!
docs/modules/XX-SUMMARY.txt           # ❌ Не нужен!
```

**Инструменты агента:**
- ✅ Использовал Write tool для создания файлов
- ✅ Использовал Edit tool для обновления API-INDEX.md
- ❌ НЕ использовал Bash cat с heredoc

## Этап 5: Code Review (code-reviewer agent)

**Детальный системный промпт:** `.claude/agents/code-reviewer.md`

### Как использовать

После documentation, запустите агент:

```
Use the code-reviewer agent to review iteration [N].
Code files: [list files]
Tests: [test files]
Documentation: [doc files]
```

### Что агент сделает

1. **Прочитает контекст** в строгом порядке: PRD → TESTING-GUIDE → modules → код → optimization-principles
2. **Выполнит 5-dimensional review**:
   - **Functionality**: PRD compliance, acceptance criteria
   - **Quality**: cargo clippy, rustfmt checks
   - **Security**: Credential handling, network safety, input validation
   - **Testing**: Coverage, test quality (запросит `cargo test`)
   - **Architecture**: Tauri patterns, async patterns, module organization
3. **Создаст structured report** с Critical/Warning/Recommendation секциями
4. **Даст вердикт**: APPROVED / APPROVED WITH WARNINGS / BLOCKED

### Review outputs

Агент предоставит детальный отчет:
- 🔴 **Critical Issues** (MUST FIX) - блокируют merge
- ⚠️ **Warnings** (SHOULD FIX) - на ваше усмотрение
- ℹ️ **Recommendations** (OPTIONAL) - future improvements
- Таблица functionality compliance
- Результаты тестов и coverage
- Security checklist
- Architecture assessment

### После завершения агента

**Если Critical Issues:**
- Перейти к Этапу 6a (Fix Cycle)

**Если только Warnings:**
- Перейти к Этапу 6b (User Decides)

**Если APPROVED:**
- Перейти к Этапу 8 (Validation)

## Этап 6a: Fix Cycle (при критических проблемах)

### Действия
1. Прочитать критические issues из review report
2. Исправить каждую проблему
3. Обновить тесты если нужно
4. Повторить этап 5 (code review)

### Критерии завершения
- Все критические issues resolved
- Все тесты проходят
- cargo clippy/rustfmt clean

## Этап 6b: User Decides (warnings)

### Действия
Пользователь принимает решение для каждого warning:

- **Accept risk**: Документировать решение, продолжить
- **Fix**: Перейти в fix cycle

### Критерии
- Warnings не блокируют merge
- Но должны быть осознанно приняты

## Этап 7: Fixes Report

### Формат

```markdown
## Fixes Report: Iteration N

### Critical Issues Fixed
1. [Issue] Description
   - File: path:line
   - Fix: What was done
   - Validation: How to verify

### Warnings Addressed
2. [Warning] Description
   - Status: Fixed / Accepted risk

### Not Fixed (Accepted Risk)
- [Recommendation] Why deferred

### Validation Instructions
[Specific commands to test fixes]
```

## Этап 8: Validation

### Типы валидации

#### Build & Run
```bash
cd src-tauri
cargo build --release
cargo run
```

#### Tests
```bash
cargo test
cargo test --release
```

#### Manual Testing
- Запустить приложение
- Подключиться к реальному пулу
- Проверить metrics в реальном времени
- Сгенерировать отчет
- Экспортировать в PDF/PNG/HTML

### Критерии прохождения
- Manual tests pass ИЛИ
- Re-review approved

## Этап 9: Commit

### Формат сообщения

```
[Iteration N] Brief description

Details:
- Added: what was added
- Updated: what was changed
- Fixed: what bugs fixed

Compliance:
- PRD sections: X.Y, Z.W
- Tests: XX unit, YY integration
- Coverage: ZZ%

Co-Authored-By: Claude <noreply@anthropic.com>
```

### Действия
1. Claude предлагает commit message
2. Пользователь делает commit вручную:
   ```bash
   git add .
   git commit -m "..."
   git push
   ```

## Quality Gates

Перед коммитом должны быть выполнены:

- [x] Тесты проходят (cargo test)
- [x] Clippy passes (cargo clippy)
- [x] Formatting passes (cargo fmt)
- [x] Security review complete
- [x] Coverage targets met
- [x] Manual validation done
- [x] Documentation updated

## Iteration Plan (Phase 1 - MVP)

### Iteration 1: Project Setup & Core Structures (~2-3 часа)
- Tauri project initialization
- Basic UI structure (HTML/CSS/JS)
- Rust data models (ConnectionConfig, TestSession, etc.)
- Валидация: проект компилируется и запускается

### Iteration 2: Stratum V1 Client (~3-4 часа)
- TCP connection to pool
- JSON-RPC implementation (subscribe, authorize)
- Receive mining.notify
- Валидация: успешное подключение к реальному пулу

### Iteration 3: Metrics Collection (~3-4 часа)
- ICMP ping implementation
- Stratum latency measurement
- Metrics aggregation (min/avg/max/jitter)
- Валидация: точные измерения latency

### Iteration 4: Real-time Dashboard (~4-5 часов)
- Frontend display of metrics
- Live graph (Chart.js)
- Connection status indicators
- Валидация: UI обновляется в реальном времени

### Iteration 5: Disconnection Classification (~3-4 часа)
- Classification logic
- Network Error vs Pool Idle vs Pool Requested
- Auto-reconnect
- Валидация: корректная классификация

### Iteration 6: Report Generation (~4-5 часов)
- Report structure
- Color-coded ratings
- Export to PDF/PNG/HTML
- Валидация: красивые отчеты экспортируются

### Iteration 7: Stratum V2 Support (~4-5 часов)
- Binary protocol implementation
- Noise Protocol encryption
- V2 testing
- Валидация: работа с V2 пулами

## Troubleshooting

### Проблема: Тесты не проходят
```bash
cd src-tauri
cargo test -- --nocapture  # Verbose для деталей
cargo test --test specific_test  # Specific test
```

### Проблема: Clippy errors
```bash
cargo clippy -- -D warnings
# Исправить все warnings или добавить #[allow(clippy::...)] с комментарием
```

### Проблема: Проект не компилируется
```bash
cargo clean
cargo build
cargo check
```

### Проблема: Tauri не стартует
```bash
cd src-tauri
cargo tauri dev  # Development mode
# Проверить логи в консоли
```

## References

- [PRD](PRD.md) - Product requirements
- [CLAUDE.md](../CLAUDE.md) - Project guidance
- [optimization-principles.md](optimization-principles.md) - Code quality standards
- [TESTING-GUIDE.md](TESTING-GUIDE.md) - Test results
- [API-INDEX.md](API-INDEX.md) - Documentation entry point
