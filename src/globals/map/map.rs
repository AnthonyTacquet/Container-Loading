use crate::globals::map::dispatch::Dispatch;
use crate::globals::map::storage::StorageUnit;
use crate::globals::map::carrier::Carrier;

pub struct Map{
    length: i32,
    width: i32,

    cranes: Vec<Dispatch>,
    storages: Vec<StorageUnit>,
    carriers: Vec<Carrier>,
}

impl Map{
    pub fn new() -> Map {
        Map{ length: 0, width: 0, cranes: Vec::new(), storages: Vec::new(), carriers: Vec::new() }
    }
    fn with_size(length: i32, width: i32) -> Map{
        Map{ length, width, cranes: Vec::new(), storages: Vec::new(), carriers: Vec::new() }
    }
}