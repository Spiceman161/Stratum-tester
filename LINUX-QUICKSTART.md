# Linux Quick Start - StratumTester

## ✅ Проблема решена!

Вам **НЕ НУЖЕН sudo** для запуска StratumTester на Linux. Приложение автоматически использует TCP ping fallback.

## 🚀 Запуск (БЕЗ sudo!)

```bash
# Просто запустите:
./dev.sh
```

Приложение автоматически:
- ✅ Определит, что ICMP недоступен
- ✅ Переключится на TCP ping fallback
- ✅ Будет работать с точностью ~2-5ms разницы (несущественно для диагностики)

## ⚙️ Опционально: Включить ICMP

Если хотите использовать настоящий ICMP ping:

```bash
# 1. Собрать release версию
cd src-tauri
cargo build --release
cd ..

# 2. Установить capabilities (ОДИН раз после сборки)
sudo ./setup-icmp-linux.sh

# 3. Запустить БЕЗ sudo
./dev.sh
```

**⚠️ Важно:** Capabilities сбрасываются при каждой пересборке!

## 🔍 Различия ICMP vs TCP Ping

| Параметр | ICMP Ping | TCP Ping |
|----------|-----------|----------|
| **Точность** | ±0.5ms | ±2-5ms |
| **Права** | Требует CAP_NET_RAW | Не требует |
| **Протокол** | ICMP Echo | TCP SYN/ACK |
| **Порт** | Нет | Использует порт пула |

**Вывод:** Для диагностики пулов TCP ping вполне достаточен!

## ❌ Почему sudo ./dev.sh не работал?

Ошибка: `cargo: command not found`

**Причина:** sudo изменяет PATH окружения, и cargo становится недоступен для root.

**Решения:**
1. ✅ **Рекомендуется:** Запускать БЕЗ sudo (TCP fallback)
2. ✅ **Для ICMP:** Использовать capabilities через `setup-icmp-linux.sh`
3. ❌ **НЕ использовать:** `sudo ./dev.sh` (сломает окружение)

## 📚 Дополнительная документация

- [docs/LINUX-SETUP.md](docs/LINUX-SETUP.md) - Полное руководство по Linux
- [README.md](README.md) - Общая документация
- [docs/PRD.md](docs/PRD.md) - Техническая спецификация

## 💡 Проверка статуса ICMP

При запуске приложения смотрите в логи:

```
✅ ICMP доступен:
Using ICMP ping for 192.168.1.1

⚠️ TCP fallback:
ICMP unavailable (...), using TCP ping fallback on port 3333
```

## 🐛 Устранение проблем

### Проблема: "libwebkit2gtk-4.1-dev not found"

```bash
# Ubuntu 22.04+
sudo apt install libwebkit2gtk-4.1-dev

# Ubuntu 20.04
sudo apt install libwebkit2gtk-4.0-dev
```

### Проблема: "setcap: command not found"

```bash
sudo apt install libcap2-bin
```

### Проблема: Line endings (Windows → Linux)

```bash
# Конвертировать line endings
sed -i 's/\r$//' dev.sh setup-icmp-linux.sh

# Сделать исполняемыми
chmod +x dev.sh setup-icmp-linux.sh
```

## ✅ Всё работает!

Проект успешно адаптирован для Linux с автоматическим TCP fallback. Наслаждайтесь!
