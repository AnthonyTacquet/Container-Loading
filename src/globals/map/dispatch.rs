use crate::globals::map::coordinate::Coordinate;
use crate::globals::map::discharge::Discharge;
#[derive(Debug)]
pub struct Dispatch {
    id: i32,
    bl_coords: Coordinate,
    tr_coords: Coordinate,
    discharge_zones: Vec<Discharge>,
}

impl Dispatch {
    pub fn new(id: i32, bl_coords: Coordinate, tr_coords: Coordinate) -> Self {
        Dispatch { id, bl_coords, tr_coords, discharge_zones: Vec::new() }
    }

    pub fn add_discharge_zone(&mut self, zone: Discharge) {
        self.discharge_zones.push(zone);
    }

    pub fn get_discharge_zones(&self) -> &Vec<Discharge> {
        &self.discharge_zones
    }
}

