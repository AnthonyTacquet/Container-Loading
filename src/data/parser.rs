use crate::globals::map::carrier::Carrier;
use crate::globals::map::container::Container;
use crate::globals::map::coordinate::Coordinate;
use crate::globals::map::discharge::Discharge;
use crate::globals::map::dispatch::Dispatch;
use crate::globals::map::map::Map;
use crate::globals::map::storage::StorageUnit;

pub struct Parser {}

impl Parser {
    pub fn crane_section(map: &mut Map, input: &[String]) {
        // Create all given dispatch zones
        let mut cranes= Vec::new();

        for i in 0..input.len() {
            let crane: Vec<i32> = input[i]
                .split_whitespace()
                .map(|x| x.parse::<i32>().unwrap())
                .collect();

            let bl_coords = Coordinate::new(crane[1], crane[2]);
            let tr_coords = Coordinate::new(crane[3], crane[4]);
            let mut dispatch = Dispatch::new(crane[0], bl_coords, tr_coords);

            let count = crane[5] as usize;
            // Add each discharge zone to a dispatch zone (dispatch zone controlled by a crane)
            for x in 0..count {
                let base: usize= 6 + x * 3;
                let id = crane[base];
                let x = crane[base + 1];
                let y = crane[base + 2];
                let coords = Coordinate::new(x, y);

                dispatch.add_discharge_zone(Discharge::new(id, coords))
            }

            cranes.push(dispatch);
        }
        map.set_cranes(cranes)
    }


    pub fn storage_section(map: &mut Map, input: &[String]) {
        let mut storage_units= Vec::new();

        for i in 0..input.len() {
            let storage_unit: Vec<i32> = input[i]
                .split_whitespace()
                .map(|x| x.parse::<i32>().unwrap())
                .collect();

            let bl_coords = Coordinate::new(storage_unit[1], storage_unit[2]);
            let unit = StorageUnit::new(storage_unit[0], bl_coords);
            storage_units.push(unit);
        }

        map.set_storages(storage_units);
    }

    pub fn carrier_section(map: &mut Map, input: &[String]) {
        let mut carriers = Vec::new();

        for i in 0..input.len() {
            let carrier: Vec<i32> = input[i]
                .split_whitespace()
                .map(|x| x.parse::<i32>().unwrap())
                .collect();

            let id = carrier[0];
            let assignment = carrier[1];
            let bl_coords = Coordinate::new(carrier[2], carrier[3]);

            let unit = Carrier::new(id, assignment, bl_coords);
            carriers.push(unit);
        }

        map.set_carriers(carriers);
    }

    pub fn container_section(map: &mut Map, input: &[String]) -> Result<(), String> {
        for i in 0..input.len() {
            let container: Vec<i32> = input[i]
                .split_whitespace()
                .map(|x| x.parse::<i32>().unwrap())
                .collect();

            let id = container[0];
            let storage_id = container[1];

            let unit = Container::new(id, storage_id);

            // Add container to storage section
            let storage = map
                .get_storages_mut()
                .iter_mut()
                .find(|item| item.get_id() == storage_id)
                .ok_or_else(|| format!("storage {storage_id} not found"))?;

            storage.add(unit)?;
        }

        Ok(())
    }
}