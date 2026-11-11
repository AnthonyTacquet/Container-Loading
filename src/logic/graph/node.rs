use std::fmt;

use crate::globals::map::coordinate::Coordinate;


pub enum NodeType {
    Storage { id: usize },
    DispatchZone { id: usize },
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
    coords: Coordinate,
    // For shortest path
    distance: i32,
    pi: Option<usize>,
}

impl Node {
    pub fn new(node_id: usize, node_type: NodeType, coords: Coordinate) -> Node {
        Node { node_id, node_type, coords, distance: 0, pi: None }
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

    pub fn get_distance(&self) -> i32 {
        self.distance
    }

    pub fn get_pi(&self) -> Option<usize> {
        self.pi
    }

    pub fn set_pi(&mut self, pi: Option<usize>) {
        self.pi = pi;
    }

    pub fn set_distance(&mut self, distance: i32) {
        self.distance = distance;
    }
}