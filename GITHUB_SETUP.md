# GitHub Repository Setup Instructions

This document contains step-by-step instructions for setting up the StratumTester repository on GitHub after pushing the cleaned-up code.

[🇬🇧 English](#english) | [🇷🇺 Русский](#russian)

---

## English

### Prerequisites
- Repository already created on GitHub: `github.com/Spiceman161/Stratum-tester`
- Local repository cleaned and ready to push
- GitHub account with repository access

### Step 1: Push the Repository

```bash
# Make sure you're on the main branch
git checkout main

# Add all new and modified files
git add .

# Commit the cleanup changes
git commit -m "chore: Repository cleanup and documentation improvements

- Remove temporary development files (logs, reports, diagnostic scripts)
- Update .gitignore to prevent temporary files in future
- Add English README (README_EN.md)
- Create CONTRIBUTING.md and SECURITY.md
- Add GitHub issue and PR templates
- Improve documentation structure
- Add .claude/ directory with AI agent instructions"

# Push to GitHub
git push origin main
```

### Step 2: Repository Settings

Navigate to: `https://github.com/Spiceman161/Stratum-tester/settings`

#### General Settings

1. **Description**: Add repository description
   ```
   Desktop diagnostic tool for testing mining pool connection quality without GPU load. Emulates Stratum V1/V2 clients with intelligent disconnection classification.
   ```

2. **Topics** (Tags): Add relevant topics
   - `mining`
   - `stratum`
   - `pool-testing`
   - `bitcoin`
   - `tauri`
   - `rust`
   - `diagnostics`
   - `cryptocurrency`
   - `stratum-v2`
   - `mining-pool`

3. **Website**: (if you have one)
   - Leave empty or add project website

4. **Features**: Enable the following
   - [x] Issues
   - [x] Discussions (optional, for community)
   - [ ] Projects (unless you plan to use)
   - [x] Wiki (optional)
   - [x] Preserve this repository (for long-term archival)

5. **Pull Requests**: Configure
   - [x] Allow merge commits
   - [x] Allow squash merging
   - [x] Allow rebase merging
   - [x] Always suggest updating pull request branches
   - [x] Allow auto-merge
   - [x] Automatically delete head branches

#### Branches

Navigate to: `Settings → Branches`

1. **Default branch**: Ensure `main` is set as default

2. **Branch protection rules** for `main`:
   - Click "Add branch protection rule"
   - Branch name pattern: `main`
   - Enable the following:
     - [x] Require a pull request before merging
       - [x] Require approvals: 1
     - [x] Require status checks to pass before merging
       - Add status checks: (after first workflow run)
         - `quality-checks`
         - `unit-tests`
         - `security-audit`
     - [x] Require conversation resolution before merging
     - [x] Do not allow bypassing the above settings

### Step 3: GitHub Actions Configuration

Navigate to: `Settings → Actions → General`

1. **Actions permissions**:
   - Select: "Allow all actions and reusable workflows"

2. **Workflow permissions**:
   - Select: "Read and write permissions"
   - [x] Allow GitHub Actions to create and approve pull requests

3. **Artifact and log retention**: 90 days (default is fine)

### Step 4: Enable GitHub Actions Workflows

Navigate to: `Actions` tab

1. You should see three workflows:
   - "Build and Security Check" (build.yml)
   - "Release" (release.yml)
   - "Tests and Quality Checks" (test.yml)

2. **Run a test build** (optional but recommended):
   - Click "Build and Security Check"
   - Click "Run workflow"
   - Select platform: "all"
   - Click "Run workflow" button

### Step 5: Configure GitHub Releases

Navigate to: `Releases` → `Create a new release`

1. **Create first release** (when ready):
   - Tag: `v1.0.0`
   - Title: `StratumTester v1.0.0`
   - Description: Use template from `release.yml` workflow or write custom
   - Select: "Set as the latest release"
   - Click "Publish release"

2. **Automated releases**:
   - Future releases will be automated via GitHub Actions
   - Just push a new tag: `git tag v1.1.0 && git push origin v1.1.0`
   - Release workflow will automatically build and upload binaries

### Step 6: Repository Social Preview

Navigate to: `Settings → General` → scroll to "Social preview"

1. Click "Edit"
2. Upload repository image (use `public/ST_logo.png` or create custom)
3. This image appears when sharing repository link

### Step 7: Configure Security

Navigate to: `Settings → Security → Code security and analysis`

1. **Dependency graph**: Enabled by default ✓
2. **Dependabot alerts**:
   - Click "Enable" if not already enabled
3. **Dependabot security updates**:
   - Click "Enable"
4. **Dependabot version updates**:
   - Click "Enable"
5. **Code scanning**:
   - Optional: Set up CodeQL for automatic security scanning

Navigate to: `Settings → Security → Security advisories`

1. Click "Enable private vulnerability reporting"
2. This allows security researchers to report issues privately

### Step 8: About Section (Repository Homepage)

On the main repository page:

1. Click the gear icon (⚙️) next to "About"
2. Fill in:
   - **Description**: (same as Step 2.1)
   - **Website**: (if applicable)
   - **Topics**: (already added in Step 2.2)
3. Check:
   - [x] Releases
   - [x] Packages (if you publish to GitHub Packages)
   - [ ] Deployments (not applicable)
4. Click "Save changes"

### Step 9: Create Labels for Issues

Navigate to: `Issues → Labels`

Add custom labels for better organization:

| Label | Color | Description |
|-------|-------|-------------|
| `platform: windows` | `#0075CA` | Windows-specific issues |
| `platform: linux` | `#FFA500` | Linux-specific issues |
| `platform: macos` | `#808080` | macOS-specific issues |
| `stratum-v1` | `#D4C5F9` | Related to Stratum V1 protocol |
| `stratum-v2` | `#C5DEF5` | Related to Stratum V2 protocol |
| `performance` | `#FBCA04` | Performance improvements |
| `icmp` | `#BFD4F2` | ICMP ping related |
| `documentation` | `#0E8A16` | Documentation improvements |
| `good first issue` | `#7057FF` | Good for newcomers |
| `help wanted` | `#008672` | Extra attention needed |

### Step 10: Create Discussions (Optional)

Navigate to: `Settings → Features` → Enable "Discussions"

Then navigate to: `Discussions` → `Set up Discussions`

Create categories:
- **Announcements**: For release notes and updates
- **General**: General discussion about the project
- **Ideas**: Feature requests and ideas
- **Q&A**: Questions and answers
- **Show and tell**: Share your test results and experiences

### Step 11: README Badges ✅

Badges are already added to README.md and README_EN.md:

- ✅ License badge
- ✅ GitHub Release badge
- ✅ Build Status badge
- ✅ Tests badge
- ✅ Tauri version badge
- ✅ Rust version badge
- ✅ Platform support badge

Badges will automatically update after the first GitHub Actions workflow run.

### Step 12: GitHub Pages (Optional - for Documentation)

If you want to host documentation on GitHub Pages:

1. Navigate to: `Settings → Pages`
2. Source: Deploy from a branch
3. Branch: `main` / `/docs` folder
4. Click "Save"
5. Your documentation will be available at: `https://spiceman161.github.io/Stratum-tester/`

---

## Russian

### Предварительные требования
- Репозиторий уже создан на GitHub: `github.com/Spiceman161/Stratum-tester`
- Локальный репозиторий очищен и готов к push
- Аккаунт GitHub с доступом к репозиторию

### Шаг 1: Отправка репозитория

```bash
# Убедитесь что вы на ветке main
git checkout main

# Добавьте все новые и измененные файлы
git add .

# Сделайте коммит изменений по очистке
git commit -m "chore: Repository cleanup and documentation improvements

- Remove temporary development files (logs, reports, diagnostic scripts)
- Update .gitignore to prevent temporary files in future
- Add English README (README_EN.md)
- Create CONTRIBUTING.md and SECURITY.md
- Add GitHub issue and PR templates
- Improve documentation structure
- Add .claude/ directory with AI agent instructions"

# Отправьте на GitHub
git push origin main
```

### Шаг 2: Настройки репозитория

Перейдите: `https://github.com/Spiceman161/Stratum-tester/settings`

#### Общие настройки

1. **Description**: Добавьте описание репозитория
   ```
   Desktop diagnostic tool for testing mining pool connection quality without GPU load. Emulates Stratum V1/V2 clients with intelligent disconnection classification.
   ```

2. **Topics** (Теги): Добавьте релевантные темы
   - `mining`
   - `stratum`
   - `pool-testing`
   - `bitcoin`
   - `tauri`
   - `rust`
   - `diagnostics`
   - `cryptocurrency`
   - `stratum-v2`
   - `mining-pool`

3. **Website**: (если есть)
   - Оставьте пустым или добавьте сайт проекта

4. **Features**: Включите следующее
   - [x] Issues
   - [x] Discussions (опционально, для сообщества)
   - [ ] Projects (если не планируете использовать)
   - [x] Wiki (опционально)
   - [x] Preserve this repository (для долгосрочного архивирования)

5. **Pull Requests**: Настройте
   - [x] Allow merge commits
   - [x] Allow squash merging
   - [x] Allow rebase merging
   - [x] Always suggest updating pull request branches
   - [x] Allow auto-merge
   - [x] Automatically delete head branches

#### Ветки

Перейдите: `Settings → Branches`

1. **Default branch**: Убедитесь что `main` установлена по умолчанию

2. **Branch protection rules** для `main`:
   - Нажмите "Add branch protection rule"
   - Branch name pattern: `main`
   - Включите следующее:
     - [x] Require a pull request before merging
       - [x] Require approvals: 1
     - [x] Require status checks to pass before merging
       - Добавьте проверки статуса: (после первого запуска workflow)
         - `quality-checks`
         - `unit-tests`
         - `security-audit`
     - [x] Require conversation resolution before merging
     - [x] Do not allow bypassing the above settings

### Шаг 3: Настройка GitHub Actions

Перейдите: `Settings → Actions → General`

1. **Actions permissions**:
   - Выберите: "Allow all actions and reusable workflows"

2. **Workflow permissions**:
   - Выберите: "Read and write permissions"
   - [x] Allow GitHub Actions to create and approve pull requests

3. **Artifact and log retention**: 90 дней (по умолчанию нормально)

### Шаг 4: Включение GitHub Actions Workflows

Перейдите: вкладка `Actions`

1. Вы должны увидеть три workflow:
   - "Build and Security Check" (build.yml)
   - "Release" (release.yml)
   - "Tests and Quality Checks" (test.yml)

2. **Запустите тестовую сборку** (опционально, но рекомендуется):
   - Нажмите "Build and Security Check"
   - Нажмите "Run workflow"
   - Выберите platform: "all"
   - Нажмите кнопку "Run workflow"

### Шаг 5: Настройка GitHub Releases

Перейдите: `Releases` → `Create a new release`

1. **Создайте первый релиз** (когда готово):
   - Tag: `v1.0.0`
   - Title: `StratumTester v1.0.0`
   - Description: Используйте шаблон из `release.yml` workflow или напишите свой
   - Выберите: "Set as the latest release"
   - Нажмите "Publish release"

2. **Автоматические релизы**:
   - Будущие релизы будут автоматизированы через GitHub Actions
   - Просто создайте новый тег: `git tag v1.1.0 && git push origin v1.1.0`
   - Release workflow автоматически соберет и загрузит бинарники

### Шаг 6: Social Preview репозитория

Перейдите: `Settings → General` → прокрутите до "Social preview"

1. Нажмите "Edit"
2. Загрузите изображение репозитория (используйте `public/ST_logo.png` или создайте свое)
3. Это изображение появляется при шаринге ссылки на репозиторий

### Шаг 7: Настройка безопасности

Перейдите: `Settings → Security → Code security and analysis`

1. **Dependency graph**: Включено по умолчанию ✓
2. **Dependabot alerts**:
   - Нажмите "Enable" если еще не включено
3. **Dependabot security updates**:
   - Нажмите "Enable"
4. **Dependabot version updates**:
   - Нажмите "Enable"
5. **Code scanning**:
   - Опционально: Настройте CodeQL для автоматического сканирования безопасности

Перейдите: `Settings → Security → Security advisories`

1. Нажмите "Enable private vulnerability reporting"
2. Это позволяет исследователям безопасности сообщать о проблемах приватно

### Шаг 8: Секция About (Главная страница репозитория)

На главной странице репозитория:

1. Нажмите иконку шестеренки (⚙️) рядом с "About"
2. Заполните:
   - **Description**: (как в Шаге 2.1)
   - **Website**: (если применимо)
   - **Topics**: (уже добавлены в Шаге 2.2)
3. Отметьте:
   - [x] Releases
   - [x] Packages (если публикуете в GitHub Packages)
   - [ ] Deployments (не применимо)
4. Нажмите "Save changes"

### Шаг 9: Создание Labels для Issues

Перейдите: `Issues → Labels`

Добавьте кастомные labels для лучшей организации:

| Label | Color | Description |
|-------|-------|-------------|
| `platform: windows` | `#0075CA` | Проблемы специфичные для Windows |
| `platform: linux` | `#FFA500` | Проблемы специфичные для Linux |
| `platform: macos` | `#808080` | Проблемы специфичные для macOS |
| `stratum-v1` | `#D4C5F9` | Связано с протоколом Stratum V1 |
| `stratum-v2` | `#C5DEF5` | Связано с протоколом Stratum V2 |
| `performance` | `#FBCA04` | Улучшения производительности |
| `icmp` | `#BFD4F2` | Связано с ICMP ping |
| `documentation` | `#0E8A16` | Улучшения документации |
| `good first issue` | `#7057FF` | Хорошо для новичков |
| `help wanted` | `#008672` | Требуется дополнительное внимание |

### Шаг 10: Создание Discussions (Опционально)

Перейдите: `Settings → Features` → Включите "Discussions"

Затем перейдите: `Discussions` → `Set up Discussions`

Создайте категории:
- **Announcements**: Для release notes и обновлений
- **General**: Общее обсуждение проекта
- **Ideas**: Feature requests и идеи
- **Q&A**: Вопросы и ответы
- **Show and tell**: Поделитесь результатами тестов и опытом

### Шаг 11: README Badges ✅

Badges уже добавлены в README.md и README_EN.md:

- ✅ License badge
- ✅ GitHub Release badge
- ✅ Build Status badge
- ✅ Tests badge
- ✅ Tauri version badge
- ✅ Rust version badge
- ✅ Platform support badge

Badges будут автоматически обновляться после первого GitHub Actions workflow run.

### Шаг 12: GitHub Pages (Опционально - для документации)

Если хотите разместить документацию на GitHub Pages:

1. Перейдите: `Settings → Pages`
2. Source: Deploy from a branch
3. Branch: `main` / `/docs` folder
4. Нажмите "Save"
5. Ваша документация будет доступна по адресу: `https://spiceman161.github.io/Stratum-tester/`

---

## Checklist

After completing all steps, verify:

- [ ] Repository pushed successfully
- [ ] Description and topics added
- [ ] Branch protection rules configured
- [ ] GitHub Actions enabled and tested
- [ ] Security features enabled
- [ ] Issue labels created
- [ ] About section completed
- [ ] First release created (when ready)
- [ ] All documentation files reviewed

## Next Steps

1. **Test GitHub Actions**: Push a commit or create a PR to test workflows
2. **Create first release**: When ready for v1.0.0
3. **Monitor issues**: Respond to community feedback
4. **Update documentation**: Keep docs in sync with code changes

## Support

If you encounter issues during setup:
- Check GitHub documentation: https://docs.github.com
- Open an issue in the repository
- Contact repository maintainers

---

**Setup completed!** 🎉 Your repository is now ready for open-source collaboration.
