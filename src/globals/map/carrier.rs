use crate::globals::map::coordinate::Coordinate;
use crate::globals::orientation::Orientation;

pub struct Carrier {
    id: usize,
    assignment: i32,
    bl_coords: Coordinate,
}

impl Carrier {
    pub fn new(id: usize, assignment: i32, bl_coords: Coordinate) -> Self {
        Carrier { id, assignment, bl_coords }
    }
    
    pub fn get_coords(&self) -> &Coordinate {
        &self.bl_coords
    }
}