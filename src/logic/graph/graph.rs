use std::collections::HashMap;
use crate::globals::graph::edge::Edge;
use crate::globals::graph::node::Node;

pub struct Graph {
    nodes: HashMap<i32, Node>,
    edges: Vec<Edge>,
}

impl Graph {
    pub fn new() -> Graph {
        Graph { nodes: HashMap::new(), edges: Vec::new() }
    }

    pub fn get_new_node_id(&self) -> i32 {
        self.nodes.keys().max().map_or(0, |m| m + 1)
    }

    pub fn add_node(&mut self, node: Node) {
        self.nodes.insert(node.get_node_id(), node);
    }

    pub fn get_nodes(&self) -> Vec<&Node> {
        self.nodes.values().collect::<Vec<&Node>>()
    }
}