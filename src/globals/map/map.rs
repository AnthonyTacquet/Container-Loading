use crate::globals::demands::demand::Demand;
use crate::globals::map::dispatch::Dispatch;
use crate::globals::map::storage::StorageUnit;
use crate::globals::map::carrier::Carrier;

pub struct Map{
    length: i32,
    width: i32,

    cranes: Vec<Dispatch>,
    storages: Vec<StorageUnit>,
    carriers: Vec<Carrier>,
    demands: Vec<Demand>,
}

impl Map{
    pub fn new() -> Map {
        Map{ length: 0, width: 0, cranes: Vec::new(), storages: Vec::new(), carriers: Vec::new(), demands: Vec::new() }
    }
    pub fn with_size(length: i32, width: i32) -> Map{
        Map{ length, width, cranes: Vec::new(), storages: Vec::new(), carriers: Vec::new(), demands: Vec::new() }
    }

    pub fn set_size(&mut self, length: i32, width: i32){
        self.length = length;
        self.width = width;
    }
    
    pub fn set_cranes(&mut self, cranes: Vec<Dispatch>){
        self.cranes = cranes;
    }

    pub fn get_cranes(&self) -> &Vec<Dispatch> {
        &self.cranes
    }

    pub fn set_storages(&mut self, storages: Vec<StorageUnit>){
        self.storages = storages;
    }

    pub fn get_storages(&self) -> &Vec<StorageUnit> {
        &self.storages
    }

    pub fn get_storages_mut(&mut self) -> &mut Vec<StorageUnit> {
        &mut self.storages
    }

    pub fn set_carriers(&mut self, carriers: Vec<Carrier>){
        self.carriers = carriers;
    }

    pub fn get_carriers(&self) -> &Vec<Carrier> {
        &self.carriers
    }

    pub fn take_carriers(&mut self) -> Vec<Carrier> {
        std::mem::take(&mut self.carriers)
    }

    pub fn set_demands(&mut self, demands: Vec<Demand>){
        self.demands = demands;
    }

    pub fn get_demands(&self) -> &Vec<Demand>{
        &self.demands
    }

    pub fn take_dispatches(&mut self) -> Vec<Dispatch>{
        std::mem::take(&mut self.cranes)
    }
}