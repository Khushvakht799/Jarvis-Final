import json
import os
import sys
from pathlib import Path

def create_files_from_json(json_file_path):
    print(f"📦 Читаю файл: {json_file_path}")
    
    try:
        with open(json_file_path, 'r', encoding='utf-8') as f:
            data = json.load(f)
    except Exception as e:
        print(f"❌ Ошибка чтения JSON: {e}")
        return False

    if 'filesystem' not in data:
        print("❌ В JSON нет ключа 'filesystem'")
        return False

    project_name = data.get('project', 'Unknown')
    print(f"\n📁 Проект: {project_name}")
    print(f"\n🔨 Создаю файловую структуру...\n")

    created_files = 0
    for item in data['filesystem']:
        path = item['path']
        item_type = item.get('type', 'file')
        
        path = path.replace('/', os.sep)
        directory = os.path.dirname(path)
        
        if directory and not os.path.exists(directory):
            os.makedirs(directory, exist_ok=True)
            print(f"  📁 Создана папка: {directory}")

        if item_type == 'file' and 'content' in item:
            try:
                with open(path, 'w', encoding='utf-8') as f:
                    f.write(item['content'])
                print(f"  ✅ {path}")
                created_files += 1
            except Exception as e:
                print(f"  ❌ Ошибка: {path} - {e}")

    print(f"\n✅ Создано файлов: {created_files}")
    return True

if __name__ == "__main__":
    if len(sys.argv) > 1:
        create_files_from_json(sys.argv[1])
    else:
        print("❌ Укажите путь к JSON-файлу")
        print("Пример: python build_jarvis.py jarvis_v1.0_final_patch.json")