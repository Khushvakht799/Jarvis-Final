//! context_resolver.rs — использование прошлого опыта Jarvis
use crate::memory_graph::MemoryGraph;
use crate::jvgr::JVGRNode;

pub struct ContextResolver<'a> {
    memory: &'a MemoryGraph,
}

impl<'a> ContextResolver<'a> {
    pub fn new(memory: &'a MemoryGraph) -> Self {
        ContextResolver { memory }
    }

    pub fn resolve_last_object(&self, verb_id: u32) -> Option<String> {
        self.memory.find_by_verb(verb_id)
            .into_iter()
            .max_by_key(|node| node.timestamp)
            .map(|node| node.object.clone())
    }

    pub fn resolve_recent_object(&self, verb_id: u32) -> Option<String> {
        self.resolve_last_object(verb_id)
    }

    pub fn resolve_missing_parameters(&self, node: &JVGRNode) -> Vec<String> {
        let mut params = node.parameters.clone();
        
        if params.is_empty() {
            if let Some(last_obj) = self.resolve_last_object(node.verb_id) {
                params.push(last_obj);
            }
        }
        params
    }

    pub fn resolve_node(&self, node: &JVGRNode) -> JVGRNode {
        let new_params = self.resolve_missing_parameters(node);
        JVGRNode {
            id: node.id,
            verb_id: node.verb_id,
            object_id: node.object_id,
            parameters: new_params,
            timestamp: node.timestamp,
            context_vector: node.context_vector.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::memory_graph::{MemoryGraph, ExecutionResult, ExecutionStatus};

    #[test]
    fn test_resolve_last_object() {
        let mut mem = MemoryGraph::new(100);
        let result = ExecutionResult {
            status: ExecutionStatus::Success,
            output: "test".to_string(),
            duration_ms: 10,
        };
        mem.add_memory(1, 2, "file.txt".to_string(), vec!["file.txt".to_string()], result);
        let resolver = ContextResolver::new(&mem);
        let last = resolver.resolve_last_object(2);
        assert_eq!(last, Some("file.txt".to_string()));
    }
}