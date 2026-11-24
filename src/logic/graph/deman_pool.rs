use std::collections::{BTreeMap, VecDeque};

use crate::globals::demands::operation::Operation;
use crate::logic::graph::graph_translator::GraphTranslation;
use crate::logic::processor::task::Task;

pub enum SubOperation {
    DriveAndPickUp { destination_node: usize },
    DriveAndDropOff { destination_node: usize },
}

pub struct DemandPool<'a> {
    operations: VecDeque<&'a Operation>,
    assigned_operation: BTreeMap<usize, VecDeque<SubOperation>>,
    graph_translation: &'a GraphTranslation<'a>
}

impl<'a> DemandPool<'a> {
    pub fn new(operations: Vec<&'a Operation>, graph_translation: &'a GraphTranslation<'a>) -> Self {
        DemandPool {
            operations: operations.into(),
            assigned_operation: BTreeMap::new(),
            graph_translation
        }
    }

    // Gets current operation, if None then no more operations for this carrier
    pub fn get_current_operation(&self, carrier_id: usize) -> Option<&'a Operation> {
        self.assigned_operation.get(&carrier_id).copied()
    }

    // Set a new Operation for the carrier or none if no operation left
    pub fn get_new_assignment(&mut self, carrier_id: usize) {
        let o_operation = self.operations.pop_front();

        if let Some(operation) = o_operation {
            self.assigned_operation.insert(carrier_id, operation);
            return;
        }

        self.assigned_operation.remove(&carrier_id);
    }

}
