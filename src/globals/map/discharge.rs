use crate::globals::map::coordinate::Coordinate;

#[derive(Debug)]
pub struct Discharge {
    // is always 4x2
    id: i32,
    bl_coords: Coordinate,
}

impl Discharge {
    pub fn new(id: i32, bl_coords: Coordinate) -> Self {
        Discharge { id, bl_coords }
    }

    pub fn get_id(&self) -> i32 {
        self.id
    }

    pub fn get_coords(&self) -> &Coordinate {
        &self.bl_coords
    }
}