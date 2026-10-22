use crate::globals::map::coordinate::Coordinate;

pub struct Crossing{
    id: i32,
    coords: Coordinate,
}

impl Crossing{
    fn new(id: i32, coords: Coordinate) -> Crossing{
        Crossing{ id, coords }
    }
}