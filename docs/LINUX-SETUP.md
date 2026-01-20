# StratumTester - Linux Setup Guide

Руководство по настройке и запуску StratumTester на Linux.

## Быстрый старт

### Вариант 1: Запуск с TCP fallback (рекомендуется)

Проект автоматически использует TCP ping если ICMP недоступен. **Sudo не требуется!**

```bash
# Клонировать репозиторий
git clone https://github.com/yourusername/stratum-tester.git
cd stratum-tester

# Запустить dev сервер
./dev.sh
```

**Примечание:** TCP ping измеряет время установки TCP соединения вместо ICMP Echo. Это дает немного большую задержку (~2-5ms), но не требует привилегий root.

### Вариант 2: Включить ICMP (опционально)

Для более точных измерений можно включить ICMP ping через capabilities:

```bash
# 1. Собрать проект
cd src-tauri
cargo build --release
cd ..

# 2. Установить capabilities (нужно сделать ОДИН раз после сборки)
sudo ./setup-icmp-linux.sh

# 3. Запустить приложение БЕЗ sudo
./dev.sh  # или ./src-tauri/target/release/stratum-tester
```

## Системные требования

### Базовые зависимости

```bash
# Ubuntu/Debian
sudo apt update
sudo apt install -y \
    curl \
    wget \
    build-essential \
    libssl-dev \
    libgtk-3-dev \
    libwebkit2gtk-4.1-dev \
    libappindicator3-dev \
    librsvg2-dev \
    patchelf \
    python3

# Fedora/RHEL
sudo dnf install -y \
    curl \
    wget \
    gcc \
    gcc-c++ \
    openssl-devel \
    gtk3-devel \
    webkit2gtk4.1-devel \
    libappindicator-gtk3-devel \
    librsvg2-devel \
    patchelf \
    python3

# Arch Linux
sudo pacman -S --needed \
    curl \
    wget \
    base-devel \
    openssl \
    gtk3 \
    webkit2gtk-4.1 \
    libappindicator-gtk3 \
    librsvg \
    patchelf \
    python3
```

### Rust

```bash
# Установить Rust (если не установлен)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env

# Проверить установку
rustc --version
cargo --version
```

### Node.js (для Tauri CLI)

```bash
# Установить через nvm (рекомендуется)
curl -o- https://raw.githubusercontent.com/nvm-sh/nvm/v0.39.0/install.sh | bash
source ~/.bashrc
nvm install --lts

# Или через package manager
# Ubuntu/Debian
sudo apt install nodejs npm

# Fedora
sudo dnf install nodejs npm
```

## Различия между ICMP и TCP ping

| Характеристика | ICMP Ping | TCP Ping (fallback) |
|----------------|-----------|---------------------|
| **Точность** | Высокая (измеряет чистый RTT) | Хорошая (+2-5ms для TCP handshake) |
| **Привилегии** | Требует CAP_NET_RAW | Не требует |
| **Блокировка** | Может блокироваться файрволом | Работает на порте пула |
| **Overhead** | Минимальный (ICMP пакет) | TCP SYN/SYN-ACK/ACK |
| **Реалистичность** | Сетевой уровень | Такой же как Stratum |

**Рекомендация:** Для большинства случаев TCP ping достаточно точен, так как измеряет задержку на том же порте, что и Stratum соединение.

## Настройка ICMP через capabilities

### Что такое capabilities?

Linux capabilities позволяют дать процессу определенные привилегии без полного root доступа. `CAP_NET_RAW` разрешает создание raw сокетов для ICMP.

### Автоматическая настройка

Используйте скрипт `setup-icmp-linux.sh`:

```bash
# 1. Собрать проект
cd src-tauri
cargo build --release
cd ..

# 2. Установить capability
sudo ./setup-icmp-linux.sh
```

### Ручная настройка

Если скрипт не работает:

```bash
# Для release сборки
sudo setcap cap_net_raw+ep src-tauri/target/release/stratum-tester

# Для debug сборки
sudo setcap cap_net_raw+ep src-tauri/target/debug/stratum-tester

# Проверить установку
getcap src-tauri/target/release/stratum-tester
# Вывод: src-tauri/target/release/stratum-tester = cap_net_raw+ep
```

### Важные замечания

⚠️ **Capabilities сбрасываются при пересборке!**

