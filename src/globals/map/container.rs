pub struct Container {
    id: usize,
    storage_id: usize,
}

impl Container {
    pub fn new(id: usize, storage_id: usize) -> Self {
        Self { id, storage_id }
    }

    pub fn get_id(&self) -> usize {
        self.id
    }
}