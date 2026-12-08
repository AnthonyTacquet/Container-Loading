use crate::globals::map::coordinate::Coordinate;
use crate::globals::map::discharge::Discharge;
#[derive(Debug)]
pub struct Dispatch {
    id: usize,
    bl_coords: Coordinate,
    tr_coords: Coordinate,
    discharge_zones: Vec<Discharge>,
}

impl Dispatch {
    pub fn new(id: usize, bl_coords: Coordinate, tr_coords: Coordinate) -> Self {
        Dispatch { id, bl_coords, tr_coords, discharge_zones: Vec::new() }
    }

    pub fn add_discharge_zone(&mut self, zone: Discharge) {
        self.discharge_zones.push(zone);
    }

    pub fn get_discharge_zones(&self) -> &Vec<Discharge> {
        &self.discharge_zones
    }

    pub fn get_bl_coords(&self) -> &Coordinate {
        &self.bl_coords
    }

    pub fn get_tr_coords(&self) -> &Coordinate {
        &self.tr_coords
    }

    pub fn get_id(&self) -> usize {
        self.id
    }
}

