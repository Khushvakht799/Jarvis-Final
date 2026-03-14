use crate::jvgr::{JVGRGraph, JVGRNode};
use crate::verb_engine::VerbEngine;
use crate::memory_graph::{MemoryGraph, ExecutionResult, ExecutionStatus};
use crate::Index;
use std::process::Command as StdCommand;
use std::fs;
use meval;
use std::time::Instant;

pub struct Executor {
    verb_engine: VerbEngine,
    memory_graph: MemoryGraph,
    index_path: String,
}

impl Executor {
    pub fn new(max_memory_nodes: usize, index_path: &str) -> Self {
        Executor {
            verb_engine: VerbEngine::new(),
            memory_graph: MemoryGraph::new(max_memory_nodes),
            index_path: index_path.to_string(),
        }
    }

    pub fn execute_graph(&mut self, graph: &mut JVGRGraph) {
        let mut steps = 0;
        while let Some(node) = graph.current_node() {
            steps += 1;
            if steps > self.memory_graph.size() * 2 + 10 {
                println!("⚠️ Обнаружено зацикливание, прерывание");
                break;
            }
            println!(">>> ВЫПОЛНЯЮ УЗЕЛ ID: {}", node.id);
            let (mut result, duration) = self.execute_node_with_measure(node);
            println!(">>> РЕЗУЛЬТАТ ВЫПОЛНЕНИЯ: {:?}", result);
            result.duration_ms = duration;
            
            let object_str = if !node.parameters.is_empty() {
                node.parameters[0].clone()
            } else {
                String::new()
            };
            self.memory_graph.add_memory(
                node.id,
                node.verb_id,
                object_str,
                node.parameters.clone(),
                result,
            );
            println!(">>> УЗЕЛ {} ЗАВЕРШЁН, ПЕРЕХОД К СЛЕДУЮЩЕМУ", node.id);
            graph.advance();
        }
        println!(">>> ВСЕ УЗЛЫ ВЫПОЛНЕНЫ, СБРОС");
        graph.reset();
    }

    fn execute_node_with_measure(&self, node: &JVGRNode) -> (ExecutionResult, u64) {
        let start = Instant::now();
        let res = self.execute_node(node);
        let duration = start.elapsed().as_millis() as u64;
        (res, duration)
    }

    fn execute_node(&self, node: &JVGRNode) -> ExecutionResult {
        let action = self.verb_engine.get_canonical_action(node.verb_id)
            .cloned()
            .unwrap_or_else(|| "UNKNOWN".to_string());
        let params = &node.parameters;

        let success = |output: String| ExecutionResult {
            status: ExecutionStatus::Success,
            output,
            duration_ms: 0,
        };
        let error = |output: String| ExecutionResult {
            status: ExecutionStatus::Error,
            output,
            duration_ms: 0,
        };

        match action.as_str() {
            "SEARCH" => {
                let query = params.join(" ");
                println!("🔍 Поиск: {}", query);
                
                match Index::load(&self.index_path) {
                    Ok(index) => {
                        let results = index.search(&query, 5);
                        if results.is_empty() {
                            println!("Ничего не найдено");
                            success("Ничего не найдено".to_string())
                        } else {
                            let mut output = String::new();
                            for (i, r) in results.iter().enumerate() {
                                output.push_str(&format!("{}. {} (score: {:.3})\n", i+1, r.text, r.score));
                            }
                            print!("{}", output);
                            success(output)
                        }
                    }
                    Err(e) => {
                        println!("Ошибка загрузки индекса: {}", e);
                        error(format!("Ошибка загрузки индекса: {}", e))
                    }
                }
            }
            "OPEN" => {
                if !params.is_empty() {
                    let full_path = params.join(" ").replace("\\", "/");
                    println!("📂 Открыть: {}", full_path);
                    #[cfg(target_os = "windows")]
                    let cmd = StdCommand::new("explorer").arg(&full_path).status();
                    #[cfg(not(target_os = "windows"))]
                    let cmd = StdCommand::new("xdg-open").arg(&full_path).status();
                    match cmd {
                        Ok(_) => success(format!("Открыто {}", full_path)),
                        Err(e) => error(format!("Ошибка открытия {}: {}", full_path, e)),
                    }
                } else {
                    error("Нет цели для открытия".to_string())
                }
            }
            "DELETE" => {
                if !params.is_empty() {
                    let full_path = params.join(" ").replace("\\", "/");
                    let path = std::path::Path::new(&full_path);
                    if path.exists() {
                        let res = if path.is_file() {
                            fs::remove_file(path)
                        } else {
                            fs::remove_dir_all(path)
                        };
                        match res {
                            Ok(_) => success(format!("Удалено {}", full_path)),
                            Err(e) => error(format!("Ошибка удаления {}: {}", full_path, e)),
                        }
                    } else {
                        error(format!("Путь не найден: {}", full_path))
                    }
                } else {
                    error("Нет цели для удаления".to_string())
                }
            }
            "CALCULATE" => {
                let expr = params.join(" ");
                match meval::eval_str(&expr) {
                    Ok(res) => success(format!("{} = {}", expr, res)),
                    Err(e) => error(format!("Ошибка вычисления {}: {}", expr, e)),
                }
            }
            "LIST" => {
                if !params.is_empty() {
                    let dir_path = params.join(" ").replace("\\", "/");
                    match fs::read_dir(&dir_path) {
                        Ok(entries) => {
                            let mut output = String::new();
                            for entry in entries.flatten() {
                                output.push_str(&format!("📄 {}\n", entry.path().display()));
                            }
                            print!("{}", output);
                            success(output)
                        }
                        Err(e) => error(format!("Ошибка чтения директории {}: {}", dir_path, e))
                    }
                } else {
                    error("Нет директории для просмотра".to_string())
                }
            }
            "COPY" => {
                if params.len() >= 2 {
                    let src = params[0].clone();
                    let dst = params[1..].join(" ");
                    match fs::copy(&src, &dst) {
                        Ok(_) => success(format!("Скопировано {} -> {}", src, dst)),
                        Err(e) => error(format!("Ошибка копирования {} -> {}: {}", src, dst, e)),
                    }
                } else {
                    error("Недостаточно параметров для копирования. Используйте: скопируй <источник> <назначение>".to_string())
                }
            }
            _ => {
                let output = format!("Действие {} выполнено (заглушка)", action);
                println!("⚠️ {}", output);
                success(output)
            }
        }
    }

    pub fn memory_graph(&self) -> &MemoryGraph {
        &self.memory_graph
    }

    pub fn clear_memory(&mut self) {
        self.memory_graph = MemoryGraph::new(self.memory_graph.max_nodes());
    }

    pub fn save_memory(&self, path: &str) -> Result<(), Box<dyn std::error::Error>> {
        self.memory_graph.save_to_file(path)
    }

    pub fn load_memory(&mut self, path: &str) -> Result<(), Box<dyn std::error::Error>> {
        self.memory_graph = MemoryGraph::load_from_file(path)?;
        Ok(())
    }
}