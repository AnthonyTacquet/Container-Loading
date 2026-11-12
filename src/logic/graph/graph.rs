use std::collections::HashMap;
use crate::logic::graph::edge::Edge;
use crate::logic::graph::node::Node;

pub struct Graph {
    next_id: usize,
    nodes: Vec<Node>,
    edges: Vec<Edge>,
    adjacencies: Vec<Vec<usize>>,
    container_mapping: HashMap<usize, Vec<usize>>, // Storage Unit id linked to a vector Container ids
}

impl Graph {
    pub fn new() -> Graph {
        Graph { next_id: 0, nodes: Vec::new(), edges: Vec::new(), adjacencies: Vec::new(), container_mapping: HashMap::new() }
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

    pub fn get_nodes_mut(&mut self) -> Vec<&mut Node> {
        self.nodes.iter_mut().collect()
    }
    
    pub fn get_node_mut(&mut self, node: usize) -> Option<&mut Node> {
        self.nodes.get_mut(node)
    }

    pub fn add_edge(&mut self, edge: Edge) {
        let node1 = edge.get_target_node_id();
        let node2 = edge.get_source_node_id();

        // Make sure there is a vector
        while self.adjacencies.get(node1).is_none() || self.adjacencies.get(node2).is_none() {
            self.adjacencies.push(Vec::new());
        };

        self.adjacencies.get_mut(node1).unwrap().push(node2);
        self.adjacencies.get_mut(node2).unwrap().push(node1);

        self.edges.push(edge);
    }

    pub fn get_edge(&self, node_1: usize, node_2: usize) -> Option<&Edge> {
        self.edges.iter().find(|e| {
            let (s, t) = (e.get_source_node_id(), e.get_target_node_id());
            (s == node_1 && t == node_2) || (s == node_2 && t == node_1)
        })
    }

    pub fn get_edges(&self) -> Vec<&Edge> {
        self.edges.iter().collect()
    }

    pub fn get_weight(&self, u: usize, v: usize) -> i32 {
        let edge = self.edges
            .iter()
            .find(|e| (e.get_source_node_id() == u && e.get_target_node_id() == v) || (e.get_target_node_id() == u && e.get_source_node_id() == v));

        if edge.is_none() {
            i32::MAX
        } else {
            edge.unwrap().get_weight()
        }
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

    pub fn get_adjacency(&self, node_id: usize) -> &Vec<usize> {
        &self.adjacencies[node_id]
    }

    pub fn add_container_to_storage(&mut self, storage_id: usize, container_id: usize) {
        self.container_mapping
            .entry(storage_id)
            .or_default()
            .push(container_id);
    }

    pub fn remove_container_from_storage(&mut self, storage_id: usize, container_id: usize) {
        let index = self.container_mapping
            .entry(storage_id)
            .or_default()
            .iter()
            .position(|&x| x == container_id);

        self.container_mapping
            .entry(storage_id)
            .or_default()
            .remove(index.unwrap());
    }

    pub fn get_container_mapping(&self) -> &HashMap<usize, Vec<usize>> {
        &self.container_mapping
    }
}