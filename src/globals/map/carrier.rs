use crate::globals::map::coordinate::Coordinate;

pub struct Carrier {
    id: i32,
    assignment: i32,
    bl_coords: Coordinate,
}

impl Carrier {
    pub fn new(id: i32, assignment: i32, bl_coords: Coordinate) -> Self {
        Carrier { id, assignment, bl_coords }
    }
}