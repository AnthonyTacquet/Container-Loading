use crate::globals::map::container::Container;
use crate::globals::map::coordinate::Coordinate;
pub struct StorageUnit {
    // is always a 2x4
    id: usize,
    bl_coords: Coordinate,
    containers: Vec<Container>,
}

impl StorageUnit {
    pub fn new(id: usize, bl_coords: Coordinate) -> Self {
        StorageUnit { id, bl_coords, containers: Vec::new() }
    }

    pub fn add(&mut self, container: Container) -> Result<(), String> {
        if self.containers.len() == 2 {
            return Err("Storage section cannot have more than 2 containers stacked".to_string());
        }
        self.containers.push(container);

        Ok(())
    }

    pub fn get_id(&self) -> usize {
        self.id
    }

    pub fn get_coords(&self) -> &Coordinate {
        &self.bl_coords
    }
    
    pub fn get_containers(&self) -> &Vec<Container> {
        &self.containers
    }
}