use crate::globals::map::coordinate::Coordinate;
pub struct StorageUnit {
    // is always a 2x4
    id: i32,
    bl_coords: Coordinate,
}

impl StorageUnit {
    fn new(id: i32, bl_coords: Coordinate) -> Self {
        StorageUnit { id, bl_coords }
    }
}