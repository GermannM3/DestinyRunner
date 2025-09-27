#!/bin/bash

# Destiny Runner - Скрипт запуска игры
# Для ALT Linux

echo "=========================================="
echo "        🎮 DESTINY RUNNER"
echo "    Платформер в стиле Destiny 2"
echo "=========================================="
echo

# Проверка Rust
if ! command -v rustc &> /dev/null; then
    echo "❌ Rust не установлен!"
    echo "Установите командой: sudo apt-get install rust rust-cargo"
    exit 1
fi

# Переход в директорию игры
GAME_DIR="/home/germannm/Документы/DestinyRunner"
cd "$GAME_DIR" || {
    echo "❌ Не удалось перейти в директорию игры: $GAME_DIR"
    exit 1
}

echo "📁 Директория игры: $(pwd)"
echo

# Проверка наличия уровня
LEVEL_FILE="assets/levels/level1.json"
if [ ! -f "$LEVEL_FILE" ]; then
    echo "❌ Файл уровня не найден: $LEVEL_FILE"
    echo "Создайте уровень или проверьте путь"
    exit 1
fi

echo "✅ Уровень найден: $LEVEL_FILE"
echo

# Проверка сборки
if [ ! -f "target/release/destiny-runner" ]; then
    echo "🔨 Исполняемый файл не найден, начинаем сборку..."
    echo

    if cargo build --release; then
        echo
        echo "✅ Сборка завершена успешно!"
    else
        echo
        echo "❌ Ошибка сборки!"
        echo "Проверьте логи выше"
        exit 1
    fi
else
    echo "✅ Исполняемый файл найден"
fi

echo
echo "=========================================="
echo "🎯 ЗАПУСК DESTINY RUNNER"
echo "=========================================="
echo
echo "🎮 УПРАВЛЕНИЕ:"
echo "  WASD - движение"
echo "  SHIFT - бег/рывок"
echo "  SPACE - прыжок"
echo "  ЛКМ - стрельба"
echo "  R - перезарядка"
echo "  ESC - выход"
echo
echo "🎯 ЦЕЛЬ:"
echo "  Уничтожить всех врагов и победить босса!"
echo
echo "=========================================="
echo

# Запуск игры
echo "🚀 Запуск игры..."
./target/release/destiny-runner "$LEVEL_FILE"

echo
echo "=========================================="
echo "👋 Игра завершена!"
echo "=========================================="
