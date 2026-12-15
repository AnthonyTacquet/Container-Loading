use std::fmt;

use crate::globals::map::coordinate::Coordinate;


#[derive(Debug)]
#[derive(Clone)]
#[derive(Copy)]
pub enum NodeType {
    Storage { id: usize },
    DispatchZone { id: usize, crane: usize },
    Crossing,
    WaitZone,
}


impl fmt::Display for NodeType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            NodeType::Storage { .. } => write!(f, "Storage"),
            NodeType::DispatchZone { .. } => write!(f, "DispatchZone"),
            NodeType::Crossing => write!(f, "Crossing"),
            NodeType::WaitZone => write!(f, "WaitZone"),
        }
    }
}

enum NodeState {
    Locked { by_id: usize},
    Unlocked,
}

#[derive(Clone)]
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

    pub fn set_node_id(&mut self, node_id: usize) {
        self.node_id = node_id;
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