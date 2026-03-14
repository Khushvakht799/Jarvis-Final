use hybrid_engine::verb_engine::VerbEngine;

fn main() {
    let engine = VerbEngine::new();
    let word = "найди";
    let id = engine.get_verb_id(word);
    println!("Слово: '{}'", word);
    println!("ID: {:?}", id);
    if let Some(id) = id {
        println!("Действие: {:?}", engine.get_canonical_action(id));
    } else {
        println!("❌ Глагол не найден в словаре!");
    }
    
    // Покажем все загруженные глаголы (первые 5)
    println!("\n📋 Первые 5 загруженных глаголов:");
    // Не можем получить напрямую, но проверим структуру
}
