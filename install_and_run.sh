#!/bin/bash

# --- Функции --- 

# Проверка наличия команды
command_exists () {
  command -v "$1" >/dev/null 2>&1
}

# Установка wasm-pack
install_wasm_pack () {
  echo "wasm-pack не найден. Устанавливаем..."
  if command_exists curl; then
    curl https://rustwasm.github.io/wasm-pack/installer/init.sh -sSf | sh
  elif command_exists wget; then
    wget -qO- https://rustwasm.github.io/wasm-pack/installer/init.sh | sh
  else
    echo "Ошибка: Для установки wasm-pack требуются curl или wget."
    exit 1
  fi
  echo "wasm-pack установлен."
}

# Запуск HTTP-сервера
start_http_server () {
  echo "Запускаем локальный HTTP-сервер на порту 8000..."
  if command_exists python3; then
    python3 -m http.server 8000
  elif command_exists python; then
    python -m http.server 8000
  else
    echo "Ошибка: Для запуска HTTP-сервера требуется Python."
    exit 1
  fi
}

# Открытие браузера
open_browser () {
  echo "Открываем браузер на http://localhost:8000/\n(Если браузер не открылся автоматически, откройте ссылку вручную)"
  if command_exists xdg-open; then
    xdg-open http://localhost:8000
  elif command_exists gnome-open; then
    gnome-open http://localhost:8000
  elif command_exists open; then # macOS
    open http://localhost:8000
  elif command_exists cygstart; then # Cygwin
    cygstart http://localhost:8000
  else
    echo "Не удалось автоматически открыть браузер. Пожалуйста, откройте http://localhost:8000/ вручную."
  fi
}

# --- Основная логика --- 

# Проверяем wasm-pack
if ! command_exists wasm-pack; then
  install_wasm_pack
fi

echo "Собираем проект в WebAssembly..."
# Удаляем предыдущие сборки (если есть)
rm -rf pkg

# Сборка проекта
wasm-pack build --target web --release

if [ $? -ne 0 ]; then
  echo "Ошибка сборки WebAssembly. Проверьте вывод wasm-pack выше."
  exit 1
fi

echo "Сборка WebAssembly завершена успешно в директории ./pkg/"

# Запускаем сервер в фоновом режиме
start_http_server &
SERVER_PID=$!

# Даем серверу время на запуск
sleep 2

# Открываем браузер
open_browser

echo "Нажмите Enter, чтобы остановить сервер и выйти..."
read -r

kill $SERVER_PID
echo "Сервер остановлен. Выход."
