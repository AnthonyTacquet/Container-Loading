use std::collections::HashMap;

use crate::globals::map::carrier::Carrier;
use crate::globals::orientation::{flip_orientation, Orientation};
use crate::logic::algo::shortest_path::Dijkstra;
use crate::logic::graph::graph::Graph;
use crate::logic::graph::node::{Node, NodeType};
use crate::logic::processor::deman_pool::SubOperation;

// Movement from node to node
pub struct Step {
    face: Option<Orientation>,
    distance: i32,
    reverse: bool,
}

impl Step {
    pub fn new(face: Option<Orientation>, distance: i32, reverse: bool) -> Step {
        Step { face, distance, reverse }
    }

    pub fn get_face(&self) -> &Option<Orientation> {
        &self.face
    }

    pub fn get_distance(&self) -> i32 {
        self.distance
    }

    pub fn get_reverse(&self) -> bool {
        self.reverse
    }
}

pub struct Traversal<'a> {
    // Template graph: never edited, used for lookups/translation only.
    template_graph: &'a Graph,
    carriers: Vec<&'a mut Carrier>,
    // Live storage state: storage node id -> container ids.
    container_mapping: HashMap<usize, Vec<usize>>,
    // Destination node -> copy of the graph with the shortest paths towards it.
    solved_graphs: HashMap<usize, Graph>,
}

impl<'a> Traversal<'a> {
    pub fn new(graph: &'a Graph, mut carriers: Vec<&'a mut Carrier>, container_mapping: HashMap<usize, Vec<usize>>) -> Self {
        for carrier in carriers.iter_mut() {
            let node_id = graph
                .get_nodes()
                .into_iter()
                .find(|n| *n.get_coords() == carrier.get_central_coordinates())
                .map(|n| n.get_node_id())
                .expect("carrier does not stand on a node");
            carrier.set_current_node_position(node_id);
        }

        Traversal {
            template_graph: graph,
            carriers,
            container_mapping,
            solved_graphs: HashMap::new(),
        }
    }

    pub fn get_carrier_ids(&self) -> Vec<usize> {
        self.carriers.iter().map(|c| c.get_id()).collect()
    }

    pub fn get_carrier_crane_id(&self, carrier_id: usize) -> Option<usize> {
        self.carriers.iter()
            .find(|c| c.get_id() == carrier_id)
            .map(|c| c.get_assignment())
    }

    fn solve(&mut self, destination_node: usize) {
        if !self.solved_graphs.contains_key(&destination_node) {
            let mut clone = self.template_graph.clone();
            let mut algo = Dijkstra::new(&mut clone);

            algo.solve(destination_node);

            self.solved_graphs.insert(destination_node, clone);
        }
    }

