#!/bin/bash

# Destiny Runner - Debug Test Script
# Подробная диагностика и тестирование

echo "=========================================="
echo "      🔍 DESTINY RUNNER DEBUG TEST"
echo "=========================================="
echo

# Установка уровня логирования
export RUST_LOG=debug
export RUST_BACKTRACE=1

# Переход в директорию
GAME_DIR="/home/germannm/Документы/DestinyRunner"
cd "$GAME_DIR" || exit 1

echo "📁 Рабочая директория: $(pwd)"
echo

# Проверка системных требований
echo "🔧 Проверка системных требований..."
echo "----------------------------------------"

echo "🎮 Графическая карта:"
lspci | grep -i vga
echo

echo "🖥️  Переменные окружения:"
echo "DISPLAY=$DISPLAY"
echo "WAYLAND_DISPLAY=$WAYLAND_DISPLAY"
echo "XDG_SESSION_TYPE=$XDG_SESSION_TYPE"
echo

echo "🎨 Vulkan информация:"
vulkaninfo --summary 2>/dev/null | head -5 || echo "vulkaninfo недоступен"
echo

echo "💾 Свободная память:"
free -h | grep -E "^(Mem|Swap)"
echo

# Проверка файлов
echo "📁 Проверка файлов игры..."
echo "----------------------------"

files_to_check=(
    "target/release/destiny-runner"
    "assets/levels/test_minimal.json"
    "assets/models/3d/player.obj"
    "assets/models/3d/player.mtl"
)

for file in "${files_to_check[@]}"; do
    if [ -f "$file" ]; then
        echo "✅ $file - найден"
    else
        echo "❌ $file - отсутствует"
    fi
done
echo

# Тест сборки
echo "🔨 Тест пересборки..."
echo "----------------------"

if cargo build --release; then
    echo "✅ Сборка успешна"
else
    echo "❌ Ошибка сборки"
    exit 1
fi
echo

# Тест запуска с таймаутом
echo "🚀 Тест запуска игры..."
echo "-----------------------"

LOG_FILE="debug_test_$(date +%Y%m%d_%H%M%S).log"
echo "📝 Подробные логи будут сохранены в: $LOG_FILE"
echo

echo "Запуск с уровнем test_minimal.json..."
echo "Ожидайте 10 секунд, затем игра будет автоматически закрыта..."
echo

timeout 10s ./target/release/destiny-runner assets/levels/test_minimal.json 2>&1 | tee "$LOG_FILE"

exit_code=$?
echo
echo "📊 Результат теста:"
echo "Код выхода: $exit_code"
echo "Лог сохранен: $LOG_FILE"

if [ $exit_code -eq 0 ]; then
    echo "✅ Игра запустилась без критических ошибок"
    echo
    echo "🎯 Если вы видите черный экран:"
    echo "   1. Проверьте логи в $LOG_FILE"
    echo "   2. Ищите сообщения о WebGPU/Vulkan"
    echo "   3. Попробуйте перезагрузить систему"
    echo "   4. Обновите драйверы NVIDIA"
elif [ $exit_code -eq 124 ]; then
    echo "✅ Игра работала 10 секунд (прервана по таймауту)"
    echo "Это хороший знак - рендеринг работает!"
else
    echo "❌ Игра завершилась с ошибкой"
    echo "Проверьте логи в $LOG_FILE"
fi

echo
echo "=========================================="
echo "      🔍 ДИАГНОСТИКА ЗАВЕРШЕНА"
echo "=========================================="
echo
echo "📄 Подробный лог: $LOG_FILE"
echo
echo "💡 Следующие шаги:"
echo "1. Изучите лог на наличие ошибок WebGPU"
echo "2. Проверьте сообщения о Vulkan/NVIDIA"
echo "3. Если рендеринг работает - проблема в сцене"
echo "4. Если нет - проблема в инициализации GPU"
