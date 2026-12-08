use std::collections::VecDeque;
use crate::globals::demands::operation::Operation;
use crate::logic::graph::graph::Graph;
use crate::logic::graph::node::NodeType;
use crate::logic::processor::deman_pool::SubOperation;
use crate::logic::processor::deman_pool::SubOperation::{DriveAndDropOff, DriveAndPickUp, VisitWaitingZone};

pub struct GraphTranslation<'a> {
    graph: &'a Graph,
}

impl<'a> GraphTranslation<'a> {
    pub fn new(graph: &'a Graph) -> GraphTranslation<'a> {
        GraphTranslation { graph }
    }

    pub fn translate_operation(&self, operation: &Operation, crane_id: usize) -> VecDeque<SubOperation> {
        let mut queue: VecDeque<SubOperation> = VecDeque::new();
        match operation {
            Operation::Load { discharge_id, container_id } => {
                let discharge_node = self.translate_discharge_node(*discharge_id, crane_id);
                queue.push_back(DriveAndPickUp { destination_node: None , container_id: container_id.clone() });
                queue.push_back(DriveAndDropOff { destination_node: discharge_node, container_id: container_id.clone() });
                queue.push_back(VisitWaitingZone);

                println!("LOAD: discharge: {:?}, container: {:?}", discharge_node, container_id);
            },
            Operation::Unload { discharge_id, container_id, storage_id } => {
                let discharge_node = self.translate_discharge_node(*discharge_id, crane_id);
                let storage_node = self.translate_storage_node(*storage_id);
                queue.push_back(DriveAndPickUp { destination_node: Some(discharge_node) , container_id: container_id.clone() });
                queue.push_back(DriveAndDropOff { destination_node: storage_node, container_id: container_id.clone() });

                println!("UNLOAD: discharge: {:?}, container: {:?}, storage {:?}", discharge_node, container_id, storage_node);
            }
        }

        queue
    }

    fn translate_discharge_node(&self, discharge_node: usize, crane_id: usize) -> usize {
        self.graph.get_nodes().iter()
            .find(|n| matches!(
                n.get_type(),
                NodeType::DispatchZone { id, crane } if *id == discharge_node && *crane == crane_id
            ))
            .expect("There is no discharge node in the graph")
            .get_node_id()
    }

    fn translate_storage_node(&self, storage_node: usize) -> usize {
        self.graph.get_nodes().iter()
            .find(|n| matches!(
                n.get_type(),
                NodeType::Storage { id, .. } if *id == storage_node
            ))
            .expect("There is no storage node in the graph")
            .get_node_id()
    }
}