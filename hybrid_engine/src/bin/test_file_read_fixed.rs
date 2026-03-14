use std::fs;

fn main() {
    let path = "brain/verbs.json";
    println!("Путь: {}", path);
    println!("Файл существует: {}", fs::metadata(path).is_ok());
    
    if let Ok(content) = fs::read_to_string(path) {
        println!("Размер файла: {} байт", content.len());
        println!("Первые 100 символов (char):");
        for (i, c) in content.chars().take(100).enumerate() {
            print!("{}", c);
        }
        println!("\n✅ Чтение успешно");
    } else {
        println!("❌ НЕ УДАЛОСЬ ПРОЧИТАТЬ ФАЙЛ");
    }
}
