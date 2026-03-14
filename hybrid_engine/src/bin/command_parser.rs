//! command_parser.rs — финальная версия с интерактивным режимом
use std::env;
use std::io::{self, Write};
use hybrid_engine::verb_engine::VerbEngine;
use hybrid_engine::object_detector::{ObjectDetector, entity_to_id};
use hybrid_engine::jvgr::JVGRGraph;
use hybrid_engine::executor::Executor;
use hybrid_engine::memory_graph::MemoryGraph;

fn process_command(input: &str) {
    println!("📥 Ввод: {}", input);

    // 1. Токенизация (сырые токены)
    let raw_tokens: Vec<String> = input.split_whitespace().map(|s| s.to_string()).collect();
    println!("🔤 Сырые токены: {:?}", raw_tokens);

    // 2. Определение глагола
    let verb_engine = VerbEngine::new();
    let mut verb_id = None;
    let mut verb_index = 0;
    for (i, token) in raw_tokens.iter().enumerate() {
        if let Some(id) = verb_engine.get_verb_id(token) {
            verb_id = Some(id);
            verb_index = i;
            println!("✅ Найден глагол '{}' с ID {}", token, id);
            break;
        }
    }

    let verb_id = match verb_id {
        Some(id) => id,
        None => {
            eprintln!("❌ Не удалось определить действие");
            return;
        }
    };

    println!("🎯 verb_id: {} ({:?})", verb_id, verb_engine.get_canonical_action(verb_id).unwrap());

    // 3. Параметры — сырые токены после глагола
    let params = raw_tokens[verb_index+1..].to_vec();
    println!("📎 Параметры (сырые): {:?}", params);

    // 4. Если параметров нет — пробуем контекст
    let mut final_params = params.clone();
    if params.is_empty() {
        let memory = MemoryGraph::load_from_file("./memory.bin").unwrap_or_else(|_| MemoryGraph::new(1000));
        if let Some(last) = memory.last_memory() {
            if last.verb_id == verb_id {
                final_params = last.parameters.clone();
                println!("📎 Контекст из памяти: {:?}", final_params);
            }
        }
    }

    // 5. Определяем объект
    let object_type = if !final_params.is_empty() {
        ObjectDetector::detect(&final_params[0])
    } else {
        hybrid_engine::object_detector::EntityType::Unknown
    };
    let object_id = entity_to_id(&object_type);
    println!("📦 Объект: {:?} (id: {})", object_type, object_id);

    // 6. Создание JVGR узла
    let mut graph = JVGRGraph::new();
    let node_id = graph.add_node(verb_id, object_id, final_params.clone());
    println!("✅ JVGR узел создан с id: {}", node_id);

    // 7. Исполнение
    let mut executor = Executor::new(1000, "./my_index");
    executor.execute_graph(&mut graph);

    // 8. Сохраняем память
    if let Err(e) = executor.save_memory("./memory.bin") {
        println!("⚠️ Ошибка сохранения памяти: {}", e);
    }

    if let Some(last) = executor.memory_graph().last_memory() {
        println!("💾 Последняя запись памяти: memory_id={}, jvgr_node_id={}, verb_id={}, object='{}', duration_ms={}",
                 last.memory_id, last.jvgr_node_id, last.verb_id, last.object, last.result.duration_ms);
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    if args.len() < 2 {
        // ИНТЕРАКТИВНЫЙ РЕЖИМ
        println!("╔══════════════════════════════════════════════════════════════╗");
        println!("║              JARVIS v1.0 INTERACTIVE MODE                    ║");
        println!("║         Введите команду или 'exit' для выхода                ║");
        println!("╚══════════════════════════════════════════════════════════════╝");
        
        loop {
            print!("👉 Jarvis: ");
            io::stdout().flush().unwrap();
            
            let mut input = String::new();
            io::stdin().read_line(&mut input).unwrap();
            let input = input.trim();
            
            if input == "exit" || input == "выход" || input == "quit" {
                println!("👋 До свидания!");
                break;
            }
            
            if !input.is_empty() {
                process_command(input);
                println!(); // пустая строка для разделения
            }
        }
    } else {
        // ОДНОКРАТНЫЙ РЕЖИМ
        let input = args[1..].join(" ");
        process_command(&input);
    }
}
