use crate::globals::map::coordinate::Coordinate;

#[derive(Debug)]
pub struct Discharge {
    // is always 4x2
    id: usize,
    bl_coords: Coordinate,
}

impl Discharge {
    pub fn new(id: usize, bl_coords: Coordinate) -> Self {
        Discharge { id, bl_coords }
    }

    pub fn get_id(&self) -> usize {
        self.id
    }

    pub fn get_coords(&self) -> &Coordinate {
        &self.bl_coords
    }
}