    fn get_node(&self, node_id: usize) -> Option<&'a Node> {
        self.template_graph.get_node(node_id)
    }

    fn heading(&self, from: usize, to: usize) -> Orientation {
        let edge = self.template_graph.get_edge(from, to).unwrap();
        let o = *edge.get_orientation_source_wst_target();
        if edge.get_source_node_id() == from { flip_orientation(o) } else { o }
    }

    // returns (face, reverse)
    fn face_and_reverse(&self, carrier_id: usize, from: usize, to: usize) -> (Option<Orientation>, bool) {
        let dir = self.heading(from, to);
        let cur = self.carriers[carrier_id].get_orientation();
        if cur == dir { (None, false) }
        else if cur == flip_orientation(dir) { (None, true) }
        else { (Some(dir), false) }
    }

    fn calculate_distance(&self, current_node: usize, destination_node: usize) -> i32 {
        self.template_graph.get_edge(current_node, destination_node).unwrap().get_weight()
    }

    fn closest_waiting_node(&self, carrier_id: usize) -> usize {
        let carrier = self.carriers.get(carrier_id).unwrap();
        let here = self.get_node(carrier.get_current_node_position()).unwrap().get_coords();

        self.template_graph.get_nodes().iter()
            .filter(|n| matches!(n.get_type(), NodeType::WaitZone))
            .min_by_key(|n| {
                let c = n.get_coords();
                (c.get_x() - here.get_x()).abs() + (c.get_y() - here.get_y()).abs()
            })
            .expect("no waiting zone in graph")
            .get_node_id()
    }

    fn unload_container_from_carrier(&mut self, current_node: usize, carrier_id: usize) {
        eprintln!("UNLOAD carrier {carrier_id} at node {current_node}");

        let container_id = self.carriers
            .get(carrier_id).unwrap()
            .get_container_id().unwrap();

        self.carriers
            .get_mut(carrier_id).unwrap()
            .set_container_id(None);

        self.container_mapping
            .entry(current_node)
            .or_default().push(container_id);
    }

    fn load_container_onto_carrier(&mut self, current_node: usize, carrier_id: usize, container_id: usize) {
        eprintln!("LOAD carrier {carrier_id} container {container_id} at node {current_node}");

        // Can only pop if the container was on a storage area, not on a dispatch area
        let entry = self.container_mapping
            .entry(current_node)
            .or_default();

        if !entry.is_empty() {
            entry.pop().unwrap();
        }

        let carrier = self.carriers
            .get_mut(carrier_id).unwrap();

        if carrier.get_container_id() != None {
            panic!("Cannot load container onto carrier, carrier already carrying a container");
        }

        carrier.set_container_id(Some(container_id));
    }

    fn node_id_from_container_id(&self, container_id: usize) -> usize {
        self.container_mapping
            .iter()
            .find(|(_, containers)| containers.contains(&container_id))
            .map(|(storage, _)| *storage)
            .expect("container not found in any storage")
    }

    pub fn traverse(&mut self, carrier_id: usize, operation: &SubOperation) -> Option<Step> {
        let destination_node = match operation {
            SubOperation::DriveAndPickUp { destination_node, container_id } => {
                if let Some(destination_node) = destination_node {
                    destination_node.clone()
                } else {
                    self.node_id_from_container_id(container_id.clone())
                }
            },
            SubOperation::DriveAndDropOff { destination_node, .. } => destination_node.clone(),
            SubOperation::VisitWaitingZone => self.closest_waiting_node(carrier_id), // TODO store this value or something
            SubOperation::Wait { timeout} => return None
        };

        // Solve for destination node
        self.solve(destination_node);

        let o_carrier = self.carriers.get_mut(carrier_id);

        // TODO: This can possibly be doe in other method
        // TODO: And not called from inside this method, but called from task_manager
        if let Some(carrier) = o_carrier {
            let current_node_id = carrier.get_current_node_position();

            // Return none if we are at the destination
            if current_node_id == destination_node {
                match operation {
                    SubOperation::DriveAndPickUp { container_id, .. } => {
                        self.load_container_onto_carrier(current_node_id, carrier_id, container_id.clone());
                    },
                    SubOperation::DriveAndDropOff { .. } => {
                        self.unload_container_from_carrier(current_node_id, carrier_id);
                    },
                    _ => {}
                }
                return None
            }

            // Parent should normally not be null, only if it's the destination node, but we checked this earlier,
            // or if not connected in the graph, this should not be possible, unless graphbuilder made a mistake
            let next_node = self.solved_graphs.get(&destination_node)
                .unwrap().get_node(current_node_id)
                .unwrap().get_pi().expect("no path to destination");

            let face_and_rev = self.face_and_reverse(carrier_id, current_node_id, next_node);
            let face = face_and_rev.0;
            let reverse = face_and_rev.1;
            let distance = self.calculate_distance(current_node_id, next_node);

            // Set new values in carrier
            if let Some(face) = face {
                self.carriers.get_mut(carrier_id).unwrap().set_orientation(face)
            }

            self.carriers.get_mut(carrier_id).unwrap().set_current_node_position(next_node);

            return Some(Step::new(
                face,
                distance,
                reverse,
            ))


        }

        panic!("Carrier not found")
    }

}
