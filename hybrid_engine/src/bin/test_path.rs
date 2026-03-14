use std::env;
use std::fs;

fn main() {
    println!("Текущая директория: {:?}", env::current_dir().unwrap());
    println!("Существует ли brain/verbs.json? {}", 
        fs::metadata("brain/verbs.json").is_ok());
    println!("Существует ли ../brain/verbs.json? {}", 
        fs::metadata("../brain/verbs.json").is_ok());
}
