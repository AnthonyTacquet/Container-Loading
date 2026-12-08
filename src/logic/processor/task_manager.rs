use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap, HashMap};
use std::fmt;

use crate::globals::map::carrier::Carrier;
use crate::globals::map::dispatch::Dispatch;
use crate::logic::graph::graph::Graph;
use crate::logic::processor::deman_pool::{DemandPool, SubOperation};
use crate::logic::processor::task::{Task, TaskType};
use crate::logic::processor::traversal::Traversal;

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
        dispatches: Vec<Dispatch>,
    ) -> Self {
        let traversal = Traversal::new(graph, carriers, container_mapping, dispatches);
        let schedule = traversal
            .get_carrier_ids()
            .into_iter()
            .map(|id| Reverse((0, id)))
            .collect();

        TaskManager { demand_pools, schedule, tasks: BTreeMap::new(), traversal }
    }

    // The bool indicates wether the operation was completed
    fn traverse(&mut self, carrier_id: usize, crane_id: usize, s_operation: &SubOperation, current_time: i32) -> (i32, bool) {
        // Travel to node closer to destination
        let mut temp_time = current_time;
        let mut completed = false;
        
        // Check if this is the last suboperation of the operation
        // If so check if allowed to finish the operation

        let pool = self.demand_pools.get_mut(&crane_id).unwrap();
        let is_final_action = matches!(
            s_operation,
            SubOperation::DriveAndPickUp { .. } | SubOperation::DriveAndDropOff { .. }
        ) && pool.is_last_sub_operation(carrier_id);

        if is_final_action && !pool.can_finish_current_operation(carrier_id) {
            pool.push_front_current_operation(carrier_id, SubOperation::Wait { timeout: 10 });
            pool.push_front_current_operation(carrier_id, SubOperation::VisitWaitingZone {});

            return (current_time, false)
        }

        if let SubOperation::DriveAndPickUp { destination_node: Some(_), .. } = s_operation {
            if !pool.is_pickup_turn(carrier_id) {
                pool.push_front_current_operation(carrier_id, SubOperation::Wait { timeout: 10 });
                pool.push_front_current_operation(carrier_id, SubOperation::VisitWaitingZone {});
                return (current_time, false);
            }
        }

        let o_step = self.traversal.traverse(carrier_id, s_operation);

        if let Some(step) = o_step {
            // If should wait
            if step.get_wait() {
                return (current_time + 50, false)
            }

            if let Some(face) = step.get_face() {
                self.tasks.entry(carrier_id).or_default().push(Task::new(
                    temp_time,
                    TaskType::Face { orientation: face.clone() }
                ));
                temp_time += 1;
            }

            self.tasks.entry(carrier_id).or_default().push(Task::new(
               temp_time,
               TaskType::Move { units: step.get_distance() * (if step.get_reverse() {-1} else {1}) }
            ));

            temp_time += step.get_distance();

            return (temp_time, completed)
        }

        // If None was returned then the carrier is either on a waiting node or in a load/unload area
        match s_operation {
            SubOperation::DriveAndDropOff { .. } =>
                {
                    self.tasks.entry(carrier_id).or_default().push(Task::new(
                       temp_time,
                       TaskType::Unload
                    ));
                    self.traversal.unload_container_from_carrier(carrier_id);
                    temp_time += 1;
                    completed = true
                },
            SubOperation::DriveAndPickUp { container_id, destination_node } =>
                {
                    self.tasks.entry(carrier_id).or_default().push(Task::new(
                        temp_time,
                        TaskType::Load
                    ));
                    self.traversal.load_container_onto_carrier(carrier_id, *container_id);
                    if destination_node.is_some() {
                        self.demand_pools.get_mut(&crane_id).unwrap().finish_pickup(carrier_id);
                    }

                    temp_time += 1;
                    completed = true
                }
            // If visit waiting zone, then the subopration was completed
            SubOperation::Wait { timeout} =>
                {
                    temp_time += timeout;
                    completed = true
                }
            _ => {completed = true}
        }

        (temp_time, completed)
    }

    // Return -1 if carrier has no tasks anymore, or returns its new schedule time
    fn generate_next_task_for_carrier(&mut self, carrier_id: usize, current_time: i32) -> i32 {
        let Some(crane_id) = self.traversal.get_carrier_crane_id(carrier_id) else {
            panic!("Crane not found");
        };

        // Clone so the borrow of self.demand_pools ends here
        let operation = match self.demand_pools.get_mut(&crane_id) {
            Some(pool) => pool.get_current_operation(carrier_id).cloned(),
            None => return -1,
        };

        let Some(operation) = operation else {
            return -1;
        };

        let (time, finished) = self.traverse(carrier_id, crane_id, &operation, current_time.clone());

        if finished {
            if let Some(pool) = self.demand_pools.get_mut(&crane_id) {
                pool.pop_current_operation(carrier_id);
            }
        }

        time
    }

    pub fn generate_tasks_and_process(&mut self) -> Result<(), String> {
        // WHILE LOOP
        while !self.schedule.is_empty() {
            // Take the carrier with the lowest carrier time
            let pop = self.schedule.pop();

            if let Some(rev) = pop {
                let carrier_id = rev.0.1;
                let current_time = rev.0.0;

                // Generate tasks for one step
                let new_schedule_time = self.generate_next_task_for_carrier(carrier_id, current_time);

                // If no tasks for carrier, don't add carrier to schedule again
                if new_schedule_time == -1 {
                    continue
                }

                self.schedule.push(Reverse((new_schedule_time, carrier_id)));
            }
        }

        Ok(())
    }

    pub fn get_tasks(&self) -> &BTreeMap<usize, Vec<Task>> {
        &self.tasks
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