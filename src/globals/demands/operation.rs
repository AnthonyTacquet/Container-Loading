#[derive(Debug)]
pub enum Operation {
    Unload { discharge_id: usize, container_id: usize, storage_id: usize },
    Load { container_id: usize, discharge_id: usize },
}