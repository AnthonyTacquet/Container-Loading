use crate::globals::map::coordinate::Coordinate;

pub enum NodeType {
    Storage { id: i32 },
    DispatchZone { id: i32},
    Crossing,
}

enum NodeState {
    Wait,
    Go
}

pub struct Node {
    node_id: i32,
    node_type: NodeType,
    edges: Vec<usize>, // Index in the edges vector in graph
    coords: Coordinate
}

impl Node {
    pub fn new(node_id: i32, node_type: NodeType, coords: Coordinate) -> Node {
        Node { node_id, node_type, edges: Vec::new(), coords }
    }

    pub fn get_node_id(&self) -> i32 {
        self.node_id
    }

    pub fn get_type(&self) -> &NodeType {
        &self.node_type
    }

    pub fn set_coords(&mut self, coords: Coordinate) {
        self.coords = coords;
    }
    pub fn get_coords(&self) -> &Coordinate {
        &self.coords
    }

    pub fn add_edge(&mut self, edge_index: usize) {
        self.edges.push(edge_index);
    }
}