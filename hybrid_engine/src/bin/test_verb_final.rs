use hybrid_engine::verb_engine::VerbEngine;

fn main() {
    let engine = VerbEngine::new();
    let words = ["найди", "ищи", "открой", "создай", "удали"];
    
    println!("🔍 ТЕСТ VERB_ENGINE ПОСЛЕ ИСПРАВЛЕНИЯ BOM:\n");
    
    for word in words {
        let id = engine.get_verb_id(word);
        println!("Слово: '{:8}' -> ID: {:?}", word, id);
        if let Some(id) = id {
            println!("  → Действие: {:?}", engine.get_canonical_action(id));
        }
    }
    
    // Проверим прямые ID
    println!("\n📊 Прямая проверка ID:");
    for id in [1,2,3,4,5] {
        println!("ID {} -> действие: {:?}", id, engine.get_canonical_action(id));
    }
}
