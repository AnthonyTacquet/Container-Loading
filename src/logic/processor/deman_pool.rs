use std::collections::{BTreeMap, VecDeque};
use std::time::Duration;
use crate::globals::demands::operation::Operation;
use crate::globals::demands::ship::Ship;
use crate::logic::graph::graph::Graph;
use crate::logic::graph::graph_translator::GraphTranslation;
use crate::logic::processor::deman_pool::SubOperation::Wait;

#[derive(Clone)]
pub enum SubOperation {
    DriveAndPickUp { destination_node: Option<usize>, container_id: usize },
    DriveAndDropOff { destination_node: usize, container_id: usize },
    VisitWaitingZone,
    Wait { timeout: i32 },
}

pub struct DemandPool<'a> {
    crane_id: usize,
    operations: VecDeque<&'a Operation>,
    ships: VecDeque<&'a Ship>,
    assigned_operation: BTreeMap<usize, VecDeque<SubOperation>>,
    graph_translation: &'a GraphTranslation<'a>
}

impl<'a> DemandPool<'a> {
    pub fn new(crane_id: usize, ships: &'a Vec<Ship>, graph_translation: &'a GraphTranslation<'a>) -> Self {
        DemandPool {
            crane_id,
            ships: ships.iter().collect(),
            operations: VecDeque::new(),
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

    fn try_enter_new_shipment(&mut self) -> bool {
        if self.assigned_operation.is_empty() {
            let ship = self.ships.pop_front();

            if let Some(ship) = ship {
                for op in ship.get_operations() {
                    self.operations.push_back(op);
                }
            }
            
            // If no ships also return true
            return true
        }

        false
    }

    // Set a new Operation for the carrier or none if no operation left
    fn get_new_assignment(&mut self, carrier_id: usize) {
        if self.operations.is_empty()  {
            // entering new shimpment fails, then wait

            if !self.try_enter_new_shipment() {
                let mut sub_operations = VecDeque::new();
                sub_operations.push_back(SubOperation::VisitWaitingZone);
                sub_operations.push_back(SubOperation::Wait { timeout: 10 });
                self.assigned_operation.insert(carrier_id, sub_operations);
            }
        }

        let o_operation = self.operations.pop_front();

        if let Some(operation) = o_operation {
            let sub_operations = self.graph_translation.translate_operation(&operation, self.crane_id);

            self.assigned_operation.insert(carrier_id, sub_operations);
            return;
        }

        self.assigned_operation.remove(&carrier_id);
    }

}
