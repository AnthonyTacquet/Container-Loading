pub struct Container {
    id: i32,
    storage_id: i32,
}

impl Container {
    pub fn new(id: i32, storage_id: i32) -> Self {
        Self { id, storage_id }
    }
}