После каждой команды `cargo build` нужно заново запускать:
```bash
sudo ./setup-icmp-linux.sh
```

Альтернативы:
1. Создать wrapper скрипт, который собирает и устанавливает capabilities
2. Использовать TCP fallback (не требует повторной настройки)

## Устранение проблем

### Ошибка: "cargo: command not found" при запуске через sudo

**Проблема:** `sudo` изменяет PATH, и cargo становится недоступен.

**Решение:** НЕ запускайте через sudo! Используйте capabilities:
```bash
# ❌ Неправильно
sudo ./dev.sh

# ✅ Правильно
./dev.sh  # Без sudo, будет использовать TCP fallback

# ✅ Или с capabilities
sudo ./setup-icmp-linux.sh && ./dev.sh
```

### Ошибка: "libwebkit2gtk-4.1-dev not found"

На старых системах пакет может называться `libwebkit2gtk-4.0-dev`:

```bash
# Ubuntu 20.04 и старше
sudo apt install libwebkit2gtk-4.0-dev

# Ubuntu 22.04 и новее
sudo apt install libwebkit2gtk-4.1-dev
```

### Ошибка: "setcap: command not found"

Установите libcap2-bin:

```bash
sudo apt install libcap2-bin  # Ubuntu/Debian
sudo dnf install libcap        # Fedora
sudo pacman -S libcap          # Arch
```

### Проверка текущего статуса ICMP

При запуске приложения проверьте логи:

```bash
# ICMP доступен
# Вывод: Using ICMP ping for 192.168.1.1

# TCP fallback
# Вывод: ICMP unavailable (...), using TCP ping fallback on port 3333
```

### WebView не работает

Проверьте установку webkit2gtk:

```bash
# Проверить наличие библиотеки
dpkg -l | grep webkit2gtk

# Переустановить если нужно
sudo apt reinstall libwebkit2gtk-4.1-0
```

## Права доступа к файлам

### Проблемы с line endings (Windows vs Linux)

Если скрипты не запускаются после клонирования:

```bash
# Конвертировать line endings
dos2unix dev.sh setup-icmp-linux.sh

# Или вручную через sed
sed -i 's/\r$//' dev.sh
sed -i 's/\r$//' setup-icmp-linux.sh

# Сделать исполняемыми
chmod +x dev.sh setup-icmp-linux.sh
```

### Проблемы с правами на HTTP порт 1420

dev.sh запускает HTTP сервер на порту 1420. Если порт занят:

```bash
# Найти процесс на порту 1420
sudo lsof -i :1420

# Убить процесс (замените PID)
kill -9 <PID>

# Или использовать другой порт (отредактируйте dev.sh)
```

## Сборка release версии

```bash
cd src-tauri
cargo build --release

# Установить ICMP capabilities (опционально)
cd ..
sudo ./setup-icmp-linux.sh

# Запустить
./src-tauri/target/release/stratum-tester
```

## Тестирование

```bash
# Все тесты
cargo test

# С выводом
cargo test -- --nocapture

# Конкретный модуль
cargo test --test icmp_tests
```

## Производительность

### TCP ping vs ICMP ping - реальные замеры

Пример измерений на локальном пуле:

```
ICMP Ping:     45ms (min) / 47ms (avg) / 52ms (max)
TCP Ping:      48ms (min) / 51ms (avg) / 55ms (max)
Разница:       ~3-4ms

Stratum RTT:   78ms (включает обработку сервера)
Server Time:   31ms (Stratum RTT - ICMP RTT)
```

**Вывод:** Для диагностики пулов разница в 3-4ms несущественна, так как время обработки сервера обычно составляет 20-100ms.

## Дополнительные ресурсы

- [Tauri Prerequisites - Linux](https://tauri.app/v1/guides/getting-started/prerequisites/#linux)
- [Linux Capabilities](https://man7.org/linux/man-pages/man7/capabilities.7.html)
- [surge-ping документация](https://docs.rs/surge-ping/)

## Поддержка

При возникновении проблем:
1. Проверьте логи: `RUST_LOG=debug ./dev.sh`
2. Убедитесь, что все зависимости установлены
3. Попробуйте TCP fallback (без sudo и capabilities)
4. Создайте issue на GitHub с выводом `cargo --version` и `uname -a`
