use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap, HashMap};
use std::fmt;

use crate::globals::demands::operation::Operation;
use crate::globals::map::carrier::Carrier;
use crate::globals::orientation::{orientation_to_axis_direction, Orientation};
use crate::logic::graph::deman_pool::DemandPool;
use crate::logic::graph::graph::Graph;
use crate::logic::graph::traversal::Traversal;
use crate::logic::processor::task::{Task, TaskType};

pub struct TaskManager<'a> {
    demand_pools: BTreeMap<usize, DemandPool<'a>>, // crane id -> pool
    schedule: BinaryHeap<Reverse<(i32, usize)>>,   // (carrier time, carrier id), earliest first
    tasks: BTreeMap<usize, Vec<Task>>,             // carrier id -> its tasks
    traversal: Traversal<'a>,
}

impl<'a> TaskManager<'a> {
    pub fn new(
        graph: &'a Graph,
        carriers: Vec<&'a mut Carrier>,
        demand_pools: BTreeMap<usize, DemandPool<'a>>,
        container_mapping: HashMap<usize, Vec<usize>>, // storage id -> container ids
    ) -> Self {
        let traversal = Traversal::new(graph, carriers, container_mapping);
        let schedule = traversal
            .get_carrier_ids()
            .into_iter()
            .map(|id| Reverse((0, id)))
            .collect();

        TaskManager { demand_pools, schedule, tasks: BTreeMap::new(), traversal }
    }

    fn traverse(&self, carrier_id: usize, operation: &Operation) -> i32 {
        // Travel to node closer to destination

     

        0
    }

    // Return -1 if carrier has no tasks anymore, or returns its new schedule time
    fn generate_next_task_for_carrier(&self, carrier_id: usize) -> i32 {
        // Find a carrier's assigned crane id
        let o_crane_id = self.traversal.get_carrier_crane_id(carrier_id);

        if let Some(crane_id) = o_crane_id {
            let o_demand_pool = self.demand_pools.get(&crane_id);

            // Get is current operation or request a new one
            if let Some(demand_pool) = o_demand_pool {
                let operation = demand_pool.get_current_operation(crane_id);

                if let Some(operation) = operation {
                    // TODO

                    // Request a traversal to destination
                    let time = self.traverse(carrier_id, operation);

                    return 100
                }

                return -1
            }

        }

        panic!("Crane not found")
    }
    pub fn generate_tasks_and_process(&mut self) -> Result<(), String> {
        // WHILE LOOP
        while !self.schedule.is_empty() {
            // Take the carrier with the lowest carrier time
            let peek = self.schedule.peek();

            if let Some(rev) = peek {
                let carrier_id = rev.0.1;

                // Generate ONE task
                let new_schedule_time = self.generate_next_task_for_carrier(carrier_id);

                if new_schedule_time == -1 {
                    continue
                }

                self.schedule.push(Reverse((new_schedule_time, carrier_id)));
            }
        }

        Ok(())
    }

}

impl fmt::Debug for TaskManager<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (carrier_id, tasks) in &self.tasks {
            writeln!(f, "Carrier {carrier_id} tasks:")?;
            for task in tasks {
                writeln!(f, "  {:?}", task)?;
            }
        }
        Ok(())
    }
}