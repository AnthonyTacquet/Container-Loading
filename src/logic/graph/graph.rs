use crate::logic::graph::edge::Edge;
use crate::logic::graph::node::Node;
use std::collections::HashMap;

pub struct Graph {
    next_id: usize,
    nodes: Vec<Node>,
    edges: Vec<Edge>,
}

impl Graph {
    pub fn new() -> Graph {
        Graph { next_id: 0, nodes: Vec::new(), edges: Vec::new() }
    }

    pub fn get_new_node_id(&mut self) -> usize {
        let next = self.next_id;
        self.next_id += 1;
        next
    }

    pub fn add_node(&mut self, node: Node) {
        self.nodes.push(node);
    }

    pub fn get_nodes(&self) -> Vec<&Node> {
        self.nodes.iter().collect()
    }

    pub fn add_edge(&mut self, edge: Edge) {
        self.edges.push(edge);
    }

    pub fn get_edges(&self) -> Vec<&Edge> {
        self.edges.iter().collect()
    }

    pub fn print(&self) {
        println!("Nodes:");
        for node in self.get_nodes() {
            println!("\tId: {}, {}", node.get_node_id(), node.get_type())
        }

        println!("Edges:");
        for edge in self.get_edges(){
            println!("\tSource: {}, Target: {}", edge.get_source_node_id(), edge.get_target_node_id())
        }
    }
}