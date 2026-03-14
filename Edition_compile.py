#!/usr/bin/env python3
# -*- coding: utf-8 -*-

"""
Скрипт для сборки проекта Jarvis из JSON-векторографа.
Создаёт все файлы и директории, указанные в filesystem.
"""

import json
import os
import sys
import shutil
from pathlib import Path

def create_files_from_json(json_file_path):
    """
    Читает JSON-векторограф и создаёт все файлы по указанным путям.
    """
    print(f"📦 Читаю файл: {json_file_path}")
    
    try:
        with open(json_file_path, 'r', encoding='utf-8') as f:
            data = json.load(f)
    except Exception as e:
        print(f"❌ Ошибка чтения JSON: {e}")
        return False

    # Проверяем структуру
    if 'filesystem' not in data:
        print("❌ В JSON нет ключа 'filesystem'")
        return False

    project_name = data.get('project', 'Unknown')
    project_desc = data.get('description', 'No description')
    
    print(f"\n📁 Проект: {project_name}")
    print(f"📝 Описание: {project_desc}")
    print(f"\n🔨 Создаю файловую структуру...\n")

    created_files = 0
    created_dirs = 0
    skipped_files = 0
    errors = []

    for item in data['filesystem']:
        path = item['path']
        item_type = item.get('type', 'file')
        
        # Нормализуем путь (заменяем / на \ для Windows)
        path = path.replace('/', os.sep)
        
        # Создаём директорию для файла
        directory = os.path.dirname(path)
        if directory and not os.path.exists(directory):
            try:
                os.makedirs(directory, exist_ok=True)
                print(f"  📁 Создана папка: {directory}")
                created_dirs += 1
            except Exception as e:
                errors.append(f"Ошибка создания папки {directory}: {e}")
                continue

        if item_type == 'file' and 'content' in item:
            try:
                # Проверяем, существует ли уже файл
                if os.path.exists(path):
                    backup = path + '.bak'
                    print(f"  ⚠️ Файл существует, создаю бэкап: {backup}")
                    shutil.copy2(path, backup)
                    skipped_files += 1
                
                # Записываем файл с правильной кодировкой UTF-8 без BOM
                with open(path, 'w', encoding='utf-8') as f:
                    f.write(item['content'])
                print(f"  ✅ {path}")
                created_files += 1
                
            except Exception as e:
                errors.append(f"Ошибка записи {path}: {e}")
                print(f"  ❌ Ошибка: {path} - {e}")

    print(f"\n📊 СТАТИСТИКА:")
    print(f"   Создано файлов: {created_files}")
    print(f"   Создано папок: {created_dirs}")
    print(f"   Пропущено (были бэкапы): {skipped_files}")
    
    if errors:
        print(f"\n❌ ОШИБКИ ({len(errors)}):")
        for err in errors[:5]:  # покажем первые 5 ошибок
            print(f"   • {err}")
    
    print(f"\n🎉 Готово! Проект собран.")
    return True

def process_all_json_files(folder_path):
    """
    Обрабатывает все JSON-файлы в папке по порядку.
    """
    json_files = []
    
    # Ищем файлы с именами 1,2,3... (без расширения или с .json)
    for i in range(1, 100):
        for ext in ['', '.json']:
            fname = str(i) + ext
            fpath = os.path.join(folder_path, fname)
            if os.path.isfile(fpath):
                json_files.append(fpath)
                break
    
    if not json_files:
        # Если не нашли нумерованные, ищем все .json
        json_files = list(Path(folder_path).glob('*.json'))
    
    json_files.sort()  # сортируем для правильного порядка
    
    if not json_files:
        print("❌ Не найдено JSON-файлов для обработки")
        return False
    
    print(f"🔍 Найдено файлов для обработки: {len(json_files)}")
    
    for i, jf in enumerate(json_files, 1):
        print(f"\n{'='*60}")
        print(f"🔄 Обработка файла {i}/{len(json_files)}: {jf}")
        print(f"{'='*60}")
        create_files_from_json(jf)
    
    return True

def main():
    """Главная функция."""
    print("""
╔══════════════════════════════════════════════════════════════╗
║              JARVIS BUILD SYSTEM v1.0                        ║
║       Сборка проекта из JSON-векторографов                   ║
╚══════════════════════════════════════════════════════════════╝
    """)
    
    # Определяем папку с JSON-файлами
    if len(sys.argv) > 1:
        # Если передан конкретный файл
        json_path = sys.argv[1]
        if os.path.isfile(json_path):
            create_files_from_json(json_path)
        else:
            print(f"❌ Файл не найден: {json_path}")
    else:
        # Иначе обрабатываем все JSON в текущей папке
        current_folder = os.path.dirname(os.path.abspath(__file__))
        print(f"📂 Папка с JSON-файлами: {current_folder}")
        process_all_json_files(current_folder)
    
    print("\n" + "="*60)
    print("✅ СБОРКА ЗАВЕРШЕНА")
    print("="*60)
    print("\n🏃 Дальнейшие действия:")
    print("   cd C:/Users/Usuario/Jarvis/hybrid_engine")
    print("   cargo clean")
    print("   cargo build --release")
    print("   cargo run --release --bin command_parser -- \"список C:/Users/Usuario\"")

if __name__ == "__main__":
    main()