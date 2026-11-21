use crate::globals::demands::operation::Operation;
use crate::globals::map::map::Map;
use crate::globals::orientation::{turn_orientation, Orientation, orientation_to_axis_direction};
use crate::logic::graph::graph::Graph;
use crate::logic::graph::traversal::Traversal;
use crate::logic::processor::task::{Task, TaskType};
use std::fmt;
use crate::globals::map::carrier::Carrier;

pub struct TaskManager<'a> {
    operations: Vec<&'a Operation>,
    traversal: Traversal<'a>,
    tasks: Vec<Task>,
    current_time: i32,
}

impl<'a> TaskManager<'a> {
    pub fn new(operations: Vec<&'a Operation>, graph: &'a mut Graph, carrier: &'a Carrier) -> Self {
        TaskManager {
            operations,
            traversal: Traversal::new(graph, carrier),
            tasks: Vec::new(),
            current_time: 0,
        }
    }

    pub fn generate_tasks_and_process(&mut self) {
        let mut previous_operation: Option<&Operation> = None;
        for i in 0..self.operations.len() {
            let operation = self.operations[i];
            self.generate_task(operation, previous_operation);
            previous_operation = Some(&operation);
        }

        // Move out of the dispatch zone, just to node 0 TODO: make it more robust
        self.visit_waiting_node()
    }

    fn generate_task(&mut self, operation: &Operation, previous_operation: Option<&Operation>) {
        // When had to load onto dispatch and now have to unload, first visit waiting node
        if let Some(previous_operation) = previous_operation {
            if matches!(previous_operation, Operation::Load { .. }) && matches!(operation, Operation::Unload { .. }) {
                self.visit_waiting_node()
            }
        }

        if let Operation::Unload { discharge_id, container_id, storage_id } = operation {
            self.traverse(self.traversal.translate_discharge_to_node(*discharge_id));
            self.load(*container_id, false);
            self.traverse(self.traversal.translate_storage_to_node(*storage_id));
            self.unload(true);
        }
        if let Operation::Load { container_id, discharge_id } = operation {
            self.traverse(self.traversal.translate_container_to_node(*container_id));
            self.load(*container_id, true);
            self.traverse(self.traversal.translate_discharge_to_node(*discharge_id));
            self.unload(false);
        }
    }
    fn visit_waiting_node(&mut self) {
        // Get closest waiting node
        let node_id = self.traversal.get_waiting_node();

        // traverse
        self.traverse(node_id)
    }

    fn traverse(&mut self, destination: usize) {
        self.traversal.solve(destination);

        // Each iteration is one node-to-node movement; ends when current has no parent
        while let Some(parent) = self.traversal.get_parent() {
            let path_dir = self.traversal.get_next_path_direction().unwrap();
            let car_dir = *self.traversal.get_carrier_direction();

            let direction = self.turn_from_to_and_move_direction(car_dir, path_dir);

            let distance = self.traversal.get_absolute_distance();
            self.tasks.push(Task::new(self.current_time, TaskType::Move { units: distance * direction }));
            self.current_time += distance;

            // If direction is -1, the carrier did not move direction but instead drove backwards
            if direction == -1 {
                self.traversal.advance(car_dir);
            } else {
                self.traversal.advance(path_dir);
            }
        }
    }

    fn load(&mut self, container_id: usize, from_storage: bool) {
        self.tasks.push(Task::new(self.current_time, TaskType::Load));
        self.traversal.load(container_id, from_storage).unwrap();
        self.current_time += 1;
    }

    fn unload(&mut self, at_storage_unit: bool) {
        self.tasks.push(Task::new(self.current_time, TaskType::Unload));
        self.traversal.unload(at_storage_unit).unwrap();
        self.current_time += 1;
    }

    fn turn_from_to_and_move_direction(&mut self, from: Orientation, to: Orientation) -> i32 {
        // Same orientation return 1
        if from == to {
            return 1;
        }

        // Same direction but not the same orientation, return -1
        if orientation_to_axis_direction(from) == orientation_to_axis_direction(to) {
            return -1;
        }

        self.tasks.push(Task::new(
            self.current_time,
            TaskType::Face { orientation: to },
        ));
        self.current_time += 1;

        1
    }

    pub fn get_tasks(&self) -> &Vec<Task> {
        &self.tasks
    }
}

impl fmt::Debug for TaskManager<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Tasks:")?;
        for task in &self.tasks {
            writeln!(f, "  {:?}", task)?;
        }
        Ok(())
    }
}