use std::fs;
use serde_json::Value;

fn main() {
    let content = fs::read_to_string("brain/verbs.json").unwrap();
    let json: Value = serde_json::from_str(&content).unwrap();
    
    if let Some(entry) = json.get("21") {
        println!("ID 21: {:?}", entry);
    } else {
        println!("ID 21 не найден");
    }
}
