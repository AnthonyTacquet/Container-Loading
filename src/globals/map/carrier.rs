use std::collections::VecDeque;
use crate::globals::map::coordinate::Coordinate;
use crate::globals::orientation::Orientation;

#[derive(Clone)]
pub struct Carrier {
    id: usize,
    assignment: usize,
    bl_coords: Coordinate,
    orientation: Orientation,
    current_node_position: usize,
    container_id: Option<usize>,
    path: VecDeque<usize>
}

impl Carrier {
    pub fn new(id: usize, assignment: usize, bl_coords: Coordinate) -> Self {
        Carrier { id, assignment, bl_coords, orientation: Orientation::South, current_node_position: 0, container_id: None, path: VecDeque::new() }
    }
    
    pub fn get_coords(&self) -> &Coordinate {
        &self.bl_coords
    }

    pub fn get_central_coordinates(&self) -> Coordinate {
        Coordinate::new(self.bl_coords.get_x() + 2, self.bl_coords.get_y() + 4)
    }
    
    pub fn get_id(&self) -> usize {
        self.id
    }

    pub fn get_assignment(&self) -> usize {
        self.assignment
    }
    
    pub fn get_orientation(&self) -> Orientation {
        self.orientation
    }
    
    pub fn get_current_node_position(&self) -> usize {
        self.current_node_position
    }
    
    pub fn set_current_node_position(&mut self, position: usize) {
        self.current_node_position = position;
    }
    
    pub fn set_orientation(&mut self, orientation: Orientation) {
        self.orientation = orientation;
    }
    
    pub fn get_container_id(&self) -> Option<usize> {
        self.container_id
    }
    
    pub fn set_container_id(&mut self, container_id: Option<usize>) {
        self.container_id = container_id;
    }

    pub fn pop_from_path(&mut self) -> Option<usize> {
        self.path.pop_front()
    }

    pub fn peek_from_path(&self) -> Option<usize> {
        self.path.front().copied()
    }

    pub fn path_length(&self) -> usize {
        self.path.len()
    }

    pub fn set_path(&mut self, path: VecDeque<usize>) {
        self.path = path;
    }
}