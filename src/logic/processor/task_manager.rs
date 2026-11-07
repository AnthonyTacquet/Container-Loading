use crate::globals::demands::operation::Operation;
use crate::globals::map::map::Map;
use crate::logic::graph::graph::Graph;
use crate::logic::graph::traversal::Traversal;
use crate::logic::processor::task::Task;

pub struct TaskManager<'a> {
    operations: &'a Vec<Operation>,
    traversal: Traversal<'a>,
    tasks: Vec<Task>,
}

impl<'a> TaskManager<'a> {

    pub fn new(&self, operations: &'a Vec<Operation>, graph: &'a mut Graph, map: &'a Map) -> Self {
        TaskManager {
            operations,
            traversal: Traversal::new(graph, map.get_carriers().get(0).unwrap()),
            tasks: Vec::new(),
        }
    }
    pub fn generate_tasks_and_process(&self) {
        for operation in self.operations {

        }
    }

    fn generate_task(&mut self, operation: &Operation) {
        // Unload operation means pickup container from discharge and store at storage unit
        if let Operation::Unload { discharge_id, container_id, storage_id} = operation {
            // shortest path to start position
            self.traverse(*discharge_id);

            // load container onto carrier
            self.load(*container_id);

            // shortest path to storage
            self.traverse(*storage_id);

            self.unload(*container_id);


        } else {

        }
    }

    fn traverse(&mut self, destination: usize) {
        self.traversal.solve(destination);

    }

    fn load(&self, container_id: usize) {

    }

    fn unload(&self, container_id: usize) {

    }

    pub fn translate_task() {

    }
}