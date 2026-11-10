use crate::globals::demands::operation::Operation;
use crate::globals::map::map::Map;
use crate::globals::orientation::{turn_orientation, Orientation};
use crate::logic::graph::graph::Graph;
use crate::logic::graph::traversal::Traversal;
use crate::logic::processor::task::{Task, TaskType};
use std::fmt;

pub struct TaskManager<'a> {
    operations: &'a Vec<Operation>,
    traversal: Traversal<'a>,
    tasks: Vec<Task>,
    current_time: i32,
}

impl<'a> TaskManager<'a> {
    pub fn new(operations: &'a Vec<Operation>, graph: &'a mut Graph, map: &'a Map) -> Self {
        TaskManager {
            operations,
            traversal: Traversal::new(graph, map.get_carriers().get(0).unwrap()),
            tasks: Vec::new(),
            current_time: 0,
        }
    }

    pub fn generate_tasks_and_process(&mut self) {
        let operations = self.operations; // &'a Vec is Copy, so no borrow of self
        for operation in operations {
            println!("OP");
            self.generate_task(operation);
        }
    }

    fn generate_task(&mut self, operation: &Operation) {
        if let Operation::Unload { discharge_id, container_id, storage_id } = operation {
            self.traverse(self.traversal.translate_discharge_to_node(*discharge_id));
            self.load(*container_id);
            self.traverse(self.traversal.translate_storage_to_node(*storage_id));
            self.unload(*container_id);
        } else {
            // TODO: other operations
        }
    }

    fn traverse(&mut self, destination: usize) {
        self.traversal.solve(destination);

        if self.traversal.get_parent().is_none(){
            println!("PARENT IS NONE")
        }

        // Each iteration is one node-to-node movement; ends when current has no parent
        while let Some(parent) = self.traversal.get_parent() {
            println!("TRAV {}, {}", destination, parent.get_node_id());
            let path_dir = self.traversal.get_next_path_direction().unwrap();
            let car_dir = *self.traversal.get_carrier_direction();
            self.turn_from_to(car_dir, path_dir);

            let distance = self.traversal.get_absolute_distance();
            self.current_time += distance;

            self.tasks.push(Task::new(self.current_time, TaskType::Move { units: distance }));

            self.traversal.advance(path_dir);
        }
    }

    fn load(&mut self, _container_id: usize) {
        // TODO: push a load task
        println!("load");
    }

    fn unload(&mut self, _container_id: usize) {
        // TODO: push an unload task
        println!("unload");
    }

    fn turn_from_to(&mut self, from: Orientation, to: Orientation) {
        if from == to {
            return;
        }

        // Count clockwise turns needed (false = clockwise, as in your original)
        let mut cw = 0;
        let mut tmp = from;
        while tmp != to {
            tmp = turn_orientation(tmp, false).unwrap();
            cw += 1;
        }

        // 3 clockwise turns == 1 counter-clockwise turn
        let (steps, left) = if cw > 2 { (4 - cw, true) } else { (cw, false) };

        let mut facing = from;
        for _ in 0..steps {
            facing = turn_orientation(facing, left).unwrap();
            self.current_time += 1;
            self.tasks.push(Task::new(
                self.current_time,
                TaskType::Face { orientation: facing },
            ));
        }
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