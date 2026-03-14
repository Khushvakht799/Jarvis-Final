use hybrid_engine::verb_engine::VerbEngine;

fn main() {
    let engine = VerbEngine::new();
    
    // Проверим несколько слов
    let test_words = ["найди", "ищи", "открой", "создай", "удали"];
    
    for word in test_words {
        let id = engine.get_verb_id(word);
        println!("Слово: '{:10}' -> ID: {:?}", word, id);
        if let Some(id) = id {
            println!("  → Действие: {:?}", engine.get_canonical_action(id));
        }
    }
    
    // Прямая проверка загрузки
    println!("\n🔍 Прямая проверка через внутренние методы:");
    // Попробуем получить ID 1 напрямую
    let action = engine.get_canonical_action(1);
    println!("ID 1 -> действие: {:?}", action);
}
