use std::fs;
use serde_json::Value;

fn main() {
    let content = fs::read_to_string("brain/verbs.json").unwrap();
    let json: Value = serde_json::from_str(&content).unwrap();
    println!("✅ JSON загружен");
    println!("Ключи: {:?}", json.as_object().unwrap().keys().collect::<Vec<_>>());
    
    if let Some(first) = json.as_object().unwrap().values().next() {
        println!("Первый элемент: {:?}", first);
    }
}
