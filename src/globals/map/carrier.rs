use crate::globals::map::coordinate::Coordinate;
use crate::globals::orientation::Orientation;

pub struct Carrier {
    id: usize,
    assignment: usize,
    bl_coords: Coordinate,
}

impl Carrier {
    pub fn new(id: usize, assignment: usize, bl_coords: Coordinate) -> Self {
        Carrier { id, assignment, bl_coords }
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
}