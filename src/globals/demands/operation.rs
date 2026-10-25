#[derive(Debug)]
pub enum Operation {
    Unload { discharge_id: i32, container_id: i32, storage_id: i32},
    Load { container_id: i32, discharge_id: i32 },
}