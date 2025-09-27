#!/usr/bin/env python3
"""
Создание простых текстур для Destiny Runner
"""

from PIL import Image
import os

def create_texture(name, width, height, color):
    """Создание простой однотонной текстуры"""
    img = Image.new('RGBA', (width, height), color)
    img.save(f"assets/textures/{name}.png")
    print(f"Создана текстура: {name}.png")

def create_checkerboard(name, width, height, color1, color2, square_size=32):
    """Создание шахматной текстуры"""
    img = Image.new('RGBA', (width, height))
    pixels = img.load()

    for y in range(height):
        for x in range(width):
            # Определяем цвет квадрата
            square_x = x // square_size
            square_y = y // square_size
            if (square_x + square_y) % 2 == 0:
                pixels[x, y] = color1
            else:
                pixels[x, y] = color2

    img.save(f"assets/textures/{name}.png")
    print(f"Создана шахматная текстура: {name}.png")

def main():
    # Создаем директорию для текстур
    os.makedirs("assets/textures", exist_ok=True)

    print("Создание текстур для Destiny Runner...")

    # Основные текстуры
    create_texture("floor", 512, 512, (64, 64, 64, 255))        # Темно-серый пол
    create_texture("wall", 256, 512, (139, 69, 19, 255))         # Коричневые стены
    create_texture("platform", 256, 256, (70, 130, 180, 255))    # Стальные платформы
    create_texture("boss_platform", 512, 512, (178, 34, 34, 255)) # Красная босс-платформа
    create_texture("pillar", 128, 512, (105, 105, 105, 255))     # Серые колонны
    create_texture("obelisk", 64, 256, (25, 25, 112, 255))       # Синий обелиск

    # Шахматные текстуры для дополнительной детализации
    create_checkerboard("floor_pattern", 256, 256,
                       (64, 64, 64, 255), (96, 96, 96, 255), 32)

    create_checkerboard("wall_pattern", 128, 256,
                       (139, 69, 19, 255), (160, 82, 45, 255), 16)

    print("\n✅ Все текстуры созданы!")
    print("Текстуры находятся в папке: assets/textures/")

if __name__ == "__main__":
    main()
