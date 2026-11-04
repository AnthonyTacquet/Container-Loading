use std::fmt;

use crate::globals::map::coordinate::Coordinate;


pub enum NodeType {
    Storage { id: i32 },
    DispatchZone { id: i32},
    Crossing,
}


impl fmt::Display for NodeType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if matches!(*self, NodeType::Storage { .. }) {
            write!(f, "Storage")
        } else if matches!(*self, NodeType::DispatchZone { .. }) {
            write!(f, "DispatchZone")
        } else if matches!(*self, NodeType::Crossing) {
            write!(f, "Crossing")
        } else { unreachable!() }
    }
}

enum NodeState {
    Wait,
    Go
}

pub struct Node {
    node_id: usize,
    node_type: NodeType,
    edges: Vec<usize>, // Index in the edges vector in graph
    coords: Coordinate
}

impl Node {
    pub fn new(node_id: usize, node_type: NodeType, coords: Coordinate) -> Node {
        Node { node_id, node_type, edges: Vec::new(), coords }
    }

    pub fn get_node_id(&self) -> usize {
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