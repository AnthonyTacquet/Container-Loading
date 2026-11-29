use std::collections::HashMap;
use std::thread::current;
use rand::random;
use crate::globals::map::carrier::Carrier;
use crate::globals::orientation::{flip_orientation, Orientation};
use crate::logic::algo::shortest_path::Dijkstra;
use crate::logic::graph::collision::bubble_manager::BubbleManager;
use crate::logic::graph::graph::Graph;
use crate::logic::graph::node::{Node, NodeType};
use crate::logic::processor::deman_pool::SubOperation;

// Movement from node to node
pub struct Step {
    face: Option<Orientation>,
    distance: i32,
    reverse: bool,
    wait: bool,
}

impl Step {
    pub fn new(face: Option<Orientation>, distance: i32, reverse: bool, wait: bool) -> Step {
        Step { face, distance, reverse, wait }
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

    pub fn get_wait(&self) -> bool {
        self.wait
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
    // Manages locks
    bubble_manager: BubbleManager,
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

        let mut man = BubbleManager::new(graph.clone());
        man.create_bubbles();

        Traversal {
            template_graph: graph,
            carriers,
            container_mapping,
            solved_graphs: HashMap::new(),
            bubble_manager: man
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

        let blocked = self.bubble_manager.blocked_nodes_for(carrier_id);

        self.template_graph.get_nodes().iter()
            .filter(|n| matches!(n.get_type(), NodeType::WaitZone) && !blocked.contains(&n.get_node_id()))
            .min_by_key(|n| {
                let c = n.get_coords();
                (c.get_x() - here.get_x()).abs() + (c.get_y() - here.get_y()).abs()
            })
            .expect("no waiting zone in graph")
            .get_node_id()
    }

    pub fn unload_container_from_carrier(&mut self, carrier_id: usize) {
        let current_node = self.carriers.get(carrier_id).unwrap().get_current_node_position();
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

    pub fn load_container_onto_carrier(&mut self, carrier_id: usize, container_id: usize) {
        let current_node = self.carriers.get(carrier_id).unwrap().get_current_node_position();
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

    fn try_and_lock_next_node(&mut self, carrier_id: usize, next_node: usize, destination_node: usize, current_node: usize) -> Option<usize> {
        // Unlock previous nodes
        self.bubble_manager.unlock_nodes(carrier_id);

        // Try lock next_node and current_node
        if !self.bubble_manager.try_and_lock_node(current_node, carrier_id) {
            panic!("Cannot lock previous locked node");
        }
        let is_locked = self.bubble_manager.try_and_lock_node(next_node, carrier_id);

        // If cannot lock
        if !is_locked {
            if random() {
                return None;
            }

            let mut new_graph = self.bubble_manager.create_new_weighted_graph(carrier_id, current_node);

            let alt = {
                let mut sp = Dijkstra::new(&mut new_graph);
                sp.solve(destination_node);

                sp.get_graph()
                    .get_node(current_node)
                    .unwrap()
                    .get_pi()
            };

            self.solved_graphs.insert(destination_node, new_graph);

            return match alt {
                Some(n) if n != next_node
                    && !self.bubble_manager.blocked_nodes_for(carrier_id).contains(&n)
                    && self.bubble_manager.try_and_lock_node(n, carrier_id) => Some(n),
                _ => None,
            };
        }

        Some(next_node)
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

        if let Some(carrier) = o_carrier {
            let current_node_id = carrier.get_current_node_position();

            // If already at destination
            if current_node_id == destination_node {
                // TODO check if generic, holds lock of previous node while waiting, causes problems
                self.bubble_manager.unlock_nodes(carrier_id);
                self.bubble_manager.try_and_lock_node(current_node_id, carrier_id);

                return None;
            }

            let o_next_node = self.solved_graphs.get(&destination_node)
                .unwrap().get_node(current_node_id)
                .unwrap().get_pi();

            let Some(next_node) = o_next_node else {
                return Some(Step::new(
                    None,
                    0,
                    false,
                    true
                ))
            };

            let mut next_node = o_next_node.unwrap();

            // Lock the next node, or choose other node to lock
            let maybe_next = self.try_and_lock_next_node(carrier_id, next_node, destination_node, current_node_id);
            if let Some(maybe_next) = maybe_next {
                eprintln!("Carrier {:?} has new next node {:?}", carrier_id, maybe_next);
                next_node = maybe_next;
            } else {
                eprintln!("Waiting for lock release {:?}", carrier_id);
                return Some(Step::new(
                    None,
                    0,
                    false,
                    true,
                ))
            }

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
                false
            ))
        }

        panic!("Carrier not found")
    }

}
