use crate::logic::graph::edge::Edge;
use crate::logic::graph::node::Node;
use std::collections::HashMap;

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

    pub fn add_edge(&mut self, edge: Edge) {
        let edge_id = self.edges.len();

        if let Some(node) = self.nodes.get_mut(&edge.get_source_node_id()) {
            node.add_edge(edge_id);
        }
        if let Some(node) = self.nodes.get_mut(&edge.get_target_node_id()) {
            node.add_edge(edge_id);
        }

        self.edges.push(edge);
    }
}