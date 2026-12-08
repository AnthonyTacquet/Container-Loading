use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};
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
    operation_id_window: (usize, usize), // Lowest active operation, highest active operation
    assigned_operation_id: HashMap<usize, usize>, // Carrier id, mapped to current operation
    graph_translation: &'a GraphTranslation<'a>,
    pending_pickups: BTreeSet<usize>,
}

impl<'a> DemandPool<'a> {
    pub fn new(crane_id: usize, ships: &'a Vec<Ship>, graph_translation: &'a GraphTranslation<'a>) -> Self {
        DemandPool {
            crane_id,
            operation_id_window: (1, 0),
            assigned_operation_id: HashMap::new(),
            ships: ships.iter().collect(),
            operations: VecDeque::new(),
            assigned_operation: BTreeMap::new(),
            pending_pickups: BTreeSet::new(),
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
            if self.assigned_operation_id.remove(&carrier_id).is_some() {
                self.operation_id_window.0 += 1;
            }
            self.get_new_assignment(carrier_id);
        }
    }

    // Returns falls if the current operation is preceded by another operation that has not finished yet
    pub fn can_finish_current_operation(&self, carrier_id: usize) -> bool {
        let Some(current) = self.assigned_operation_id.get(&carrier_id) else {
            return true;
        };

        let lowest = self.assigned_operation_id.values().min().unwrap();

        // true = must wait, because a lower operation is still in flight
        current == lowest
    }

    pub fn push_front_current_operation(&mut self, carrier_id: usize, operation: SubOperation) {
        self.assigned_operation.get_mut(&carrier_id).unwrap().push_front(operation);
    }

    pub fn is_last_sub_operation(&self, carrier_id: usize) -> bool {
        self.assigned_operation.get(&carrier_id).map_or(false, |q| {
            q.iter()
                .filter(|s| matches!(s, SubOperation::DriveAndPickUp { .. } | SubOperation::DriveAndDropOff { .. }))
                .count() == 1
        })
    }

    fn try_enter_new_shipment(&mut self) -> bool {
        if self.assigned_operation_id.is_empty() {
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
                return;
            }
        }

        let o_operation = self.operations.pop_front();

        if let Some(operation) = o_operation {
            let sub_operations = self.graph_translation.translate_operation(&operation, self.crane_id);

            self.assigned_operation.insert(carrier_id, sub_operations);

            // Set assignment ids
            self.operation_id_window.1 = self.operation_id_window.1 + 1;
            self.assigned_operation_id.insert(carrier_id, self.operation_id_window.1);

            if matches!(operation, Operation::Unload { .. }) {
                self.pending_pickups.insert(self.operation_id_window.1);
            }

            return;
        }

        self.assigned_operation.remove(&carrier_id);
    }

    pub fn is_pickup_turn(&self, carrier_id: usize) -> bool {
        match self.assigned_operation_id.get(&carrier_id) {
            Some(id) => self.pending_pickups.first() == Some(id),
            None => true,
        }
    }

    pub fn finish_pickup(&mut self, carrier_id: usize) {
        if let Some(id) = self.assigned_operation_id.get(&carrier_id) {
            self.pending_pickups.remove(id);
        }
    }

}
