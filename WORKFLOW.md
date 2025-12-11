# MaxMini Development Workflow

## Обзор

Этот документ описывает полный цикл разработки для проекта MaxMini - от планирования до коммита.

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
- **Verify through reactivity** - проверять реактивность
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
│    - Runs: pytest, mypy, ruff                               │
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
- PRD (docs/PRD-MaxMini-2025-01-26_1.md)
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
3. Использовать type hints (mypy-совместимые)
4. Добавлять docstrings для публичных API
5. **ВАЖНО:** Отмечать каждую задачу как completed сразу после завершения

### ⚠️ КРИТИЧЕСКИ ВАЖНО: НЕ пишите тесты напрямую!

**Главный агент НЕ ДОЛЖЕН создавать тестовые файлы:**
- ❌ НЕ создавать файлы типа `test_*.py`, `*_test.py`
- ❌ НЕ создавать manual test scripts (`test_db_manual.py`, `validate_*.py`)
- ❌ НЕ создавать тесты в `backend/`, `frontend/` или любых других местах
- ✅ Вместо этого: завершить implementation и передать задачу test-builder агенту

**Единственное исключение:**
- Если нужен быстрый validation script для инфраструктуры (DB schema check, Docker connectivity)
- Такие скрипты должны иметь четкое имя вида `validate_*.py` (не `test_*.py`)
- И **всегда** должны быть заменены pytest тестами на этапе 3 (test-builder)

**Правильный workflow:**
1. Implementation: написать код (без тестов)
2. Передать test-builder: "Create tests for [module]"
3. Test-builder создаст `tests/unit/` + `tests/integration/` + обновит `TESTING-GUIDE.md`

### Качественные критерии
- Полное соответствие PRD acceptance criteria
- Type hints для всех функций/методов
- Async/await где применимо
- Docstrings в Google/NumPy стиле
- Никаких hardcoded credentials

### Выходные данные
- Рабочий код в `backend/app/` или `frontend/src/`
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
2. **Создаст** unit tests (tests/unit/) с мокированием зависимостей
3. **Создаст** integration tests (tests/integration/) для полных флоу
4. **Обновит** `docs/TESTING-GUIDE.md` с coverage results
5. **Предложит** команду для запуска: `cd backend && pytest tests/ --cov=app`

### Критерии качества

- Unit tests: 80%+ coverage
- Integration tests: 100% critical paths
- Все PRD acceptance criteria покрыты тестами

### После завершения агента

1. Просмотреть сгенерированные тесты
2. Запустить локально: `cd backend && pytest tests/`
3. Проверить coverage report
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
4. **Добавит** architecture docs если паттерн сложный (Lazy Cache, Three-Headed Dragon)
5. **Использует** Context7 MCP для проверки актуальности документации третьих библиотек

### LLM-оптимизация

- **Navigation-first**: API-INDEX.md как entry point
- **Code examples**: Практические примеры для каждой функции
- **Cross-references**: Ссылки на related modules
- **PRD traceability**: Привязка к requirements

### После завершения агента

1. Проверить точность документации
2. Протестировать code examples (они должны работать)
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
VKMAX_DOCUMENTATION_SUMMARY.md  # ❌ Не в корне!
docs/modules/XX-SUMMARY.txt     # ❌ Не нужен!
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
   - **Quality**: mypy, ruff, black checks
   - **Security**: Encryption, JWT, SQL injection, rate limiting
   - **Testing**: Coverage, test quality (запросит `pytest tests/`)
   - **Architecture**: Three-Headed Dragon, Lazy Cache, async patterns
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
- mypy/ruff/black clean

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

#### Infrastructure (DB, Docker)
```bash
docker compose up -d db
docker compose exec db psql -U maxmini -d maxmini -c "\dt"
```

#### API Endpoints
```bash
curl -X POST http://localhost:8000/api/auth/login \
  -H "Content-Type: application/json" \
  -d '{"initData": "..."}'
```

#### Business Logic
- Повторный code-reviewer с фокусом на integration
- Или manual testing инструкции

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
   ```

## MCP Servers

### Context7 MCP (Подключен)

**Назначение:** Доступ к актуальной, version-specific документации библиотек

**Автоматическое использование:**
- Always use Context7 when you need code generation, setup/configuration steps, or library/API documentation
- Automatically resolve library ID and get docs without user explicitly asking
- This ensures up-to-date information for FastAPI, SQLAlchemy, Aiogram, Vue 3, Pinia, Vite

**Примеры автоматического применения:**
- При написании FastAPI кода → Context7 проверяет актуальный синтаксис
- При работе с SQLAlchemy async → Context7 получает latest best practices
- При интеграции Aiogram → Context7 проверяет актуальные API методы

### Дополнительные MCP (опционально)

#### postgres-mcp-server (MEDIUM priority)
- **Назначение:** Read-only PostgreSQL inspection
- **Use case:** Verify migrations, debug schema
- **Install:** `pip install postgres-mcp-server`

#### GitHub MCP (LOW priority, Phase 2+)
- **Назначение:** Issues, PRs, CI/CD automation
- **Use case:** Workflow automation

## Quality Gates

Перед коммитом должны быть выполнены:

- [x] Тесты проходят
- [x] Type checking passes (mypy)
- [x] Linting passes (ruff, black)
- [x] Security review complete
- [x] Coverage targets met
- [x] Manual validation done
- [x] Documentation updated

## Iteration Plan (Phase 1 - MVP)

### Iteration 1: Database Foundation (~3-4 часа)
- Config + Encryption + DB Setup
- Все 5 моделей
- Alembic миграция
- Валидация: schema в PostgreSQL

### Iteration 2: FastAPI Core + Auth (~3-4 часа)
- FastAPI app
- JWT + Telegram initData
- Auth endpoints (3 шт)
- Валидация: curl тесты

### Iteration 3: MAX Integration (~3-4 часа)
- vkmax wrapper
- MaxClient Manager (3 режима)
- Валидация: реальная auth в MAX

### Iteration 4: Chats API (~4-5 часов)
- GET /api/chats
- GET /api/chats/{id}/messages (Lazy Cache)
- WebSocket
- Валидация: API тесты

## Troubleshooting

### Проблема: Тесты не проходят
```bash
cd backend
pytest tests/ -v  # Verbose для деталей
pytest tests/ --lf  # Last failed
```

### Проблема: mypy errors
```bash
mypy app/ --show-error-codes
# Добавить type hints или type: ignore с комментарием
```

### Проблема: Docker не стартует
```bash
docker compose logs backend
docker compose logs db
```

### Проблема: Migration conflicts
```bash
alembic downgrade -1
alembic upgrade head
```

## References

- [PRD](docs/PRD-MaxMini-2025-01-26_1.md) - Product requirements
- [CLAUDE.md](CLAUDE.md) - Project guidance
- [optimization-principles.md](docs/optimization-principles.md) - Code quality standards
- [TESTING-GUIDE.md](docs/TESTING-GUIDE.md) - Test results
- [API-INDEX.md](docs/API-INDEX.md) - Documentation entry point
