use crate::globals::demands::operation::Operation;

#[derive(Debug)]
pub struct Ship {
    id: i32,
    operations: Vec<Operation>,
}

impl Ship {
    pub fn new(id: i32) -> Self {
        Ship{id, operations: Vec::new()}
    }

    pub fn set_operations(&mut self, operations: Vec<Operation>) {
        self.operations = operations;
    }

    pub fn get_operations(&self) -> &Vec<Operation> {
        &self.operations
    }
}