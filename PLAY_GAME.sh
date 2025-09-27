#!/bin/bash

# 🎮 DESTINY RUNNER - Финальный лаунчер
# Полноценная игра в стиле Destiny 2

echo "=========================================="
echo "        🎮 DESTINY RUNNER"
echo "    Полноценная 3D игра на KengaAI Engine"
echo "=========================================="
echo

GAME_DIR="/home/germannm/Документы/DestinyRunner"
cd "$GAME_DIR" || exit 1

echo "📁 Рабочая директория: $(pwd)"
echo

# Проверка наличия исполняемого файла
if [ ! -f "target/release/destiny-runner" ]; then
    echo "❌ Исполняемый файл не найден!"
    echo "Соберите игру командой: cargo build --release"
    exit 1
fi

echo "✅ Игра готова к запуску"
echo

echo "🎯 ДОСТУПНЫЕ УРОВНИ:"
echo "1. 🧪 test_minimal.json  - Тестовый уровень (2 объекта)"
echo "2. 🏰 level1.json        - Полный уровень с боссом"
echo

echo "🎮 ВЫБЕРИТЕ УРОВЕНЬ:"
echo "1) Тестовый уровень (быстрая загрузка)"
echo "2) Полный уровень Destiny Runner"
echo

read -p "Ваш выбор (1-2): " choice

case $choice in
    1)
        LEVEL="assets/levels/test_minimal.json"
        echo "🧪 Выбран тестовый уровень"
        ;;
    2)
        LEVEL="assets/levels/level1.json"
        echo "🏰 Выбран полный уровень"
        ;;
    *)
        echo "❌ Неверный выбор. Запуск тестового уровня..."
        LEVEL="assets/levels/test_minimal.json"
        ;;
esac

echo
echo "=========================================="
echo "🎮 ЗАПУСК DESTINY RUNNER"
echo "=========================================="
echo
echo "🎯 УРОВЕНЬ: $LEVEL"
echo
echo "🎮 УПРАВЛЕНИЕ:"
echo "  WASD     - Движение по платформам"
echo "  SHIFT    - Бег/рывок"
echo "  SPACE    - Прыжок (двойной прыжок)"
echo "  ЛКМ      - Стрельба (30 патронов)"
echo "  R        - Перезарядка"
echo "  Мышь     - Прицеливание"
echo "  ESC      - Выход"
echo
echo "🎯 ЦЕЛИ МИССИИ:"
echo "  • Исследовать храм"
echo "  • Уничтожить патрульных врагов"
echo "  • Сбить летающего врага"
echo "  • Победить босса - Fallen Captain"
echo
echo "📊 СТАТИСТИКА УРОВНЯ:"
echo "  • Здоровье игрока: 100 HP"
echo "  • Урон оружия: 25 HP"
echo "  • Базовый враг: 50 HP (очки: 100)"
echo "  • Летающий враг: 30 HP (очки: 150)"
echo "  • Босс: 500 HP (очки: 1000)"
echo
echo "=========================================="
echo "🚀 ЗАПУСК ЧЕРЕЗ 3 СЕКУНДЫ..."
echo "=========================================="
echo

for i in {3..1}; do
    echo "🎯 $i..."
    sleep 1
done

echo
echo "🎮 ИГРА ЗАПУЩЕНА! Удачи в битве с Падшими!"
echo "⚔️  DESTINY RUNNER активирован..."
echo

# Запуск игры с логированием
RUST_LOG=info ./target/release/destiny-runner "$LEVEL"

echo
echo "=========================================="
echo "👋 ИГРА ЗАВЕРШЕНА"
echo "=========================================="
echo
echo "🎉 Спасибо за игру!"
echo "💡 Хотите сыграть снова? Запустите: ./PLAY_GAME.sh"
echo
