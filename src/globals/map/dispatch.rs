use crate::globals::map::coordinate::Coordinate;

pub struct Dispatch {
    id: i32,
    bl_coords: Coordinate,
    tr_coords: Coordinate,
    discharge_zones: Vec<Dispatch>,
}

impl Dispatch {
    fn new(id: i32, bl_coords: Coordinate, tr_coords: Coordinate) -> Self {
        Dispatch { id, bl_coords, tr_coords, discharge_zones: Vec::new() }
    }
}