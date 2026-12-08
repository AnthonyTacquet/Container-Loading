use std::collections::{HashMap, VecDeque};
use std::thread::current;
use rand::random;
use crate::globals::map::carrier::Carrier;
use crate::globals::map::dispatch::Dispatch;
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

enum NextNodeResult {
    Locked,
    Rerouted(VecDeque<usize>),
    Wait,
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
    pub fn new(graph: &'a Graph, mut carriers: Vec<&'a mut Carrier>, container_mapping: HashMap<usize, Vec<usize>>, dispatches: Vec<Dispatch>) -> Self {
        for carrier in carriers.iter_mut() {
            let node_id = graph
                .get_nodes()
                .into_iter()
                .find(|n| *n.get_coords() == carrier.get_central_coordinates())
                .map(|n| n.get_node_id())
                .expect("carrier does not stand on a node");
            carrier.set_current_node_position(node_id);
        }

        let mut man = BubbleManager::new(graph.clone(), dispatches);
        man.create_bubbles();

        // Force lock the initial carrier nodes
        for carrier in carriers.iter() {
            man.force_lock(carrier.get_current_node_position(), carrier.get_id());
        }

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

    fn carrier_index(&self, carrier_id: usize) -> usize {
        self.carriers.iter()
            .position(|c| c.get_id() == carrier_id)
            .expect("Carrier not found")
    }

    fn get_path(&self, graph: &Graph, destination: usize, current_node: usize) -> Option<VecDeque<usize>> {
        let mut path = VecDeque::new();
        let mut node = current_node;
        let mut visited = std::collections::HashSet::new();

        while node != destination {
            if !visited.insert(node) {
                panic!("Cycle detected while reconstructing path");
            }

            let next = graph
                .get_node(node)
                .unwrap()
                .get_pi();

            if let Some(next) = next {
                path.push_back(next);
                node = next;
            } else {
                return None
            }
        }

        Some(path)
    }

    fn solve(&mut self, current_node: usize, destination_node: usize, carrier_id: usize) {
        if !self.solved_graphs.contains_key(&destination_node) {
            let mut clone = self.template_graph.clone();
            let mut algo = Dijkstra::new(&mut clone);

            algo.solve(destination_node);

            self.solved_graphs.insert(destination_node, clone);
        }

        let needs_path = self.carriers
            .get(self.carrier_index(carrier_id))
            .unwrap()
            .path_length() == 0;

        if needs_path {
            let path = self.get_path(
                self.solved_graphs.get(&destination_node).unwrap(),
                destination_node,
                current_node,
            );

            self.carriers
                .get_mut(carrier_id)
                .unwrap()
                .set_path(path.unwrap());
        }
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
        let carrier = self.carriers.get(self.carrier_index(carrier_id)).unwrap();
        let here = self.template_graph.get_node(carrier.get_current_node_position()).unwrap().get_coords();

        let blocked = self.bubble_manager.blocked_nodes_for(carrier_id);

        let mut candidates = self.template_graph.get_nodes().iter()
            .filter(|n| matches!(n.get_type(), NodeType::WaitZone) && !blocked.contains(&n.get_node_id()))
            .map(|n|
                     (n.get_node_id(), (n.get_coords().get_x() - here.get_x()).abs() + (n.get_coords().get_y() - here.get_y()).abs())
            )
            .collect::<Vec<_>>();

        candidates.sort_by_key(|(_, distance)| *distance);

        for (node, _) in candidates {
            if self.bubble_manager.can_lock_node(node, carrier_id) {
                return node
            }
        }
        panic!("No available waiting zones found")
    }

    pub fn unload_container_from_carrier(&mut self, carrier_id: usize) {
        let current_node = self.carriers.get(self.carrier_index(carrier_id)).unwrap().get_current_node_position();

        let container_id = self.carriers
            .get(carrier_id).unwrap()
            .get_container_id().unwrap();

        self.carriers
            .get_mut(carrier_id).unwrap()
            .set_container_id(None);

        match self.template_graph.get_node(current_node).unwrap().get_type() {
            NodeType::DispatchZone { .. } => {
                return;
            }
            _ => {}
        }

        self.container_mapping
            .entry(current_node)
            .or_default().push(container_id);
    }

    pub fn load_container_onto_carrier(&mut self, carrier_id: usize, container_id: usize) {
        let current_node = self.carriers.get(self.carrier_index(carrier_id)).unwrap().get_current_node_position();

        // Can only pop if the container was on a storage area, not on a dispatch area
        let entry = self.container_mapping
            .entry(current_node)
            .or_default();

        if !entry.is_empty() {
            let index = entry.iter()
                .position(|&id| id == container_id)
                .expect("Container not found at storage node");

            entry.remove(index);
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

    fn try_and_lock_next_node(
        &mut self,
        carrier_id: usize,
        next_node: usize,
        destination_node: usize,
        current_node: usize,
    ) -> NextNodeResult {

        let node = self.template_graph.get_node(self.carriers.get(self.carrier_index(carrier_id)).unwrap().get_current_node_position()).unwrap();
        self.bubble_manager.unlock_nodes(carrier_id, node);

        if !self.bubble_manager.try_and_lock_node(current_node, carrier_id) {
            self.bubble_manager.force_lock(current_node, carrier_id);
            println!("AAAAAAAAAAAAAAAA")
        }

        if self.bubble_manager.try_and_lock_node(next_node, carrier_id) {
            return NextNodeResult::Locked;
        }

        // Randomly decide whether to wait or find another route.
        if random() {
            return NextNodeResult::Wait;
        }

        let mut new_graph = self.bubble_manager
            .create_new_weighted_graph(carrier_id, current_node);

        {
            let mut sp = Dijkstra::new(&mut new_graph);
            sp.solve(destination_node);
        }

        let path = self.get_path(&new_graph, destination_node, current_node);

        if let Some(path) = path {
            if let Some(&first_node) = path.front() {
                // Make sure the alternative first node is actually adjacent.
                if self.template_graph.get_edge(current_node, first_node).is_some()
                    && self.bubble_manager.try_and_lock_node(first_node, carrier_id)
                {
                    return NextNodeResult::Rerouted(path);
                }
            }
        }

        if random() {
            let mut waiting_graph = self.bubble_manager
                .create_new_weighted_graph(carrier_id, current_node);

            //waiting_graph.export_svg("deb_graph.svg");

            let wait_des = self.closest_waiting_node(carrier_id);
            {
                let mut sp = Dijkstra::new(&mut waiting_graph);
                sp.solve(wait_des);
            }

            let path1 = self.get_path(&waiting_graph, wait_des, current_node);

            let mut all_graph = self.template_graph.clone();

            {
                let mut sp = Dijkstra::new(&mut all_graph);
                sp.solve(destination_node);
            }

            let mut path2 = self.get_path(&all_graph, destination_node, wait_des);

            if let Some(mut path) = path1 {
                if let Some(&first_node) = path.front() {
                    // Make sure the alternative first node is actually adjacent.
                    if self.template_graph.get_edge(current_node, first_node).is_some()
                        && self.bubble_manager.try_and_lock_node(first_node, carrier_id)
                    {
                        if let Some(mut second_path) = path2 {
                            path.append(&mut second_path);
                            return NextNodeResult::Rerouted(path);
                        } else {
                            all_graph.export_svg("deb_graph.svg");
                            panic!("Ai Caramba, check deb_graph.svg to locate the issue");
                        }

                    }
                }
            }
        }

        NextNodeResult::Wait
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
            SubOperation::VisitWaitingZone => self.closest_waiting_node(carrier_id),
            SubOperation::Wait { .. } => return None,
        };

        // Get current position without a mutable borrow.
        let current_node_id = self.carriers
            .get(carrier_id)
            .expect("Carrier not found")
            .get_current_node_position();

        // Solve for destination node.
        if self.carriers.get(self.carrier_index(carrier_id)).unwrap().path_length() == 0 {
            self.solve(current_node_id, destination_node, carrier_id);
        }

        // Already at destination.
        if current_node_id == destination_node {
            let node = self.template_graph.get_node(self.carriers.get(self.carrier_index(carrier_id)).unwrap().get_current_node_position()).unwrap();
            self.bubble_manager.unlock_nodes(carrier_id, node);
            self.bubble_manager.try_and_lock_node(current_node_id, carrier_id);
            return None;
        }

        // Retrieve next node.
        let Some(mut next_node) = self.carriers
            .get_mut(carrier_id)
            .unwrap()
            .peek_from_path()
        else {
            return None;
        };

        match self.try_and_lock_next_node(
            carrier_id,
            next_node,
            destination_node,
            current_node_id,
        ) {
            NextNodeResult::Locked => {
                self.carriers
                    .get_mut(carrier_id)
                    .unwrap()
                    .pop_from_path();
            }

            NextNodeResult::Rerouted(path) => {
                let index = self.carrier_index(carrier_id);
                let carrier = self.carriers.get_mut(index).unwrap();
                carrier.set_path(path);
                next_node = carrier.pop_from_path().unwrap();
            }

            NextNodeResult::Wait => {
                return Some(Step::new(None, 0, false, true));
            }
        }

        let (face, reverse) = self.face_and_reverse(
            carrier_id,
            current_node_id,
            next_node,
        );

        let distance = self.calculate_distance(current_node_id, next_node);

        // Update carrier.
        let index = self.carrier_index(carrier_id);
        let carrier = self.carriers.get_mut(index).unwrap();

        if let Some(face) = face {
            carrier.set_orientation(face);
        }

        carrier.set_current_node_position(next_node);

        Some(Step::new(
            face,
            distance,
            reverse,
            false,
        ))
    }

}
