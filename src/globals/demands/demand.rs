use crate::globals::demands::ship::Ship;

#[derive(Debug)]
pub struct Demand {
    id: usize,
    ship_count: i32,
    ships: Vec<Ship>,
}

impl Demand {
    pub fn new(id: usize, ship_count: i32) -> Self {
        Demand{id, ship_count, ships: Vec::new()}
    }

    pub fn add_ship(&mut self, ship: Ship) {
        self.ships.push(ship);
    }
    pub fn get_ships(&self) -> &Vec<Ship> {
        &self.ships
    }

    pub fn get_id(&self) -> usize {
        self.id
    }
}