use std::collections::{BTreeMap, VecDeque};

use crate::globals::demands::operation::Operation;
use crate::logic::graph::graph::Graph;
use crate::logic::graph::graph_translator::GraphTranslation;

#[derive(Clone)]
pub enum SubOperation {
    DriveAndPickUp { destination_node: Option<usize>, container_id: usize },
    DriveAndDropOff { destination_node: usize, container_id: usize },
    VisitWaitingZone,
}

pub struct DemandPool<'a> {
    crane_id: usize,
    operations: VecDeque<&'a Operation>,
    assigned_operation: BTreeMap<usize, VecDeque<SubOperation>>,
    graph_translation: &'a GraphTranslation<'a>
}

impl<'a> DemandPool<'a> {
    pub fn new(crane_id: usize, operations: Vec<&'a Operation>, graph_translation: &'a GraphTranslation<'a>) -> Self {
        DemandPool {
            crane_id,
            operations: operations.into(),
            assigned_operation: BTreeMap::new(),
            graph_translation
        }
    }

    // Gets current operation, if None then no more operations for this carrier
    pub fn get_current_operation(&mut self, carrier_id: usize) -> Option<&SubOperation> {
        if !self.assigned_operation.contains_key(&carrier_id) {
            self.get_new_assignment(carrier_id);
        }
        self.assigned_operation.get(&carrier_id)?.front()
    }

    // Removes the current operation and load a new one
    pub fn pop_current_operation(&mut self, carrier_id: usize) {
        self.assigned_operation.get_mut(&carrier_id).unwrap().pop_front();

        if self.assigned_operation.get(&carrier_id).unwrap().is_empty() {
            self.get_new_assignment(carrier_id);
        }
    }

    // Set a new Operation for the carrier or none if no operation left
    fn get_new_assignment(&mut self, carrier_id: usize) {
        let o_operation = self.operations.pop_front();

        if let Some(operation) = o_operation {
            let sub_operations = self.graph_translation.translate_operation(&operation, self.crane_id);

            self.assigned_operation.insert(carrier_id, sub_operations);
            return;
        }

        self.assigned_operation.remove(&carrier_id);
    }

}
